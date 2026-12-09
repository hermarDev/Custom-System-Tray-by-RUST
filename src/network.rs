#[cfg(feature = "qt-plugin")]
pub(crate) mod networkmanager;
#[cfg(test)]
mod tests;

use std::collections::HashMap;

use tokio::sync::{mpsc, watch};

const NM_DEVICE_STATE_PREPARE: u32 = 40;
const NM_DEVICE_STATE_SECONDARIES: u32 = 90;
const NM_DEVICE_STATE_ACTIVATED: u32 = 100;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum SecurityClass {
    Open,
    Psk,
    Sae,
    Enterprise,
    Wep,
}

impl SecurityClass {
    pub(crate) fn from_flags(flags: u32, wpa_flags: u32, rsn_flags: u32) -> Self {
        const AP_PRIVACY: u32 = 1;
        const SEC_KEY_MGMT_PSK: u32 = 256;
        const SEC_KEY_MGMT_802_1X: u32 = 512;
        const SEC_KEY_MGMT_SAE: u32 = 1024;
        const SEC_KEY_MGMT_EAP_SUITE_B_192: u32 = 8192;

        if (wpa_flags & SEC_KEY_MGMT_802_1X) != 0
            || (rsn_flags & (SEC_KEY_MGMT_802_1X | SEC_KEY_MGMT_EAP_SUITE_B_192)) != 0
        {
            return Self::Enterprise;
        }
        let has_psk = (wpa_flags & SEC_KEY_MGMT_PSK) != 0 || (rsn_flags & SEC_KEY_MGMT_PSK) != 0;
        let has_sae = (rsn_flags & SEC_KEY_MGMT_SAE) != 0;
        if has_sae && !has_psk {
            return Self::Sae;
        }
        if has_psk || has_sae {
            return Self::Psk;
        }
        if (flags & AP_PRIVACY) != 0 {
            return Self::Wep;
        }
        Self::Open
    }

