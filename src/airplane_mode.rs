#[cfg(test)]
mod tests;

use tokio::sync::{mpsc, watch};

use crate::{
    bluetooth::{BluetoothCommand, BluetoothState},
    network::{NetworkCommand, NetworkStatus},
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct AirplaneModeState {
    pub available: bool,
    pub active: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AirplaneModeCommand {
    Toggle,
    SetActive(bool),
}

#[derive(Clone, Debug, Default)]
struct RadioSnapshot {
    wifi: Option<bool>,
    wwan: Option<bool>,
    adapters: Vec<(String, bool)>,
}

fn derive_state(
    network: Option<&NetworkStatus>,
    bluetooth: Option<&BluetoothState>,
) -> AirplaneModeState {
    let has_wifi = network.is_some_and(|n| n.has_wifi_device);
    let has_wwan = network.is_some_and(|n| n.has_wwan_device);
    let has_bt = bluetooth.is_some();
    let available = has_wifi || has_wwan || has_bt;

    let wifi_on =
        network.is_some_and(|n| n.has_wifi_device && n.wifi_enabled && n.wifi_hardware_enabled);
    let wwan_on =
        network.is_some_and(|n| n.has_wwan_device && n.wwan_enabled && n.wwan_hardware_enabled);
    let bt_on = bluetooth.is_some_and(|b| b.powered);

    AirplaneModeState {
        available,
        active: available && !wifi_on && !wwan_on && !bt_on,
    }
}

pub(crate) async fn watch_airplane_mode(
    mut network: watch::Receiver<Option<NetworkStatus>>,
    mut bluetooth: watch::Receiver<Option<BluetoothState>>,
    network_commands: mpsc::Sender<NetworkCommand>,
    bluetooth_commands: mpsc::Sender<BluetoothCommand>,
    status: watch::Sender<AirplaneModeState>,
    commands: &mut mpsc::Receiver<AirplaneModeCommand>,
) {
    let mut saved_snapshot: Option<RadioSnapshot> = None;
    let mut was_active = false;

    loop {
        let net = network.borrow_and_update().clone();
        let bt = bluetooth.borrow_and_update().clone();
        let state = derive_state(net.as_ref(), bt.as_ref());

        if was_active && !state.active {
            saved_snapshot = None;
        }
        was_active = state.active;

        status.send_if_modified(|current| {
            if *current == state {
                return false;
            }
            *current = state;
            true
        });

        tokio::select! {
            changed = network.changed() => {
                if changed.is_err() {
                    break;
                }
            }
            changed = bluetooth.changed() => {
                if changed.is_err() {
                    break;
                }
            }
            command = commands.recv() => {
                let Some(command) = command else {
                    break;
                };
                if !state.available {
                    continue;
                }
                let target = match command {
                    AirplaneModeCommand::Toggle => !state.active,
                    AirplaneModeCommand::SetActive(active) => active,
                };
                if target == state.active {
                    continue;
                }
                if target {
                    let snapshot = RadioSnapshot {
                        wifi: net.as_ref().filter(|n| n.has_wifi_device).map(|n| n.wifi_enabled),
                        wwan: net.as_ref().filter(|n| n.has_wwan_device).map(|n| n.wwan_enabled),
                        adapters: bt
                            .as_ref()
                            .map(|b| b.adapters.iter().map(|a| (a.path.clone(), a.powered)).collect())
                            .unwrap_or_default(),
                    };
                    saved_snapshot = Some(snapshot);

                    if net.as_ref().is_some_and(|n| n.has_wifi_device && n.wifi_enabled) {
                        let _ = network_commands.send(NetworkCommand::SetWifiEnabled(false)).await;
                    }
                    if net.as_ref().is_some_and(|n| n.has_wwan_device && n.wwan_enabled) {
                        let _ = network_commands.send(NetworkCommand::SetWwanEnabled(false)).await;
                    }
                    if let Some(b) = &bt {
                        for adapter in &b.adapters {
                            if adapter.powered {
                                let _ = bluetooth_commands
                                    .send(BluetoothCommand::SetAdapterPowered {
                                        path: adapter.path.clone(),
                                        powered: false,
                                    })
                                    .await;
                            }
                        }
                    }
                } else if let Some(snapshot) = saved_snapshot.take() {
                    if snapshot.wifi == Some(true)
                        && net.as_ref().is_some_and(|n| n.has_wifi_device)
                    {
                        let _ = network_commands.send(NetworkCommand::SetWifiEnabled(true)).await;
                    }
                    if snapshot.wwan == Some(true)
                        && net.as_ref().is_some_and(|n| n.has_wwan_device)
                    {
                        let _ = network_commands.send(NetworkCommand::SetWwanEnabled(true)).await;
                    }
                    for (path, powered) in snapshot.adapters {
                        if powered
                            && bt
                                .as_ref()
                                .is_some_and(|b| b.adapters.iter().any(|a| a.path == path))
                        {
                            let _ = bluetooth_commands
                                .send(BluetoothCommand::SetAdapterPowered {
                                    path,
                                    powered: true,
                                })
                                .await;
                        }
                    }
                } else {
                    if net.as_ref().is_some_and(|n| n.has_wifi_device) {
                        let _ = network_commands.send(NetworkCommand::SetWifiEnabled(true)).await;
                    }
                    if net.as_ref().is_some_and(|n| n.has_wwan_device) {
                        let _ = network_commands.send(NetworkCommand::SetWwanEnabled(true)).await;
                    }
                    if bt.is_some() {
                        let _ = bluetooth_commands
                            .send(BluetoothCommand::SetPowered(true))
                            .await;
                    }
                }
            }
        }
    }
}
