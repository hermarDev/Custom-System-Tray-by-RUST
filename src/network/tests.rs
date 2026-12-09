use std::{
    collections::VecDeque,
    sync::{Arc, Mutex},
    time::Duration,
};

use tokio::sync::{Notify, mpsc, watch};

use super::*;

struct FakeNetwork {
    snapshots: Mutex<VecDeque<Option<NetworkSnapshot>>>,
    commands: Arc<Mutex<Vec<NetworkCommand>>>,
    changed: Arc<Notify>,
    disconnect_on_change: bool,
}

impl FakeNetwork {
    fn new(
        snapshots: Vec<Option<NetworkSnapshot>>,
    ) -> (Self, Arc<Mutex<Vec<NetworkCommand>>>, Arc<Notify>) {
        let commands = Arc::new(Mutex::new(Vec::new()));
        let changed = Arc::new(Notify::new());
        (
            Self {
                snapshots: Mutex::new(snapshots.into()),
                commands: Arc::clone(&commands),
                changed: Arc::clone(&changed),
                disconnect_on_change: false,
            },
            commands,
            changed,
        )
    }
}

impl NetworkService for FakeNetwork {
    async fn snapshot(&mut self) -> Option<NetworkSnapshot> {
        self.snapshots.lock().unwrap().pop_front().unwrap_or(None)
    }

    async fn changed(&mut self) -> bool {
        self.changed.notified().await;
        !self.disconnect_on_change
    }

    async fn perform(&mut self, command: NetworkCommand) {
        self.commands.lock().unwrap().push(command);
    }
}

