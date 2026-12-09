use std::{collections::HashMap, time::Duration};

use futures_util::StreamExt;
use zbus::{
    Connection, MatchRule, MessageStream, Proxy, connection,
    fdo::{DBusProxy, PropertiesProxy},
    message::Type,
    proxy::CacheProperties,
    zvariant::{ObjectPath, OwnedObjectPath, OwnedValue, Value},
};

use crate::service_owner::ServiceOwner;

use super::{
    NetworkCommand, NetworkService, NetworkSnapshot, RawAccessPoint, SavedProfile, SecurityClass,
};

const SERVICE: &str = "org.freedesktop.NetworkManager";
const NM_PATH: &str = "/org/freedesktop/NetworkManager";
const NM_INTERFACE: &str = "org.freedesktop.NetworkManager";
const DEVICE_INTERFACE: &str = "org.freedesktop.NetworkManager.Device";
const WIRELESS_INTERFACE: &str = "org.freedesktop.NetworkManager.Device.Wireless";
const AP_INTERFACE: &str = "org.freedesktop.NetworkManager.AccessPoint";
const SETTINGS_PATH: &str = "/org/freedesktop/NetworkManager/Settings";
const SETTINGS_INTERFACE: &str = "org.freedesktop.NetworkManager.Settings";
const CONNECTION_INTERFACE: &str = "org.freedesktop.NetworkManager.Settings.Connection";
const ACTIVE_CONNECTION_INTERFACE: &str = "org.freedesktop.NetworkManager.Connection.Active";

const NM_DEVICE_TYPE_WIFI: u32 = 2;
const NM_DEVICE_TYPE_MODEM: u32 = 8;

type SettingsDict = HashMap<String, HashMap<String, OwnedValue>>;

pub(crate) struct NetworkManager {
    connection: Connection,
    owner_changes: ServiceOwner,
    signals: MessageStream,
    owner: Option<String>,
    wifi_device_path: Option<String>,
    active_connection_path: Option<String>,
    active_hotspot_path: Option<String>,
    hotspot_profile_path: Option<String>,
}

impl NetworkManager {
    pub(crate) async fn connect() -> zbus::Result<Self> {
        let connection = connection::Builder::system()?
            .method_timeout(Duration::from_secs(5))
            .build()
            .await?;
        let owner_changes = ServiceOwner::watch(&connection, SERVICE).await?;
        let rule = MatchRule::builder()
            .msg_type(Type::Signal)
            .sender(SERVICE)?
            .build();
        let signals = MessageStream::for_match_rule(rule, &connection, None).await?;
        Ok(Self {
            connection,
            owner_changes,
            signals,
            owner: None,
            wifi_device_path: None,
            active_connection_path: None,
            active_hotspot_path: None,
            hotspot_profile_path: None,
        })
    }

    async fn set_nm_bool(&mut self, owner: &str, property: &str, value: bool) {
        if let Ok(builder) = PropertiesProxy::builder(&self.connection)
            .destination(owner.to_owned())
            .and_then(|b| b.path(NM_PATH))
            && let Ok(proxy) = builder.cache_properties(CacheProperties::No).build().await
            && let Ok(iface) = NM_INTERFACE.try_into()
        {
            let _ = self
                .owner_changes
                .while_owned(owner, proxy.set(iface, property, Value::from(value)))
                .await;
        }
    }
}

async fn props_get_all(
    connection: &Connection,
    owner: &str,
    path: &str,
    interface: &str,
) -> Option<HashMap<String, OwnedValue>> {
    let proxy = PropertiesProxy::builder(connection)
        .destination(owner.to_owned())
        .ok()?
        .path(path.to_owned())
        .ok()?
        .cache_properties(CacheProperties::No)
        .build()
        .await
        .ok()?;
    proxy.get_all(interface.try_into().ok()?).await.ok()
}

