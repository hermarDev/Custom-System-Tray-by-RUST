use std::{sync::OnceLock, time::Duration};

use tokio::{
    runtime::Runtime,
    sync::{mpsc, watch},
    task::AbortHandle,
};

use crate::{
    airplane_mode::{AirplaneModeCommand, AirplaneModeState, watch_airplane_mode},
    audio::{AudioCommand, AudioState, pulse::PulseAudioBackend, run_audio_loop},
    battery::{Battery, upower::UPower, watch_battery},
    bluetooth::{BluetoothCommand, BluetoothState, bluez::BlueZ, watch_bluetooth},
    brightness::{Command, Display, powerdevil::PowerDevil, watch_brightness},
    dnd::{DndStatus, notifications::PlasmaNotifications, watch_dnd},
    network::{NetworkCommand, NetworkStatus, networkmanager::NetworkManager, watch_network},
    night_light::{NightLight, kwin::KWinNightLight, watch_night_light},
    power_action::{
        PowerActionCommand, PowerActions, system::SystemPowerActions, watch_power_actions,
    },
    power_profile::{PowerProfile, Profile, ppd::PowerProfilesDaemon, watch_power_profiles},
    vault::{VaultRequest, Vaults, plasma::PlasmaVault, watch_vaults},
};

pub(crate) struct Background {
    pub runtime: Runtime,
    pub airplane_mode: watch::Receiver<AirplaneModeState>,
    pub airplane_mode_commands: mpsc::Sender<AirplaneModeCommand>,
    pub audio: watch::Receiver<AudioState>,
    pub audio_commands: mpsc::Sender<AudioCommand>,
    pub battery: watch::Receiver<Option<Battery>>,
    pub bluetooth: watch::Receiver<Option<BluetoothState>>,
    pub bluetooth_commands: mpsc::Sender<BluetoothCommand>,
    pub brightness: watch::Receiver<Vec<Display>>,
    pub brightness_commands: mpsc::Sender<Command>,
    pub dnd: watch::Receiver<DndStatus>,
    pub dnd_commands: mpsc::Sender<()>,
    pub network: watch::Receiver<Option<NetworkStatus>>,
    pub network_commands: mpsc::Sender<NetworkCommand>,
    pub power_action: watch::Receiver<PowerActions>,
    pub power_action_commands: mpsc::Sender<PowerActionCommand>,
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
            let (audio_status, audio) = watch::channel(AudioState::default());
            let (audio_commands, mut audio_cmd_rx) = mpsc::channel(64);
            runtime.spawn(async move {
                run_audio_loop(
                    PulseAudioBackend::connect,
                    audio_status,
                    &mut audio_cmd_rx,
                    Duration::from_millis(250),
                    Duration::from_secs(2),
                )
                .await;
            });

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
                        while vault_commands.try_recv().is_ok() {}
                        watch_vaults(service, vault_status.clone(), &mut vault_commands).await;
                    }
                    tokio::time::sleep(Duration::from_secs(2)).await;
                }
            });

            let (bluetooth_status, bluetooth) = watch::channel(None);
            let (bluetooth_commands, mut bt_commands) = mpsc::channel(16);
            runtime.spawn(async move {
                loop {
                    if let Ok(service) = BlueZ::connect().await {
                        while bt_commands.try_recv().is_ok() {}
                        watch_bluetooth(service, bluetooth_status.clone(), &mut bt_commands).await;
                    }
                    tokio::time::sleep(Duration::from_secs(2)).await;
                }
            });

            let (network_status, network) = watch::channel(None);
            let (network_commands, mut net_cmds) = mpsc::channel(16);
            runtime.spawn(async move {
                loop {
                    if let Ok(service) = NetworkManager::connect().await {
                        while net_cmds.try_recv().is_ok() {}
                        watch_network(service, network_status.clone(), &mut net_cmds).await;
                    }
                    tokio::time::sleep(Duration::from_secs(2)).await;
                }
            });

            let (airplane_status, airplane_mode) = watch::channel(AirplaneModeState::default());
            let (airplane_mode_commands, mut airplane_cmds) = mpsc::channel(16);
            {
                let net_rx = network.clone();
                let bt_rx = bluetooth.clone();
                let net_cmd_tx = network_commands.clone();
                let bt_cmd_tx = bluetooth_commands.clone();
                runtime.spawn(async move {
                    watch_airplane_mode(
                        net_rx,
                        bt_rx,
                        net_cmd_tx,
                        bt_cmd_tx,
                        airplane_status,
                        &mut airplane_cmds,
                    )
                    .await;
                });
            }

            let (dnd_status, dnd) = watch::channel(DndStatus::default());
            let (dnd_commands, mut dnd_cmds) = mpsc::channel(16);
            runtime.spawn(async move {
                while !dnd_cmds.is_closed() {
                    match PlasmaNotifications::connect().await {
                        Ok(service) => {
                            while dnd_cmds.try_recv().is_ok() {}
                            watch_dnd(service, &mut dnd_cmds, &dnd_status).await;
                            if !dnd_cmds.is_closed() {
                                tokio::time::sleep(Duration::from_millis(200)).await;
                            }
                        }
                        Err(_) => tokio::time::sleep(Duration::from_secs(2)).await,
                    }
                }
            });

            let (power_action_status, power_action) = watch::channel(PowerActions::default());
            let (power_action_commands, mut power_action_cmds) = mpsc::channel(16);
            runtime.spawn(async move {
                while !power_action_cmds.is_closed() {
                    match SystemPowerActions::connect().await {
                        Ok(service) => {
                            while power_action_cmds.try_recv().is_ok() {}
                            watch_power_actions(
                                service,
                                &mut power_action_cmds,
                                &power_action_status,
                            )
                            .await;
                            if !power_action_cmds.is_closed() {
                                tokio::time::sleep(Duration::from_millis(200)).await;
                            }
                        }
                        Err(_) => tokio::time::sleep(Duration::from_secs(2)).await,
                    }
                }
            });
            Some(Background {
                runtime,
                airplane_mode,
                airplane_mode_commands,
                audio,
                audio_commands,
                battery,
                bluetooth,
                bluetooth_commands,
                brightness,
                brightness_commands,
                dnd,
                dnd_commands,
                network,
                network_commands,
                power_action,
                power_action_commands,
                power_profile,
                profile_requests,
                vaults,
                vault_requests,
            })
        })
        .as_ref()
}

