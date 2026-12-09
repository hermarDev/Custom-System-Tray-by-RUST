use std::{sync::OnceLock, time::Duration};

use tokio::{runtime::Runtime, sync::watch};

use crate::{
    battery::{Battery, upower::UPower, watch_battery},
    power_profile::{PowerProfile, Profile, ppd::PowerProfilesDaemon, watch_power_profiles},
};

pub(crate) struct Background {
    pub runtime: Runtime,
    pub battery: watch::Receiver<Option<Battery>>,
    pub power_profile: watch::Receiver<Option<PowerProfile>>,
    pub profile_requests: watch::Sender<Option<Profile>>,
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

            let (status, power_profile) = watch::channel(None);
            let (profile_requests, mut commands) = watch::channel(None);
            runtime.spawn(async move {
                loop {
                    if let Ok(service) = PowerProfilesDaemon::connect().await {
                        // A request from a disconnected daemon should not carry over.
                        commands.mark_unchanged();
                        watch_power_profiles(service, status.clone(), &mut commands).await;
                    }
                    tokio::time::sleep(Duration::from_secs(2)).await;
                }
            });
            Some(Background {
                runtime,
                battery,
                power_profile,
                profile_requests,
            })
        })
        .as_ref()
}
