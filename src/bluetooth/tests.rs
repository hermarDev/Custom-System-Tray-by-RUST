use std::time::Duration;

use tokio::sync::{mpsc, watch};

use super::{
    Adapter, BluetoothCommand, BluetoothService, BluetoothState, ManagedSnapshot, RawDevice,
    watch_bluetooth,
};

struct FakeBluetooth {
    snapshot: Option<ManagedSnapshot>,
    changes: mpsc::Receiver<Option<ManagedSnapshot>>,
    powered_calls: Vec<(String, bool)>,
    connect_calls: Vec<String>,
    disconnect_calls: Vec<String>,
    updates: mpsc::Sender<(String, Option<bool>, Option<u8>)>,
}

impl BluetoothService for FakeBluetooth {
    async fn snapshot(&mut self) -> Option<ManagedSnapshot> {
        self.snapshot.as_ref().map(|snap| ManagedSnapshot {
            adapters: snap.adapters.clone(),
            devices: snap.devices.clone(),
        })
    }

    async fn changed(&mut self) -> bool {
        if let Some(next) = self.changes.recv().await {
            self.snapshot = next;
            true
        } else {
            false
        }
    }

    async fn set_adapter_powered(&mut self, path: &str, powered: bool) -> bool {
        self.powered_calls.push((path.to_string(), powered));
        if let Some(snap) = &mut self.snapshot
            && let Some(adapter) = snap.adapters.iter_mut().find(|a| a.path == path)
        {
            adapter.powered = powered;
            let _ = self
                .updates
                .try_send((path.to_string(), Some(powered), None));
            return true;
        }
        false
    }

    async fn connect_device(&mut self, path: &str) -> bool {
        self.connect_calls.push(path.to_string());
        if let Some(snap) = &mut self.snapshot
            && let Some(device) = snap.devices.iter_mut().find(|d| d.path == path)
        {
            device.connected = true;
            return true;
        }
        false
    }

    async fn disconnect_device(&mut self, path: &str) -> bool {
        self.disconnect_calls.push(path.to_string());
        if let Some(snap) = &mut self.snapshot
            && let Some(device) = snap.devices.iter_mut().find(|d| d.path == path)
        {
            device.connected = false;
            return true;
        }
        false
    }
}

type ServiceHarness = (
    mpsc::Sender<Option<ManagedSnapshot>>,
    mpsc::Sender<BluetoothCommand>,
    watch::Receiver<Option<BluetoothState>>,
    mpsc::Receiver<(String, Option<bool>, Option<u8>)>,
);

fn spawn_watcher(initial: Option<ManagedSnapshot>) -> ServiceHarness {
    let (changes_tx, changes_rx) = mpsc::channel(4);
    let (cmd_tx, mut cmd_rx) = mpsc::channel(8);
    let (status_tx, status_rx) = watch::channel(None);
    let (updates_tx, updates_rx) = mpsc::channel(8);
    tokio::spawn(async move {
        watch_bluetooth(
            FakeBluetooth {
                snapshot: initial,
                changes: changes_rx,
                powered_calls: Vec::new(),
                connect_calls: Vec::new(),
                disconnect_calls: Vec::new(),
                updates: updates_tx,
            },
            status_tx,
            &mut cmd_rx,
        )
        .await;
    });
    (changes_tx, cmd_tx, status_rx, updates_rx)
}

async fn wait_for_update(observed: &mut watch::Receiver<Option<BluetoothState>>) {
    tokio::time::timeout(Duration::from_secs(1), observed.changed())
        .await
        .expect("timed out waiting for bluetooth state")
        .expect("bluetooth watcher exited unexpectedly");
}

#[tokio::test]
async fn aggregates_multiple_adapters_and_filters_paired_devices() {
    let initial = ManagedSnapshot {
        adapters: vec![
            Adapter {
                path: "/org/bluez/hci1".into(),
                powered: false,
            },
            Adapter {
                path: "/org/bluez/custom2".into(),
                powered: true,
            },
        ],
        devices: vec![
            RawDevice {
                path: "/org/bluez/hci1/dev_AA_BB_CC_DD_EE_01".into(),
                adapter: "/org/bluez/hci1".into(),
                alias: "Unpaired Speaker".into(),
                icon: "audio-card".into(),
                paired: false,
                connected: false,
                battery_percentage: None,
            },
            RawDevice {
                path: "/org/bluez/custom2/dev_11_22_33_44_55_66".into(),
                adapter: "/org/bluez/custom2".into(),
                alias: "Headphones".into(),
                icon: "audio-headset".into(),
                paired: true,
                connected: true,
                battery_percentage: Some(85),
            },
            RawDevice {
                path: "/org/bluez/hci1/dev_77_88_99_AA_BB_CC".into(),
                adapter: "/org/bluez/hci1".into(),
                alias: "Mouse".into(),
                icon: "input-mouse".into(),
                paired: true,
                connected: false,
                battery_percentage: Some(40),
            },
        ],
    };

    let (_changes, _cmds, mut observed, _updates) = spawn_watcher(Some(initial));
    wait_for_update(&mut observed).await;

    let state = observed
        .borrow()
        .clone()
        .expect("bluetooth should be available");
    assert!(state.powered);
    assert_eq!(state.connected_count, 1);
    assert_eq!(state.devices.len(), 2);
    assert_eq!(state.devices[0].name, "Headphones");
    assert_eq!(state.devices[0].battery_percentage, Some(85));
    assert_eq!(state.devices[1].name, "Mouse");
    // Disconnected device does not report battery percentage.
    assert_eq!(state.devices[1].battery_percentage, None);
}