async fn read_snapshot(connection: Connection, owner: String) -> Option<NetworkSnapshot> {
    let nm_props = props_get_all(&connection, &owner, NM_PATH, NM_INTERFACE).await?;
    let wifi_enabled = prop_bool(&nm_props, "WirelessEnabled").unwrap_or(false);
    let wifi_hardware_enabled = prop_bool(&nm_props, "WirelessHardwareEnabled").unwrap_or(false);
    let wwan_enabled = prop_bool(&nm_props, "WwanEnabled").unwrap_or(false);
    let wwan_hardware_enabled = prop_bool(&nm_props, "WwanHardwareEnabled").unwrap_or(true);
    let devices = prop_paths(&nm_props, "Devices");
    let active_connections = prop_paths(&nm_props, "ActiveConnections");

    let saved_profiles = read_saved_profiles(&connection, &owner).await;

    let mut wifi_device_path = None;
    let mut has_wwan_device = false;
    let mut device_state = 0;
    let mut active_connection_path = None;
    let mut active_ap_path = None;
    let mut access_points = Vec::new();

    for dev_path in devices {
        if wifi_device_path.is_some() && has_wwan_device {
            break;
        }
        let Some(dev_props) = props_get_all(&connection, &owner, &dev_path, DEVICE_INTERFACE).await
        else {
            continue;
        };
        let device_type = prop_u32(&dev_props, "DeviceType");
        if device_type == Some(NM_DEVICE_TYPE_MODEM) {
            has_wwan_device = true;
            continue;
        }
        if device_type != Some(NM_DEVICE_TYPE_WIFI) || wifi_device_path.is_some() {
            continue;
        }
        wifi_device_path = Some(dev_path.clone());
        device_state = prop_u32(&dev_props, "State").unwrap_or(0);
        active_connection_path = prop_path(&dev_props, "ActiveConnection");

        if let Some(wireless_props) =
            props_get_all(&connection, &owner, &dev_path, WIRELESS_INTERFACE).await
        {
            active_ap_path = prop_path(&wireless_props, "ActiveAccessPoint");
        }
        access_points = read_access_points(&connection, &owner, &dev_path).await;
    }

    let hotspot_profiles: Vec<&str> = saved_profiles
        .iter()
        .filter(|p| p.mode == "ap")
        .map(|p| p.path.as_str())
        .collect();
    let mut active_hotspot_path = None;
    if !hotspot_profiles.is_empty() {
        for ac_path in active_connections {
            let Some(ac_props) =
                props_get_all(&connection, &owner, &ac_path, ACTIVE_CONNECTION_INTERFACE).await
            else {
                continue;
            };
            if let Some(conn_path) = prop_path(&ac_props, "Connection")
                && hotspot_profiles.contains(&conn_path.as_str())
            {
                active_hotspot_path = Some(ac_path);
                break;
            }
        }
    }

    Some(NetworkSnapshot {
        wifi_enabled,
        wifi_hardware_enabled,
        wwan_enabled,
        wwan_hardware_enabled,
        has_wwan_device,
        wifi_device_path,
        device_state,
        active_connection_path,
        active_ap_path,
        access_points,
        saved_profiles,
        active_hotspot_path,
    })
}

async fn read_access_points(
    connection: &Connection,
    owner: &str,
    device_path: &str,
) -> Vec<RawAccessPoint> {
    let Ok(wireless) = Proxy::new(
        connection,
        owner.to_owned(),
        device_path.to_owned(),
        WIRELESS_INTERFACE,
    )
    .await
    else {
        return Vec::new();
    };
    let Ok(ap_paths) = wireless
        .call::<_, _, Vec<OwnedObjectPath>>("GetAllAccessPoints", &())
        .await
    else {
        return Vec::new();
    };

    let mut aps = Vec::with_capacity(ap_paths.len());
    for ap_path in ap_paths {
        let path = ap_path.as_str().to_owned();
        let Some(props) = props_get_all(connection, owner, &path, AP_INTERFACE).await else {
            continue;
        };
        let ssid = prop_bytes(&props, "Ssid").unwrap_or_default();
        let strength = prop_u8(&props, "Strength").unwrap_or(0);
        let flags = prop_u32(&props, "Flags").unwrap_or(0);
        let wpa_flags = prop_u32(&props, "WpaFlags").unwrap_or(0);
        let rsn_flags = prop_u32(&props, "RsnFlags").unwrap_or(0);
        aps.push(RawAccessPoint {
            path,
            ssid,
            strength,
            flags,
            wpa_flags,
            rsn_flags,
        });
    }
    aps
}

async fn read_saved_profiles(connection: &Connection, owner: &str) -> Vec<SavedProfile> {
    let Ok(settings) = Proxy::new(
        connection,
        owner.to_owned(),
        SETTINGS_PATH,
        SETTINGS_INTERFACE,
    )
    .await
    else {
        return Vec::new();
    };
    let Ok(conn_paths) = settings
        .call::<_, _, Vec<OwnedObjectPath>>("ListConnections", &())
        .await
    else {
        return Vec::new();
    };

    let mut profiles = Vec::new();
    for conn_path in conn_paths {
        let path = conn_path.as_str().to_owned();
        let Ok(conn_proxy) = Proxy::new(
            connection,
            owner.to_owned(),
            path.clone(),
            CONNECTION_INTERFACE,
        )
        .await
        else {
            continue;
        };
        let Ok(dict) = conn_proxy
            .call::<_, _, SettingsDict>("GetSettings", &())
            .await
        else {
            continue;
        };
        let Some(conn_sec) = dict.get("connection") else {
            continue;
        };
        if prop_str(conn_sec, "type").as_deref() != Some("802-11-wireless") {
            continue;
        }
        let Some(wifi_sec) = dict.get("802-11-wireless") else {
            continue;
        };
        let ssid = prop_bytes(wifi_sec, "ssid").unwrap_or_default();
        let mode = prop_str(wifi_sec, "mode").unwrap_or_default();
        profiles.push(SavedProfile { path, ssid, mode });
    }
    profiles
}

