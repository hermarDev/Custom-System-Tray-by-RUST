use std::{sync::OnceLock, time::Duration};

use tokio::{
    runtime::Runtime,
    sync::{mpsc, watch},
};

use crate::battery::{Battery, upower::UPower, watch_battery};
use crate::vault::{VaultRequest, Vaults, plasma::PlasmaVault, watch_vaults};

pub(crate) struct Background {
    pub runtime: Runtime,
    pub battery: watch::Receiver<Option<Battery>>,
    pub vaults: watch::Receiver<Option<Vaults>>,
    pub vault_requests: mpsc::Sender<VaultRequest>,
}

pub(crate) fn background() -> Option<&'static Background> {
    static BACKGROUND: OnceLock<Option<Background>> = OnceLock::new();
    BACKGROUND
        .get_or_init(|| {
            let runtime = tokio::runtime::Builder::new_multi_thread()
                .worker_threads(1)
                .thread_name("customtray-dbus")
                .enable_all()
                .build()
                .ok()?;
            let (status, battery) = watch::channel(None);
            runtime.spawn(async move {
                loop {
                    if let Ok(device) = UPower::connect().await {
                        watch_battery(device, status.clone()).await;
                    }
                    tokio::time::sleep(Duration::from_secs(2)).await;
                }
            });
            let (status, vaults) = watch::channel(None);
            let (vault_requests, mut requests) = mpsc::channel(16);
            runtime.spawn(async move {
                loop {
                    if let Ok(service) = PlasmaVault::connect().await {
                        watch_vaults(service, status.clone(), &mut requests).await;
                    }
                    tokio::time::sleep(Duration::from_secs(2)).await;
                }
            });
            Some(Background {
                runtime,
                battery,
                vaults,
                vault_requests,
            })
        })
        .as_ref()
}
