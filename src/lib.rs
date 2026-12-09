#[cfg(any(feature = "qt-plugin", test))]
mod battery;
#[cfg(feature = "qt-plugin")]
mod battery_controller;
#[cfg(feature = "qt-plugin")]
mod plugin;
#[cfg(any(feature = "qt-plugin", test))]
mod power_profile;
#[cfg(feature = "qt-plugin")]
mod power_profile_controller;
#[cfg(feature = "qt-plugin")]
mod runtime;