impl NetworkService for NetworkManager {
    async fn snapshot(&mut self) -> Option<NetworkSnapshot> {
        self.owner = None;
        self.wifi_device_path = None;
        self.active_connection_path = None;
        self.active_hotspot_path = None;
        self.hotspot_profile_path = None;

        let bus = DBusProxy::new(&self.connection).await.ok()?;
        let owner = bus.get_name_owner(SERVICE.try_into().ok()?).await.ok()?;
        let owner_str = owner.as_str().to_owned();
        let connection = self.connection.clone();
        let snapshot = self
            .owner_changes
            .while_owned(&owner_str, read_snapshot(connection, owner_str.clone()))
            .await??;

        self.owner = Some(owner_str);
        self.wifi_device_path = snapshot.wifi_device_path.clone();
        self.active_connection_path = snapshot.active_connection_path.clone();
        self.active_hotspot_path = snapshot.active_hotspot_path.clone();
        self.hotspot_profile_path = snapshot
            .saved_profiles
            .iter()
            .find(|p| p.mode == "ap")
            .map(|p| p.path.clone());
        Some(snapshot)
    }

    async fn changed(&mut self) -> bool {
        tokio::select! {
            changed = self.owner_changes.changed() => changed,
            signal = self.signals.next() => matches!(signal, Some(Ok(_))),
        }
    }