#[tokio::test]
async fn groups_multi_bssid_aps_by_raw_ssid_matches_saved_profiles_and_sorts_active_first() {
    let snapshot = NetworkSnapshot {
        wifi_enabled: true,
        wifi_hardware_enabled: true,
        wifi_device_path: Some("/org/freedesktop/NetworkManager/Devices/3".into()),
        device_state: 100,
        active_connection_path: Some("/org/freedesktop/NetworkManager/ActiveConnection/5".into()),
        active_ap_path: Some("/org/freedesktop/NetworkManager/AccessPoint/2".into()),
        access_points: vec![
            // Hidden SSID should be ignored from the visible list
            RawAccessPoint {
                path: "/org/freedesktop/NetworkManager/AccessPoint/0".into(),
                ssid: vec![],
                strength: 95,
                flags: 1,
                wpa_flags: 0,
                rsn_flags: 256,
            },
            // Saved, non-active, stronger BSSID (5 GHz)
            RawAccessPoint {
                path: "/org/freedesktop/NetworkManager/AccessPoint/1".into(),
                ssid: b"HomeWifi".to_vec(),
                strength: 88,
                flags: 1,
                wpa_flags: 0,
                rsn_flags: 1416,
            },
            // Active AP on weaker 2.4 GHz BSSID of "Cafe"
            RawAccessPoint {
                path: "/org/freedesktop/NetworkManager/AccessPoint/2".into(),
                ssid: b"Cafe".to_vec(),
                strength: 52,
                flags: 1,
                wpa_flags: 0,
                rsn_flags: 256,
            },
            // Stronger BSSID of "Cafe"
            RawAccessPoint {
                path: "/org/freedesktop/NetworkManager/AccessPoint/3".into(),
                ssid: b"Cafe".to_vec(),
                strength: 79,
                flags: 1,
                wpa_flags: 0,
                rsn_flags: 256,
            },
            // Unsaved Enterprise AP with non-UTF-8 byte
            RawAccessPoint {
                path: "/org/freedesktop/NetworkManager/AccessPoint/4".into(),
                ssid: vec![b'C', b'o', b'r', b'p', 0xff],
                strength: 92,
                flags: 1,
                wpa_flags: 0,
                rsn_flags: 512,
            },
        ],
        saved_profiles: vec![
            SavedProfile {
                path: "/org/freedesktop/NetworkManager/Settings/10".into(),
                ssid: b"HomeWifi".to_vec(),
                mode: "infrastructure".into(),
            },
            SavedProfile {
                path: "/org/freedesktop/NetworkManager/Settings/11".into(),
                ssid: b"Cafe".to_vec(),
                mode: String::new(),
            },
            // Hotspot profile should NOT match infrastructure APs
            SavedProfile {
                path: "/org/freedesktop/NetworkManager/Settings/12".into(),
                ssid: b"MyHotspot".to_vec(),
                mode: "ap".into(),
            },
        ],
        active_hotspot_path: None,
        ..Default::default()
    };

    let (service, _, _) = FakeNetwork::new(vec![Some(snapshot)]);
    let (tx, rx) = watch::channel(None);
    let (_cmd_tx, mut cmd_rx) = mpsc::channel(8);

    let task = tokio::spawn(async move {
        watch_network(service, tx, &mut cmd_rx).await;
    });

    tokio::time::sleep(Duration::from_millis(20)).await;
    let status = rx
        .borrow()
        .clone()
        .expect("network status should be published");
    assert!(status.wifi_enabled);
    assert!(status.connected);
    assert_eq!(status.active_ssid, "Cafe");
    assert_eq!(status.active_strength, 79);
    assert!(status.has_hotspot_profile);
    assert!(!status.hotspot_active);
    assert_eq!(status.access_points.len(), 3);

    // 1. Active network sorted first, keeps highest strength & active AP path
    assert_eq!(status.access_points[0].ssid_display, "Cafe");
    assert!(status.access_points[0].active);
    assert_eq!(status.access_points[0].strength, 79);
    assert_eq!(
        status.access_points[0].ap_path,
        "/org/freedesktop/NetworkManager/AccessPoint/2"
    );
    assert_eq!(
        status.access_points[0].saved_profile_path.as_deref(),
        Some("/org/freedesktop/NetworkManager/Settings/11")
    );
    assert_eq!(status.access_points[0].security, SecurityClass::Psk);

    // 2. Saved network sorted before unsaved even with slightly lower strength
    assert_eq!(status.access_points[1].ssid_display, "HomeWifi");
    assert!(!status.access_points[1].active);
    assert_eq!(status.access_points[1].strength, 88);
    assert_eq!(
        status.access_points[1].saved_profile_path.as_deref(),
        Some("/org/freedesktop/NetworkManager/Settings/10")
    );

    // 3. Unsaved Enterprise network with lossy UTF-8 display
    assert_eq!(status.access_points[2].ssid_display, "Corp\u{FFFD}");
    assert_eq!(status.access_points[2].security, SecurityClass::Enterprise);
    assert_eq!(status.access_points[2].saved_profile_path, None);

    task.abort();
}

