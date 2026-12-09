#[cfg(any(feature = "qt-plugin", test))]
mod battery;
#[cfg(feature = "qt-plugin")]
mod battery_controller;
#[cfg(any(feature = "qt-plugin", test))]
mod brightness;
#[cfg(feature = "qt-plugin")]
mod brightness_controller;
#[cfg(feature = "qt-plugin")]
mod plugin;
#[cfg(feature = "qt-plugin")]
mod runtime;
