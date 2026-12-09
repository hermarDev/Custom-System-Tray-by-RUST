use std::pin::Pin;

use cxx_qt::{CxxQtType, Initialize, Threading};
use cxx_qt_lib::{QList, QMap, QMapPair_QString_QVariant, QString, QVariant};

use crate::{
    airplane_mode::{AirplaneModeCommand, AirplaneModeState},
    network::{AccessPointGroup, NetworkCommand, NetworkStatus},
    runtime::{Subscription, background, spawn_watch},
};

#[cxx_qt::bridge]
mod ffi {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
        include!("cxx-qt-lib/qvariant.h");
        type QVariant = cxx_qt_lib::QVariant;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(bool, available, READ, NOTIFY = status_changed)]
        #[qproperty(bool, wifi_enabled, cxx_name = "wifiEnabled", READ, NOTIFY = status_changed)]
        #[qproperty(bool, wifi_hardware_enabled, cxx_name = "wifiHardwareEnabled", READ, NOTIFY = status_changed)]
        #[qproperty(bool, connected, READ, NOTIFY = status_changed)]
        #[qproperty(bool, connecting, READ, NOTIFY = status_changed)]
        #[qproperty(QString, active_ssid, cxx_name = "activeSsid", READ, NOTIFY = status_changed)]
        #[qproperty(QString, icon_name, cxx_name = "iconName", READ, NOTIFY = status_changed)]
        #[qproperty(bool, has_hotspot_profile, cxx_name = "hasHotspotProfile", READ, NOTIFY = status_changed)]
        #[qproperty(bool, hotspot_active, cxx_name = "hotspotActive", READ, NOTIFY = status_changed)]
        #[qproperty(QVariant, access_points, cxx_name = "accessPoints", READ, NOTIFY = status_changed)]
        #[qproperty(bool, airplane_mode_available, cxx_name = "airplaneModeAvailable", READ, NOTIFY = status_changed)]
        #[qproperty(bool, airplane_mode_active, cxx_name = "airplaneModeActive", READ, NOTIFY = status_changed)]
        type NetworkController = super::NetworkControllerRust;

        #[qsignal]
        #[cxx_name = "statusChanged"]
        fn status_changed(self: Pin<&mut NetworkController>);

        #[qinvokable]
        #[cxx_name = "setWifiEnabled"]
        fn set_wifi_enabled(self: &NetworkController, enabled: bool);

        #[qinvokable]
        #[cxx_name = "toggleWifi"]
        fn toggle_wifi(self: &NetworkController);

        #[qinvokable]
        #[cxx_name = "connectSaved"]
        fn connect_saved(self: &NetworkController, profile_path: &QString, ap_path: &QString);

        #[qinvokable]
        #[cxx_name = "connectWithPassphrase"]
        fn connect_with_passphrase(
            self: &NetworkController,
            ap_path: &QString,
            passphrase: &QString,
        );

        #[qinvokable]
        #[cxx_name = "disconnectActive"]
        fn disconnect_active(self: &NetworkController);

        #[qinvokable]
        #[cxx_name = "toggleHotspot"]
        fn toggle_hotspot(self: &NetworkController);

        #[qinvokable]
        #[cxx_name = "toggleAirplaneMode"]
        fn toggle_airplane_mode(self: &NetworkController);
    }

    impl cxx_qt::Threading for NetworkController {}
    impl cxx_qt::Initialize for NetworkController {}
}

pub struct NetworkControllerRust {
    available: bool,
    wifi_enabled: bool,
    wifi_hardware_enabled: bool,
    connected: bool,
    connecting: bool,
    active_ssid: QString,
    icon_name: QString,
    has_hotspot_profile: bool,
    hotspot_active: bool,
    access_points: QVariant,
    raw_access_points: Vec<AccessPointGroup>,
    airplane_mode_available: bool,
    airplane_mode_active: bool,
    updates: Option<Subscription>,
    airplane_updates: Option<Subscription>,
}

impl Default for NetworkControllerRust {
    fn default() -> Self {
        Self {
            available: false,
            wifi_enabled: false,
            wifi_hardware_enabled: false,
            connected: false,
            connecting: false,
            active_ssid: QString::default(),
            icon_name: QString::from("network-wireless-disconnected-symbolic"),
            has_hotspot_profile: false,
            hotspot_active: false,
            access_points: QVariant::from(&QList::<QVariant>::default()),
            raw_access_points: Vec::new(),
            airplane_mode_available: false,
            airplane_mode_active: false,
            updates: None,
            airplane_updates: None,
        }
    }
}

