use std::{sync::OnceLock, time::Duration};

use tokio::{
    runtime::Runtime,
    sync::{mpsc, watch},
};

use crate::{
    battery::{Battery, upower::UPower, watch_battery},
    brightness::{Command, Display, powerdevil::PowerDevil, watch_brightness},
    night_light::{NightLight, kwin::KWinNightLight, watch_night_light},
};

pub(crate) struct Background {
    pub runtime: Runtime,
    pub battery: watch::Receiver<Option<Battery>>,
    pub brightness: watch::Receiver<Vec<Display>>,
    pub brightness_commands: mpsc::Sender<Command>,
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
            Some(Background {
                runtime,
                battery,
                brightness,
                brightness_commands,
            })
        })
        .as_ref()
}

pub(crate) async fn watch_kwin(
    mut commands: mpsc::Receiver<()>,
    status: watch::Sender<NightLight>,
) {
    while !commands.is_closed() {
        if let Ok(kwin) = KWinNightLight::connect().await {
            watch_night_light(kwin, &mut commands, &status).await;
        }
        if !commands.is_closed() {
            tokio::time::sleep(Duration::from_secs(2)).await;
        }
    }
}