    async fn perform(&mut self, command: NetworkCommand) {
        let Some(owner) = self.owner.clone() else {
            return;
        };
        match command {
            NetworkCommand::SetWifiEnabled(enabled) => {
                self.set_nm_bool(&owner, "WirelessEnabled", enabled).await;
            }
            NetworkCommand::SetWwanEnabled(enabled) => {
                self.set_nm_bool(&owner, "WwanEnabled", enabled).await;
            }
            NetworkCommand::ConnectSaved {
                profile_path,
                ap_path,
            } => {
                let Some(dev_path) = self.wifi_device_path.as_deref() else {
                    return;
                };
                if let (Ok(nm), Ok(conn), Ok(dev), Ok(ap)) = (
                    Proxy::new(&self.connection, owner.clone(), NM_PATH, NM_INTERFACE).await,
                    ObjectPath::try_from(profile_path.as_str()),
                    ObjectPath::try_from(dev_path),
                    ObjectPath::try_from(ap_path.as_str()),
                ) {
                    let _ = self
                        .owner_changes
                        .while_owned(
                            &owner,
                            nm.call::<_, _, OwnedObjectPath>(
                                "ActivateConnection",
                                &(conn, dev, ap),
                            ),
                        )
                        .await;
                }
            }
            NetworkCommand::ConnectNew {
                ap_path,
                ssid,
                security,
                passphrase,
            } => {
                let Some(dev_path) = self.wifi_device_path.as_deref() else {
                    return;
                };
                let Ok(nm) =
                    Proxy::new(&self.connection, owner.clone(), NM_PATH, NM_INTERFACE).await
                else {
                    return;
                };
                let (Ok(dev), Ok(ap)) = (
                    ObjectPath::try_from(dev_path),
                    ObjectPath::try_from(ap_path.as_str()),
                ) else {
                    return;
                };

                let ssid_name = String::from_utf8_lossy(&ssid).into_owned();
                let mut conn_sec: HashMap<&str, Value<'_>> = HashMap::new();
                conn_sec.insert("type", Value::from("802-11-wireless"));
                conn_sec.insert("id", Value::from(ssid_name));

                let mut wifi_sec: HashMap<&str, Value<'_>> = HashMap::new();
                wifi_sec.insert("ssid", Value::from(ssid));
                wifi_sec.insert("mode", Value::from("infrastructure"));

                let mut settings: HashMap<&str, HashMap<&str, Value<'_>>> = HashMap::new();
                settings.insert("connection", conn_sec);
                settings.insert("802-11-wireless", wifi_sec);

                if matches!(security, SecurityClass::Psk | SecurityClass::Sae) {
                    let mut sec: HashMap<&str, Value<'_>> = HashMap::new();
                    let key_mgmt = if security == SecurityClass::Sae {
                        "sae"
                    } else {
                        "wpa-psk"
                    };
                    sec.insert("key-mgmt", Value::from(key_mgmt));
                    sec.insert("psk", Value::from(passphrase));
                    settings.insert("802-11-wireless-security", sec);
                }

                let _ = self
                    .owner_changes
                    .while_owned(
                        &owner,
                        nm.call::<_, _, (OwnedObjectPath, OwnedObjectPath)>(
                            "AddAndActivateConnection",
                            &(settings, dev, ap),
                        ),
                    )
                    .await;
            }
            NetworkCommand::DisconnectActive => {
                let Some(ac_path) = self.active_connection_path.as_deref() else {
                    return;
                };
                if let (Ok(nm), Ok(ac)) = (
                    Proxy::new(&self.connection, owner.clone(), NM_PATH, NM_INTERFACE).await,
                    ObjectPath::try_from(ac_path),
                ) {
                    let _ = self
                        .owner_changes
                        .while_owned(&owner, nm.call::<_, _, ()>("DeactivateConnection", &(ac,)))
                        .await;
                }
            }
            NetworkCommand::ToggleHotspot => {
                let Ok(nm) =
                    Proxy::new(&self.connection, owner.clone(), NM_PATH, NM_INTERFACE).await
                else {
                    return;
                };
                if let Some(active_hotspot) = self.active_hotspot_path.as_deref() {
                    if let Ok(ac) = ObjectPath::try_from(active_hotspot) {
                        let _ = self
                            .owner_changes
                            .while_owned(
                                &owner,
                                nm.call::<_, _, ()>("DeactivateConnection", &(ac,)),
                            )
                            .await;
                    }
                } else if let (Some(profile), Some(dev_path)) = (
                    self.hotspot_profile_path.as_deref(),
                    self.wifi_device_path.as_deref(),
                ) && let (Ok(conn), Ok(dev), Ok(slash)) = (
                    ObjectPath::try_from(profile),
                    ObjectPath::try_from(dev_path),
                    ObjectPath::try_from("/"),
                ) {
                    let _ = self
                        .owner_changes
                        .while_owned(
                            &owner,
                            nm.call::<_, _, OwnedObjectPath>(
                                "ActivateConnection",
                                &(conn, dev, slash),
                            ),
                        )
                        .await;
                }
            }
            NetworkCommand::RequestScan => {
                let Some(dev_path) = self.wifi_device_path.as_deref() else {
                    return;
                };
                if let Ok(wireless) = Proxy::new(
                    &self.connection,
                    owner.clone(),
                    dev_path,
                    WIRELESS_INTERFACE,
                )
                .await
                {
                    let empty: HashMap<&str, Value<'_>> = HashMap::new();
                    let _ = self
                        .owner_changes
                        .while_owned(&owner, wireless.call::<_, _, ()>("RequestScan", &(empty,)))
                        .await;
                }
            }
        }
    }
}

fn prop_bool(map: &HashMap<String, OwnedValue>, key: &str) -> Option<bool> {
    map.get(key).and_then(|v| bool::try_from(v).ok())
}

fn prop_u8(map: &HashMap<String, OwnedValue>, key: &str) -> Option<u8> {
    map.get(key).and_then(|v| u8::try_from(v).ok())
}

fn prop_u32(map: &HashMap<String, OwnedValue>, key: &str) -> Option<u32> {
    map.get(key).and_then(|v| u32::try_from(v).ok())
}

fn prop_str(map: &HashMap<String, OwnedValue>, key: &str) -> Option<String> {
    map.get(key)
        .and_then(|v| <&str>::try_from(v).ok().map(str::to_owned))
}

fn prop_bytes(map: &HashMap<String, OwnedValue>, key: &str) -> Option<Vec<u8>> {
    map.get(key)
        .and_then(|v| <Vec<u8>>::try_from(v.clone()).ok())
}

fn prop_path(map: &HashMap<String, OwnedValue>, key: &str) -> Option<String> {
    map.get(key).and_then(|v| {
        let p = OwnedObjectPath::try_from(v.clone()).ok()?;
        let s = p.as_str();
        (s != "/").then(|| s.to_owned())
    })
}

fn prop_paths(map: &HashMap<String, OwnedValue>, key: &str) -> Vec<String> {
    map.get(key)
        .and_then(|v| Vec::<OwnedObjectPath>::try_from(v.clone()).ok())
        .map(|paths| paths.into_iter().map(|p| p.as_str().to_owned()).collect())
        .unwrap_or_default()
}