#[tokio::test]
async fn dispatches_commands_and_clears_state_on_service_loss() {
    let initial = NetworkSnapshot {
        wifi_enabled: true,
        wifi_hardware_enabled: true,
        wifi_device_path: Some("/org/freedesktop/NetworkManager/Devices/3".into()),
        device_state: 30,
        active_connection_path: None,
        active_ap_path: None,
        access_points: vec![],
        saved_profiles: vec![SavedProfile {
            path: "/org/freedesktop/NetworkManager/Settings/12".into(),
            ssid: b"Hotspot".to_vec(),
            mode: "ap".into(),
        }],
        active_hotspot_path: None,
        ..Default::default()
    };
    let (service, commands, changed) = FakeNetwork::new(vec![Some(initial), None]);
    let (tx, rx) = watch::channel(None);
    let (cmd_tx, mut cmd_rx) = mpsc::channel(8);

    let task = tokio::spawn(async move {
        watch_network(service, tx, &mut cmd_rx).await;
    });

    tokio::time::sleep(Duration::from_millis(20)).await;
    assert!(rx.borrow().is_some());

    cmd_tx
        .send(NetworkCommand::SetWifiEnabled(false))
        .await
        .unwrap();
    cmd_tx
        .send(NetworkCommand::ConnectSaved {
            profile_path: "/org/freedesktop/NetworkManager/Settings/10".into(),
            ap_path: "/org/freedesktop/NetworkManager/AccessPoint/1".into(),
        })
        .await
        .unwrap();
    cmd_tx
        .send(NetworkCommand::ConnectNew {
            ap_path: "/org/freedesktop/NetworkManager/AccessPoint/2".into(),
            ssid: b"Guest".to_vec(),
            security: SecurityClass::Sae,
            passphrase: "secret-password".into(),
        })
        .await
        .unwrap();
    cmd_tx.send(NetworkCommand::ToggleHotspot).await.unwrap();
    cmd_tx.send(NetworkCommand::DisconnectActive).await.unwrap();
    cmd_tx.send(NetworkCommand::RequestScan).await.unwrap();

    tokio::time::sleep(Duration::from_millis(20)).await;
    let recorded = commands.lock().unwrap().clone();
    assert_eq!(recorded.len(), 6);
    assert_eq!(recorded[0], NetworkCommand::SetWifiEnabled(false));
    assert_eq!(recorded[3], NetworkCommand::ToggleHotspot);
    assert_eq!(recorded[4], NetworkCommand::DisconnectActive);
    assert_eq!(recorded[5], NetworkCommand::RequestScan);

    changed.notify_one();
    tokio::time::sleep(Duration::from_millis(20)).await;
    assert!(rx.borrow().is_none());

    task.abort();
}

#[tokio::test]
async fn tracks_wwan_state_when_modem_present_and_dispatches_set_wwan_enabled() {
    let initial = NetworkSnapshot {
        wifi_enabled: false,
        wifi_hardware_enabled: true,
        wwan_enabled: true,
        wwan_hardware_enabled: true,
        has_wwan_device: true,
        ..Default::default()
    };
    let (service, commands, _changed) = FakeNetwork::new(vec![Some(initial)]);
    let (tx, rx) = watch::channel(None);
    let (cmd_tx, mut cmd_rx) = mpsc::channel(8);

    let task = tokio::spawn(async move {
        watch_network(service, tx, &mut cmd_rx).await;
    });

    tokio::time::sleep(Duration::from_millis(20)).await;
    let status = rx.borrow().clone().expect("network status");
    assert!(status.has_wwan_device);
    assert!(status.wwan_enabled);
    assert!(status.wwan_hardware_enabled);

    cmd_tx
        .send(NetworkCommand::SetWwanEnabled(false))
        .await
        .unwrap();
    tokio::time::sleep(Duration::from_millis(20)).await;
    assert_eq!(
        commands.lock().unwrap().as_slice(),
        &[NetworkCommand::SetWwanEnabled(false)]
    );

    task.abort();
}

#[tokio::test]
async fn clears_status_when_changed_returns_false() {
    let initial = NetworkSnapshot {
        wifi_enabled: true,
        wifi_hardware_enabled: true,
        wifi_device_path: Some("/org/freedesktop/NetworkManager/Devices/3".into()),
        device_state: NM_DEVICE_STATE_ACTIVATED,
        ..Default::default()
    };
    let (mut service, _, changed) = FakeNetwork::new(vec![Some(initial)]);
    service.disconnect_on_change = true;
    let (tx, mut rx) = watch::channel(None);
    let (_cmd_tx, mut cmd_rx) = mpsc::channel(8);

    let task = tokio::spawn(async move {
        watch_network(service, tx, &mut cmd_rx).await;
    });

    rx.changed().await.unwrap();
    assert!(rx.borrow().is_some());

    changed.notify_one();
    task.await.unwrap();
    assert!(rx.borrow().is_none());
}
