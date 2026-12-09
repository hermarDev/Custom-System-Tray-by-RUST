use std::time::Duration;

use tokio::sync::{mpsc, watch};

use crate::{
    bluetooth::{Adapter, BluetoothCommand, BluetoothState},
    network::{NetworkCommand, NetworkStatus},
};

use super::{AirplaneModeCommand, AirplaneModeState, watch_airplane_mode};

fn net_status(wifi: bool, wifi_hw: bool, wwan: Option<(bool, bool)>) -> NetworkStatus {
    NetworkStatus {
        has_wifi_device: true,
        wifi_enabled: wifi,
        wifi_hardware_enabled: wifi_hw,
        has_wwan_device: wwan.is_some(),
        wwan_enabled: wwan.is_some_and(|(enabled, _)| enabled),
        wwan_hardware_enabled: wwan.is_some_and(|(_, hw)| hw),
        ..Default::default()
    }
}

fn bt_state(adapters: Vec<(&str, bool)>) -> BluetoothState {
    let adapters: Vec<Adapter> = adapters
        .into_iter()
        .map(|(path, powered)| Adapter {
            path: path.to_string(),
            powered,
        })
        .collect();
    let powered = adapters.iter().any(|a| a.powered);
    BluetoothState {
        powered,
        adapters,
        connected_count: 0,
        devices: Vec::new(),
    }
}

#[tokio::test]
async fn enabling_snapshots_and_disables_all_radios_and_disabling_restores_prior_states() {
    let (net_tx, net_rx) = watch::channel(Some(net_status(true, true, Some((false, true)))));
    let (bt_tx, bt_rx) = watch::channel(Some(bt_state(vec![
        ("/org/bluez/hci0", true),
        ("/org/bluez/hci1", false),
    ])));
    let (net_cmd_tx, mut net_cmd_rx) = mpsc::channel(16);
    let (bt_cmd_tx, mut bt_cmd_rx) = mpsc::channel(16);
    let (status_tx, mut status_rx) = watch::channel(AirplaneModeState::default());
    let (cmd_tx, mut cmd_rx) = mpsc::channel(16);

    let task = tokio::spawn(async move {
        watch_airplane_mode(net_rx, bt_rx, net_cmd_tx, bt_cmd_tx, status_tx, &mut cmd_rx).await;
    });

    tokio::time::sleep(Duration::from_millis(20)).await;
    assert_eq!(
        *status_rx.borrow_and_update(),
        AirplaneModeState {
            available: true,
            active: false,
        }
    );

    cmd_tx
        .send(AirplaneModeCommand::SetActive(true))
        .await
        .unwrap();
    tokio::time::sleep(Duration::from_millis(20)).await;

    assert_eq!(
        net_cmd_rx.try_recv().ok(),
        Some(NetworkCommand::SetWifiEnabled(false))
    );
    assert!(net_cmd_rx.try_recv().is_err());
    assert_eq!(
        bt_cmd_rx.try_recv().ok(),
        Some(BluetoothCommand::SetAdapterPowered {
            path: "/org/bluez/hci0".into(),
            powered: false,
        })
    );
    assert!(bt_cmd_rx.try_recv().is_err());

    // Simulate radios reflecting off state
    net_tx
        .send(Some(net_status(false, true, Some((false, true)))))
        .unwrap();
    bt_tx
        .send(Some(bt_state(vec![
            ("/org/bluez/hci0", false),
            ("/org/bluez/hci1", false),
        ])))
        .unwrap();
    tokio::time::sleep(Duration::from_millis(20)).await;
    assert_eq!(
        *status_rx.borrow_and_update(),
        AirplaneModeState {
            available: true,
            active: true,
        }
    );

    // Disable Airplane Mode: only Wi-Fi and hci0 (which were on) should be restored;
    // WWAN and hci1 (which were off) must stay off.
    cmd_tx
        .send(AirplaneModeCommand::SetActive(false))
        .await
        .unwrap();
    tokio::time::sleep(Duration::from_millis(20)).await;

    assert_eq!(
        net_cmd_rx.try_recv().ok(),
        Some(NetworkCommand::SetWifiEnabled(true))
    );
    assert!(net_cmd_rx.try_recv().is_err());
    assert_eq!(
        bt_cmd_rx.try_recv().ok(),
        Some(BluetoothCommand::SetAdapterPowered {
            path: "/org/bluez/hci0".into(),
            powered: true,
        })
    );
    assert!(bt_cmd_rx.try_recv().is_err());

    task.abort();
}

