#[cfg(any(feature = "qt-plugin", test))]
mod battery;
#[cfg(feature = "qt-plugin")]
mod battery_controller;
#[cfg(feature = "qt-plugin")]
mod plugin;
#[cfg(feature = "qt-plugin")]
mod runtime;
#[cfg(any(feature = "qt-plugin", test))]
mod vault;
#[cfg(feature = "qt-plugin")]
mod vault_controller;