    #[cfg(feature = "qt-plugin")]
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Psk => "psk",
            Self::Sae => "sae",
            Self::Enterprise => "enterprise",
            Self::Wep => "wep",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RawAccessPoint {
    pub path: String,
    pub ssid: Vec<u8>,
    pub strength: u8,
    pub flags: u32,
    pub wpa_flags: u32,
    pub rsn_flags: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SavedProfile {
    pub path: String,
    pub ssid: Vec<u8>,
    pub mode: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct NetworkSnapshot {
    pub wifi_enabled: bool,
    pub wifi_hardware_enabled: bool,
    pub wwan_enabled: bool,
    pub wwan_hardware_enabled: bool,
    pub has_wwan_device: bool,
    pub wifi_device_path: Option<String>,
    pub device_state: u32,
    pub active_connection_path: Option<String>,
    pub active_ap_path: Option<String>,
    pub access_points: Vec<RawAccessPoint>,
    pub saved_profiles: Vec<SavedProfile>,
    pub active_hotspot_path: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct AccessPointGroup {
    pub ssid_raw: Vec<u8>,
    pub ssid_display: String,
    pub ap_path: String,
    pub strength: u8,
    pub security: SecurityClass,
    pub saved_profile_path: Option<String>,
    pub active: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct NetworkStatus {
    pub wifi_enabled: bool,
    pub wifi_hardware_enabled: bool,
    pub has_wifi_device: bool,
    pub wwan_enabled: bool,
    pub wwan_hardware_enabled: bool,
    pub has_wwan_device: bool,
    pub connected: bool,
    pub connecting: bool,
    pub active_ssid: String,
    pub active_strength: u8,
    pub active_connection_path: Option<String>,
    pub has_hotspot_profile: bool,
    pub hotspot_active: bool,
    pub access_points: Vec<AccessPointGroup>,
}

impl NetworkStatus {
    #[cfg(feature = "qt-plugin")]
    pub(crate) fn icon_name(&self) -> &'static str {
        if !self.wifi_enabled || !self.wifi_hardware_enabled {
            return "network-wireless-offline-symbolic";
        }
        if self.hotspot_active {
            return "network-wireless-hotspot-symbolic";
        }
        if self.connecting {
            return "network-wireless-acquiring-symbolic";
        }
        if !self.connected {
            return "network-wireless-disconnected-symbolic";
        }
        match self.active_strength {
            75..=100 => "network-wireless-signal-excellent-symbolic",
            50..=74 => "network-wireless-signal-good-symbolic",
            25..=49 => "network-wireless-signal-ok-symbolic",
            1..=24 => "network-wireless-signal-weak-symbolic",
            _ => "network-wireless-signal-none-symbolic",
        }
    }
}

impl NetworkSnapshot {
    pub(crate) fn into_status(self) -> NetworkStatus {
        let has_wifi_device = self.wifi_device_path.is_some();
        let hotspot_active = self.active_hotspot_path.is_some();
        let has_hotspot_profile = self.saved_profiles.iter().any(|p| p.mode == "ap");

        let mut infra_profiles: HashMap<Vec<u8>, String> = HashMap::new();
        for profile in &self.saved_profiles {
            if (profile.mode.is_empty() || profile.mode == "infrastructure")
                && !profile.ssid.is_empty()
            {
                infra_profiles
                    .entry(profile.ssid.clone())
                    .or_insert_with(|| profile.path.clone());
            }
        }

        let mut groups: HashMap<(Vec<u8>, SecurityClass), AccessPointGroup> = HashMap::new();
        for ap in self.access_points {
            if ap.ssid.is_empty() {
                continue;
            }
            let security = SecurityClass::from_flags(ap.flags, ap.wpa_flags, ap.rsn_flags);
            let is_active = self.active_ap_path.as_deref() == Some(ap.path.as_str());
            let key = (ap.ssid.clone(), security);
            groups
                .entry(key)
                .and_modify(|group| {
                    if ap.strength > group.strength {
                        group.strength = ap.strength;
                        if !group.active {
                            group.ap_path = ap.path.clone();
                        }
                    }
                    if is_active {
                        group.active = true;
                        group.ap_path = ap.path.clone();
                    }
                })
                .or_insert_with(|| AccessPointGroup {
                    ssid_display: String::from_utf8_lossy(&ap.ssid).into_owned(),
                    saved_profile_path: infra_profiles.get(&ap.ssid).cloned(),
                    ssid_raw: ap.ssid,
                    ap_path: ap.path,
                    strength: ap.strength,
                    security,
                    active: is_active,
                });
        }

        let mut access_points: Vec<AccessPointGroup> = groups.into_values().collect();
        access_points.sort_by(|a, b| {
            b.active
                .cmp(&a.active)
                .then_with(|| {
                    b.saved_profile_path
                        .is_some()
                        .cmp(&a.saved_profile_path.is_some())
                })
                .then_with(|| b.strength.cmp(&a.strength))
                .then_with(|| a.ssid_display.cmp(&b.ssid_display))
        });

        let active_group = access_points.iter().find(|g| g.active);
        let active_ssid = active_group
            .map(|g| g.ssid_display.clone())
            .unwrap_or_default();
        let active_strength = active_group.map(|g| g.strength).unwrap_or(0);
        let connected = !hotspot_active
            && self.device_state == NM_DEVICE_STATE_ACTIVATED
            && !active_ssid.is_empty();
        let connecting = !hotspot_active
            && (NM_DEVICE_STATE_PREPARE..=NM_DEVICE_STATE_SECONDARIES).contains(&self.device_state);

        NetworkStatus {
            wifi_enabled: self.wifi_enabled,
            wifi_hardware_enabled: self.wifi_hardware_enabled,
            has_wifi_device,
            wwan_enabled: self.wwan_enabled,
            wwan_hardware_enabled: self.wwan_hardware_enabled,
            has_wwan_device: self.has_wwan_device,
            connected,
            connecting,
            active_ssid,
            active_strength,
            active_connection_path: self.active_connection_path,
            has_hotspot_profile,
            hotspot_active,
            access_points,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum NetworkCommand {
    SetWifiEnabled(bool),
    SetWwanEnabled(bool),
    ConnectSaved {
        profile_path: String,
        ap_path: String,
    },
    ConnectNew {
        ap_path: String,
        ssid: Vec<u8>,
        security: SecurityClass,
        passphrase: String,
    },
    DisconnectActive,
    ToggleHotspot,
    RequestScan,
}

pub(crate) trait NetworkService {
    async fn snapshot(&mut self) -> Option<NetworkSnapshot>;
    async fn changed(&mut self) -> bool;
    async fn perform(&mut self, command: NetworkCommand);
}

fn publish(status: &watch::Sender<Option<NetworkStatus>>, next: Option<NetworkStatus>) {
    status.send_if_modified(|current| {
        if *current == next {
            return false;
        }
        *current = next;
        true
    });
}

pub(crate) async fn watch_network(
    mut service: impl NetworkService,
    status: watch::Sender<Option<NetworkStatus>>,
    commands: &mut mpsc::Receiver<NetworkCommand>,
) {
    'watch: loop {
        let next = service.snapshot().await.map(NetworkSnapshot::into_status);
        publish(&status, next);

        loop {
            tokio::select! {
                biased;
                changed = service.changed() => {
                    if !changed {
                        break 'watch;
                    }
                    break;
                }
                command = commands.recv() => {
                    let Some(command) = command else {
                        break 'watch;
                    };
                    service.perform(command).await;
                }
            }
        }
    }
    publish(&status, None);
}