#[tokio::test]
async fn reflects_external_radio_changes_and_handles_partial_or_blocked_radios() {
    let ethernet_only = NetworkStatus {
        has_wifi_device: false,
        has_wwan_device: false,
        ..Default::default()
    };
    let (net_tx, net_rx) = watch::channel(Some(ethernet_only));
    let (bt_tx, bt_rx) = watch::channel(None);
    let (net_cmd_tx, mut net_cmd_rx) = mpsc::channel(16);
    let (bt_cmd_tx, mut bt_cmd_rx) = mpsc::channel(16);
    let (status_tx, mut status_rx) = watch::channel(AirplaneModeState::default());
    let (cmd_tx, mut cmd_rx) = mpsc::channel(16);

    let task = tokio::spawn(async move {
        watch_airplane_mode(net_rx, bt_rx, net_cmd_tx, bt_cmd_tx, status_tx, &mut cmd_rx).await;
    });

    tokio::time::sleep(Duration::from_millis(20)).await;
    assert_eq!(
        *status_rx.borrow_and_update(),
        AirplaneModeState {
            available: false,
            active: false,
        }
    );

    // Wi-Fi hardware-blocked (rfkill) + no Bluetooth -> available and already active.
    net_tx.send(Some(net_status(true, false, None))).unwrap();
    tokio::time::sleep(Duration::from_millis(20)).await;
    assert_eq!(
        *status_rx.borrow_and_update(),
        AirplaneModeState {
            available: true,
            active: true,
        }
    );

    // Bluetooth appears powered on -> active becomes false.
    bt_tx
        .send(Some(bt_state(vec![("/org/bluez/hci0", true)])))
        .unwrap();
    tokio::time::sleep(Duration::from_millis(20)).await;
    assert_eq!(
        *status_rx.borrow_and_update(),
        AirplaneModeState {
            available: true,
            active: false,
        }
    );

    // Toggle enables Airplane Mode (turns BT off; Wi-Fi is already hardware-blocked,
    // though soft WirelessEnabled=true is also turned off).
    cmd_tx.send(AirplaneModeCommand::Toggle).await.unwrap();
    tokio::time::sleep(Duration::from_millis(20)).await;
    assert_eq!(
        net_cmd_rx.try_recv().ok(),
        Some(NetworkCommand::SetWifiEnabled(false))
    );
    assert_eq!(
        bt_cmd_rx.try_recv().ok(),
        Some(BluetoothCommand::SetAdapterPowered {
            path: "/org/bluez/hci0".into(),
            powered: false,
        })
    );

    // Bluetooth turns off -> active becomes true; then Network disappears -> still available via BT.
    bt_tx
        .send(Some(bt_state(vec![("/org/bluez/hci0", false)])))
        .unwrap();
    net_tx.send(None).unwrap();
    tokio::time::sleep(Duration::from_millis(20)).await;
    assert_eq!(
        *status_rx.borrow_and_update(),
        AirplaneModeState {
            available: true,
            active: true,
        }
    );

    // Toggle off while Network is unavailable restores BT without crashing.
    cmd_tx.send(AirplaneModeCommand::Toggle).await.unwrap();
    tokio::time::sleep(Duration::from_millis(20)).await;
    assert!(net_cmd_rx.try_recv().is_err());
    assert_eq!(
        bt_cmd_rx.try_recv().ok(),
        Some(BluetoothCommand::SetAdapterPowered {
            path: "/org/bluez/hci0".into(),
            powered: true,
        })
    );

    task.abort();
}