impl Initialize for ffi::NetworkController {
    fn initialize(mut self: Pin<&mut Self>) {
        let Some(background) = background() else {
            return;
        };
        let qt_thread = self.qt_thread();
        self.as_mut().rust_mut().updates = spawn_watch(background.network.clone(), move |status| {
            qt_thread
                .queue(move |controller| controller.apply(status))
                .is_ok()
        });
        let qt_thread = self.qt_thread();
        self.as_mut().rust_mut().airplane_updates =
            spawn_watch(background.airplane_mode.clone(), move |state| {
                qt_thread
                    .queue(move |controller| controller.apply_airplane_mode(state))
                    .is_ok()
            });
    }
}

impl ffi::NetworkController {
    fn apply(mut self: Pin<&mut Self>, status: Option<NetworkStatus>) {
        let mut data = self.as_mut().rust_mut();
        match status {
            Some(status) if status.has_wifi_device => {
                data.available = true;
                data.wifi_enabled = status.wifi_enabled;
                data.wifi_hardware_enabled = status.wifi_hardware_enabled;
                data.connected = status.connected;
                data.connecting = status.connecting;
                data.active_ssid = QString::from(&status.active_ssid);
                data.icon_name = QString::from(status.icon_name());
                data.has_hotspot_profile = status.has_hotspot_profile;
                data.hotspot_active = status.hotspot_active;

                let list: QList<QVariant> = status
                    .access_points
                    .iter()
                    .map(|ap| {
                        let mut row = QMap::<QMapPair_QString_QVariant>::default();
                        row.insert(
                            QString::from("ssid"),
                            QVariant::from(&QString::from(&ap.ssid_display)),
                        );
                        row.insert(
                            QString::from("apPath"),
                            QVariant::from(&QString::from(&ap.ap_path)),
                        );
                        row.insert(
                            QString::from("strength"),
                            QVariant::from(&(ap.strength as i32)),
                        );
                        row.insert(
                            QString::from("security"),
                            QVariant::from(&QString::from(ap.security.as_str())),
                        );
                        row.insert(
                            QString::from("saved"),
                            QVariant::from(&ap.saved_profile_path.is_some()),
                        );
                        row.insert(
                            QString::from("profilePath"),
                            QVariant::from(&QString::from(
                                ap.saved_profile_path.as_deref().unwrap_or(""),
                            )),
                        );
                        row.insert(QString::from("active"), QVariant::from(&ap.active));
                        QVariant::from(&row)
                    })
                    .collect();
                data.access_points = QVariant::from(&list);
                data.raw_access_points = status.access_points;
            }
            _ => {
                data.available = false;
                data.wifi_enabled = false;
                data.wifi_hardware_enabled = false;
                data.connected = false;
                data.connecting = false;
                data.active_ssid = QString::default();
                data.icon_name = QString::from("network-wireless-disconnected-symbolic");
                data.has_hotspot_profile = false;
                data.hotspot_active = false;
                data.access_points = QVariant::from(&QList::<QVariant>::default());
                data.raw_access_points.clear();
            }
        }
        self.status_changed();
    }

    fn set_wifi_enabled(&self, enabled: bool) {
        self.send(NetworkCommand::SetWifiEnabled(enabled));
    }

    fn toggle_wifi(&self) {
        self.send(NetworkCommand::SetWifiEnabled(!self.rust().wifi_enabled));
    }

    fn connect_saved(&self, profile_path: &QString, ap_path: &QString) {
        self.send(NetworkCommand::ConnectSaved {
            profile_path: profile_path.into(),
            ap_path: ap_path.into(),
        });
    }

    fn connect_with_passphrase(&self, ap_path: &QString, passphrase: &QString) {
        let ap_path_str: String = ap_path.into();
        let Some(ap) = self
            .rust()
            .raw_access_points
            .iter()
            .find(|ap| ap.ap_path == ap_path_str)
        else {
            return;
        };
        self.send(NetworkCommand::ConnectNew {
            ap_path: ap_path_str,
            ssid: ap.ssid_raw.clone(),
            security: ap.security,
            passphrase: passphrase.into(),
        });
    }

    fn disconnect_active(&self) {
        self.send(NetworkCommand::DisconnectActive);
    }

    fn apply_airplane_mode(mut self: Pin<&mut Self>, state: AirplaneModeState) {
        let mut data = self.as_mut().rust_mut();
        data.airplane_mode_available = state.available;
        data.airplane_mode_active = state.active;
        self.status_changed();
    }

    fn toggle_hotspot(&self) {
        self.send(NetworkCommand::ToggleHotspot);
    }

    fn toggle_airplane_mode(&self) {
        if let Some(background) = background() {
            let _ = background
                .airplane_mode_commands
                .try_send(AirplaneModeCommand::Toggle);
        }
    }

    fn send(&self, command: NetworkCommand) {
        if let Some(background) = background() {
            let _ = background.network_commands.try_send(command);
        }
    }
}
