#[cfg(any(feature = "qt-plugin", test))]
mod airplane_mode;
#[cfg(any(feature = "qt-plugin", test))]
mod audio;
#[cfg(feature = "qt-plugin")]
mod audio_controller;
#[cfg(any(feature = "qt-plugin", test))]
mod battery;
#[cfg(feature = "qt-plugin")]
mod battery_controller;
#[cfg(any(feature = "qt-plugin", test))]
mod bluetooth;
#[cfg(feature = "qt-plugin")]
mod bluetooth_controller;
#[cfg(any(feature = "qt-plugin", test))]
mod brightness;
#[cfg(feature = "qt-plugin")]
mod brightness_controller;
#[cfg(any(feature = "qt-plugin", test))]
mod dnd;
#[cfg(feature = "qt-plugin")]
mod dnd_controller;
#[cfg(any(feature = "qt-plugin", test))]
mod network;
#[cfg(feature = "qt-plugin")]
mod network_controller;
#[cfg(any(feature = "qt-plugin", test))]
mod night_light;
#[cfg(feature = "qt-plugin")]
mod night_light_controller;
#[cfg(feature = "qt-plugin")]
mod plugin;
#[cfg(any(feature = "qt-plugin", test))]
mod power_action;
#[cfg(feature = "qt-plugin")]
mod power_action_controller;
#[cfg(any(feature = "qt-plugin", test))]
mod power_profile;
#[cfg(feature = "qt-plugin")]
mod power_profile_controller;
#[cfg(feature = "qt-plugin")]
mod runtime;
#[cfg(feature = "qt-plugin")]
mod service_owner;
#[cfg(any(feature = "qt-plugin", test))]
mod vault;
#[cfg(feature = "qt-plugin")]
mod vault_controller;

#[cfg(any(feature = "qt-plugin", test))]
pub(crate) fn publish_if_changed<T: PartialEq>(status: &tokio::sync::watch::Sender<T>, next: T) {
    status.send_if_modified(|current| {
        if *current == next {
            return false;
        }
        *current = next;
        true
    });
}
