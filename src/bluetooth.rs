#[cfg(feature = "qt-plugin")]
pub(crate) mod bluez;

#[cfg(test)]
mod tests;

use tokio::sync::{mpsc, watch};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Adapter {
    pub path: String,
    pub powered: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PairedDevice {
    pub path: String,
    pub adapter: String,
    pub name: String,
    pub icon_name: String,
    pub connected: bool,
    pub battery_percentage: Option<u8>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct BluetoothState {
    pub powered: bool,
    pub adapters: Vec<Adapter>,
    pub connected_count: usize,
    pub devices: Vec<PairedDevice>,
}

impl BluetoothState {
    fn from_snapshot(snapshot: &ManagedSnapshot) -> Option<Self> {
        if snapshot.adapters.is_empty() {
            return None;
        }
        let powered = snapshot.adapters.iter().any(|adapter| adapter.powered);
        let mut devices: Vec<PairedDevice> = snapshot
            .devices
            .iter()
            .filter(|device| {
                device.paired
                    && snapshot
                        .adapters
                        .iter()
                        .any(|adapter| adapter.path == device.adapter)
            })
            .map(|device| PairedDevice {
                path: device.path.clone(),
                adapter: device.adapter.clone(),
                name: device.alias.clone(),
                icon_name: device.icon.clone(),
                connected: device.connected,
                battery_percentage: device
                    .connected
                    .then_some(device.battery_percentage)
                    .flatten(),
            })
            .collect();
        devices.sort_by(|a, b| {
            b.connected
                .cmp(&a.connected)
                .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
                .then_with(|| a.path.cmp(&b.path))
        });
        let connected_count = devices.iter().filter(|device| device.connected).count();
        Some(Self {
            powered,
            adapters: snapshot.adapters.clone(),
            connected_count,
            devices,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum BluetoothCommand {
    SetPowered(bool),
    SetAdapterPowered { path: String, powered: bool },
    Connect(String),
    Disconnect(String),
}

#[derive(Clone, Debug)]
pub(crate) struct ManagedSnapshot {
    pub adapters: Vec<Adapter>,
    pub devices: Vec<RawDevice>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RawDevice {
    pub path: String,
    pub adapter: String,
    pub alias: String,
    pub icon: String,
    pub paired: bool,
    pub connected: bool,
    pub battery_percentage: Option<u8>,
}

pub(crate) trait BluetoothService {
    async fn snapshot(&mut self) -> Option<ManagedSnapshot>;
    async fn changed(&mut self) -> bool;
    async fn set_adapter_powered(&mut self, path: &str, powered: bool) -> bool;
    async fn connect_device(&mut self, path: &str) -> bool;
    async fn disconnect_device(&mut self, path: &str) -> bool;
}

pub(crate) async fn watch_bluetooth(
    mut service: impl BluetoothService,
    status: watch::Sender<Option<BluetoothState>>,
    commands: &mut mpsc::Receiver<BluetoothCommand>,
) {
    loop {
        let snapshot = service.snapshot().await;
        let state = snapshot.as_ref().and_then(BluetoothState::from_snapshot);
        status.send_if_modified(|current| {
            if *current == state {
                return false;
            }
            *current = state;
            true
        });

        tokio::select! {
            biased;
            changed = service.changed() => {
                if !changed {
                    break;
                }
            }
            command = commands.recv() => {
                let Some(command) = command else {
                    break;
                };
                match command {
                    BluetoothCommand::SetPowered(powered) => {
                        if let Some(snap) = &snapshot {
                            for adapter in &snap.adapters {
                                service.set_adapter_powered(&adapter.path, powered).await;
                            }
                        }
                    }
                    BluetoothCommand::SetAdapterPowered { path, powered } => {
                        if snapshot
                            .as_ref()
                            .is_some_and(|snap| snap.adapters.iter().any(|a| a.path == path))
                        {
                            service.set_adapter_powered(&path, powered).await;
                        }
                    }
                    BluetoothCommand::Connect(path) => {
                        if snapshot.as_ref().is_some_and(|snap| {
                            snap.devices.iter().any(|d| d.paired && d.path == path)
                        }) {
                            service.connect_device(&path).await;
                        }
                    }
                    BluetoothCommand::Disconnect(path) => {
                        if snapshot.as_ref().is_some_and(|snap| {
                            snap.devices.iter().any(|d| d.paired && d.path == path)
                        }) {
                            service.disconnect_device(&path).await;
                        }
                    }
                }
            }
        }
    }
    status.send_if_modified(|current| current.take().is_some());
}
