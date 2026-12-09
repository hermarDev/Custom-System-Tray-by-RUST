use std::time::Duration;

use futures_util::StreamExt;
use zbus::{
    Connection, MatchRule, MessageStream, Proxy, connection,
    fdo::{DBusProxy, ObjectManagerProxy, PropertiesProxy},
    message::Type,
    names::UniqueName,
    proxy::CacheProperties,
    zvariant::{ObjectPath, Value},
};

use crate::service_owner::ServiceOwner;

use super::{Adapter, BluetoothService, ManagedSnapshot, RawDevice};

const SERVICE: &str = "org.bluez";
const ADAPTER_INTERFACE: &str = "org.bluez.Adapter1";
const DEVICE_INTERFACE: &str = "org.bluez.Device1";
const BATTERY_INTERFACE: &str = "org.bluez.Battery1";
const OBJECT_MANAGER_INTERFACE: &str = "org.freedesktop.DBus.ObjectManager";
const PROPERTIES_INTERFACE: &str = "org.freedesktop.DBus.Properties";

pub(crate) struct BlueZ {
    connection: Connection,
    owner_changes: ServiceOwner,
    object_manager_signals: MessageStream,
    property_changes: MessageStream,
    owner: Option<UniqueName<'static>>,
}

impl BlueZ {
    pub(crate) async fn connect() -> zbus::Result<Self> {
        let connection = connection::Builder::system()?
            .method_timeout(Duration::from_secs(5))
            .build()
            .await?;

        // Subscribe before GetManagedObjects so startup cannot miss a change.
        let owner_changes = ServiceOwner::watch(&connection, SERVICE).await?;
        let manager_rule = MatchRule::builder()
            .msg_type(Type::Signal)
            .sender(SERVICE)?
            .path("/")?
            .interface(OBJECT_MANAGER_INTERFACE)?
            .build();
        let object_manager_signals =
            MessageStream::for_match_rule(manager_rule, &connection, None).await?;
        let property_rule = MatchRule::builder()
            .msg_type(Type::Signal)
            .sender(SERVICE)?
            .interface(PROPERTIES_INTERFACE)?
            .member("PropertiesChanged")?
            .build();
        let property_changes =
            MessageStream::for_match_rule(property_rule, &connection, None).await?;

        Ok(Self {
            connection,
            owner_changes,
            object_manager_signals,
            property_changes,
            owner: None,
        })
    }

    async fn device_call(&mut self, path: &str, method: &str) -> bool {
        let Some(owner) = self.owner.clone() else {
            return false;
        };
        let Ok(builder) =
            zbus::proxy::Builder::<Proxy<'_>>::new(&self.connection).destination(owner.clone())
        else {
            return false;
        };
        let Ok(builder) = builder.path(path) else {
            return false;
        };
        let Ok(builder) = builder.interface(DEVICE_INTERFACE) else {
            return false;
        };
        let Ok(proxy) = builder.cache_properties(CacheProperties::No).build().await else {
            return false;
        };
        matches!(
            self.owner_changes
                .while_owned(owner.as_str(), proxy.call::<_, _, ()>(method, &()))
                .await,
            Some(Ok(()))
        )
    }
}

impl BluetoothService for BlueZ {
    async fn snapshot(&mut self) -> Option<ManagedSnapshot> {
        self.owner = None;
        let bus = DBusProxy::new(&self.connection).await.ok()?;
        let owner = bus
            .get_name_owner(SERVICE.try_into().ok()?)
            .await
            .ok()?
            .into_inner();
        let manager = ObjectManagerProxy::builder(&self.connection)
            .destination(owner.clone())
            .ok()?
            .path("/")
            .ok()?
            .cache_properties(CacheProperties::No)
            .build()
            .await
            .ok()?;

        let objects = self
            .owner_changes
            .while_owned(owner.as_str(), manager.get_managed_objects())
            .await?
            .ok()?;
        self.owner = Some(owner);

        let mut adapters = Vec::new();
        let mut devices = Vec::new();
        for (path, interfaces) in objects {
            if let Some(props) = interfaces.get(ADAPTER_INTERFACE) {
                let powered = props
                    .get("Powered")
                    .and_then(|value| bool::try_from(value).ok())
                    .unwrap_or(false);
                adapters.push(Adapter {
                    path: path.as_str().to_string(),
                    powered,
                });
            }
            if let Some(props) = interfaces.get(DEVICE_INTERFACE) {
                let Some(adapter) = props
                    .get("Adapter")
                    .and_then(|value| ObjectPath::try_from(&**value).ok())
                    .map(|p| p.as_str().to_string())
                else {
                    continue;
                };
                let alias = props
                    .get("Alias")
                    .and_then(|value| <&str>::try_from(value).ok())
                    .filter(|s| !s.is_empty())
                    .or_else(|| {
                        props
                            .get("Name")
                            .and_then(|value| <&str>::try_from(value).ok())
                            .filter(|s| !s.is_empty())
                    })
                    .or_else(|| {
                        props
                            .get("Address")
                            .and_then(|value| <&str>::try_from(value).ok())
                    })
                    .unwrap_or_default()
                    .to_string();
                let icon = props
                    .get("Icon")
                    .and_then(|value| <&str>::try_from(value).ok())
                    .unwrap_or_default()
                    .to_string();
                let paired = props
                    .get("Paired")
                    .and_then(|value| bool::try_from(value).ok())
                    .unwrap_or(false);
                let connected = props
                    .get("Connected")
                    .and_then(|value| bool::try_from(value).ok())
                    .unwrap_or(false);
                let battery_percentage = interfaces
                    .get(BATTERY_INTERFACE)
                    .and_then(|battery| battery.get("Percentage"))
                    .and_then(|value| u8::try_from(value).ok());

                devices.push(RawDevice {
                    path: path.as_str().to_string(),
                    adapter,
                    alias,
                    icon,
                    paired,
                    connected,
                    battery_percentage,
                });
            }
        }

        Some(ManagedSnapshot { adapters, devices })
    }

    async fn changed(&mut self) -> bool {
        tokio::select! {
            changed = self.owner_changes.changed() => changed,
            signal = self.object_manager_signals.next() => matches!(signal, Some(Ok(_))),
            change = self.property_changes.next() => matches!(change, Some(Ok(_))),
        }
    }

    async fn set_adapter_powered(&mut self, path: &str, powered: bool) -> bool {
        let Some(owner) = self.owner.clone() else {
            return false;
        };
        let Ok(builder) = PropertiesProxy::builder(&self.connection).destination(owner.clone())
        else {
            return false;
        };
        let Ok(builder) = builder.path(path) else {
            return false;
        };
        let Ok(proxy) = builder.cache_properties(CacheProperties::No).build().await else {
            return false;
        };
        let Ok(iface) = ADAPTER_INTERFACE.try_into() else {
            return false;
        };
        matches!(
            self.owner_changes
                .while_owned(
                    owner.as_str(),
                    proxy.set(iface, "Powered", Value::from(powered))
                )
                .await,
            Some(Ok(()))
        )
    }

    async fn connect_device(&mut self, path: &str) -> bool {
        self.device_call(path, "Connect").await
    }

    async fn disconnect_device(&mut self, path: &str) -> bool {
        self.device_call(path, "Disconnect").await
    }
}