pub(crate) struct Subscription(AbortHandle);

impl Drop for Subscription {
    fn drop(&mut self) {
        self.0.abort();
    }
}

pub(crate) fn spawn_watch<T, F>(
    mut receiver: watch::Receiver<T>,
    mut publish: F,
) -> Option<Subscription>
where
    T: Clone + Send + Sync + 'static,
    F: FnMut(T) -> bool + Send + 'static,
{
    let background = background()?;
    let handle = background.runtime.spawn(async move {
        loop {
            let value = receiver.borrow_and_update().clone();
            if !publish(value) {
                break;
            }
            if receiver.changed().await.is_err() {
                break;
            }
        }
    });
    Some(Subscription(handle.abort_handle()))
}

pub(crate) async fn watch_kwin(
    mut commands: mpsc::Receiver<()>,
    status: watch::Sender<NightLight>,
) {
    while !commands.is_closed() {
        match KWinNightLight::connect().await {
            Ok(kwin) => {
                watch_night_light(kwin, &mut commands, &status).await;
                if !commands.is_closed() {
                    // Stay well below tst_reattach.qml's 1500 ms replacement-owner timeout.
                    tokio::time::sleep(Duration::from_millis(200)).await;
                }
            }
            Err(_) => tokio::time::sleep(Duration::from_secs(2)).await,
        }
    }
}
