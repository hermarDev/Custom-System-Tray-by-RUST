use std::{sync::OnceLock, time::Duration};

use tokio::{
    runtime::Runtime,
    sync::{mpsc, watch},
};

use crate::{
    battery::{Battery, upower::UPower, watch_battery},
    brightness::{Command, Display, powerdevil::PowerDevil, watch_brightness},
    night_light::{NightLight, kwin::KWinNightLight, watch_night_light},
    power_profile::{PowerProfile, Profile, ppd::PowerProfilesDaemon, watch_power_profiles},
    vault::{VaultRequest, Vaults, plasma::PlasmaVault, watch_vaults},
};

pub(crate) struct Background {
    pub runtime: Runtime,
    pub battery: watch::Receiver<Option<Battery>>,
    pub brightness: watch::Receiver<Vec<Display>>,
    pub brightness_commands: mpsc::Sender<Command>,
    pub power_profile: watch::Receiver<Option<PowerProfile>>,
    pub profile_requests: watch::Sender<Option<Profile>>,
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
            let (brightness_status, brightness) = watch::channel(Vec::new());
            let (brightness_commands, mut commands) = mpsc::channel(32);
            runtime.spawn(async move {
                loop {
                    if let Ok(device) = PowerDevil::connect().await {
                        while commands.try_recv().is_ok() {}
                        watch_brightness(device, brightness_status.clone(), &mut commands).await;
                    }
                    tokio::time::sleep(Duration::from_secs(2)).await;
                }
            });

            let (profile_status, power_profile) = watch::channel(None);
            let (profile_requests, mut profile_commands) = watch::channel(None);
            runtime.spawn(async move {
                loop {
                    if let Ok(service) = PowerProfilesDaemon::connect().await {
                        // A request from a disconnected daemon should not carry over.
                        profile_commands.mark_unchanged();
                        watch_power_profiles(
                            service,
                            profile_status.clone(),
                            &mut profile_commands,
                        )
                        .await;
                    }
                    tokio::time::sleep(Duration::from_secs(2)).await;
                }
            });

            let (vault_status, vaults) = watch::channel(None);
            let (vault_requests, mut vault_commands) = mpsc::channel(16);
            runtime.spawn(async move {
                loop {
                    if let Ok(service) = PlasmaVault::connect().await {
                        watch_vaults(service, vault_status.clone(), &mut vault_commands).await;
                    }
                    tokio::time::sleep(Duration::from_secs(2)).await;
                }
            });
            Some(Background {
                runtime,
                battery,
                brightness,
                brightness_commands,
                power_profile,
                profile_requests,
                vaults,
                vault_requests,
            })
        })
        .as_ref()
}

pub(crate) async fn watch_kwin(
    mut commands: mpsc::Receiver<()>,
    status: watch::Sender<NightLight>,
) {
    while !commands.is_closed() {
        match KWinNightLight::connect().await {
            Ok(kwin) => watch_night_light(kwin, &mut commands, &status).await,
            Err(_) => tokio::time::sleep(Duration::from_secs(2)).await,
        }
    }
}