#[tokio::test]
async fn toggles_power_across_all_adapters_and_connects_paired_devices() {
    let initial = ManagedSnapshot {
        adapters: vec![
            Adapter {
                path: "/org/bluez/hci1".into(),
                powered: false,
            },
            Adapter {
                path: "/org/bluez/hci2".into(),
                powered: true,
            },
        ],
        devices: vec![RawDevice {
            path: "/org/bluez/hci1/dev_77_88_99_AA_BB_CC".into(),
            adapter: "/org/bluez/hci1".into(),
            alias: "Mouse".into(),
            icon: "input-mouse".into(),
            paired: true,
            connected: false,
            battery_percentage: None,
        }],
    };

    let (changes, cmds, mut observed, mut updates) = spawn_watcher(Some(initial.clone()));
    wait_for_update(&mut observed).await;
    assert!(observed.borrow().as_ref().unwrap().powered);

    cmds.send(BluetoothCommand::SetPowered(false))
        .await
        .unwrap();
    let first = updates.recv().await.unwrap();
    let second = updates.recv().await.unwrap();
    assert_eq!(first, ("/org/bluez/hci1".into(), Some(false), None));
    assert_eq!(second, ("/org/bluez/hci2".into(), Some(false), None));
    wait_for_update(&mut observed).await;
    assert!(!observed.borrow().as_ref().unwrap().powered);

    cmds.send(BluetoothCommand::Connect(
        "/org/bluez/hci1/dev_77_88_99_AA_BB_CC".into(),
    ))
    .await
    .unwrap();
    wait_for_update(&mut observed).await;
    assert_eq!(observed.borrow().as_ref().unwrap().connected_count, 1);

    // Battery1 appears dynamically when connected and disappears when removed.
    let mut with_battery = initial;
    with_battery.devices[0].connected = true;
    with_battery.devices[0].battery_percentage = Some(72);
    changes.send(Some(with_battery.clone())).await.unwrap();
    wait_for_update(&mut observed).await;
    assert_eq!(
        observed.borrow().as_ref().unwrap().devices[0].battery_percentage,
        Some(72)
    );

    with_battery.devices[0].battery_percentage = None;
    changes.send(Some(with_battery)).await.unwrap();
    wait_for_update(&mut observed).await;
    assert_eq!(
        observed.borrow().as_ref().unwrap().devices[0].battery_percentage,
        None
    );

    cmds.send(BluetoothCommand::Disconnect(
        "/org/bluez/hci1/dev_77_88_99_AA_BB_CC".into(),
    ))
    .await
    .unwrap();
    wait_for_update(&mut observed).await;
    assert_eq!(observed.borrow().as_ref().unwrap().connected_count, 0);
}

#[tokio::test]
async fn hides_without_adapters_or_service_and_recovers_on_reattach() {
    let (changes, _cmds, mut observed, _updates) = spawn_watcher(Some(ManagedSnapshot {
        adapters: Vec::new(),
        devices: Vec::new(),
    }));
    // No adapters -> remains None (unavailable).
    assert!(observed.borrow().is_none());

    // Service loss -> remains None.
    changes.send(None).await.unwrap();
    assert!(observed.borrow().is_none());

    // Adapter appears -> becomes available.
    changes
        .send(Some(ManagedSnapshot {
            adapters: vec![Adapter {
                path: "/org/bluez/hci3".into(),
                powered: true,
            }],
            devices: Vec::new(),
        }))
        .await
        .unwrap();
    wait_for_update(&mut observed).await;
    assert!(observed.borrow().as_ref().unwrap().powered);

    // Service lost -> becomes None again.
    changes.send(None).await.unwrap();
    wait_for_update(&mut observed).await;
    assert!(observed.borrow().is_none());
}

#[tokio::test]
async fn exposes_per_adapter_power_and_targets_single_adapter() {
    let initial = ManagedSnapshot {
        adapters: vec![
            Adapter {
                path: "/org/bluez/hci1".into(),
                powered: true,
            },
            Adapter {
                path: "/org/bluez/hci2".into(),
                powered: false,
            },
        ],
        devices: Vec::new(),
    };
    let (_changes, cmds, mut observed, mut updates) = spawn_watcher(Some(initial));
    wait_for_update(&mut observed).await;
    let state = observed.borrow().clone().unwrap();
    assert_eq!(
        state.adapters,
        vec![
            Adapter {
                path: "/org/bluez/hci1".into(),
                powered: true,
            },
            Adapter {
                path: "/org/bluez/hci2".into(),
                powered: false,
            },
        ]
    );

    cmds.send(BluetoothCommand::SetAdapterPowered {
        path: "/org/bluez/hci2".into(),
        powered: true,
    })
    .await
    .unwrap();
    let update = updates.recv().await.unwrap();
    assert_eq!(update, ("/org/bluez/hci2".into(), Some(true), None));
}
