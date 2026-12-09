#[cfg(feature = "qt-plugin")]
fn main() {
    use cxx_qt_build::{CxxQtBuilder, PluginType, QmlModule};

    let builder = CxxQtBuilder::new_qml_module(
        QmlModule::new("dev.hermar.customtray").plugin_type(PluginType::Dynamic),
    )
    .file("src/airplane_mode_controller.rs")
    .file("src/audio_controller.rs")
    .file("src/battery_controller.rs")
    .file("src/bluetooth_controller.rs")
    .file("src/brightness_controller.rs")
    .file("src/dnd_controller.rs")
    .file("src/network_controller.rs")
    .file("src/night_light_controller.rs")
    .file("src/power_action_controller.rs")
    .file("src/power_profile_controller.rs")
    .file("src/vault_controller.rs");

    // SAFETY: Only rename moc's two C functions. Their signatures stay unchanged.
    unsafe {
        builder.cc_builder(|cc| {
            cc.flag_if_supported("-Wno-sfinae-incomplete");
            cc.define("qt_plugin_instance", "customtray_plugin_instance");
            cc.define(
                "qt_plugin_query_metadata_v2",
                "customtray_plugin_query_metadata",
            );
        })
    }
    .build();
}

#[cfg(not(feature = "qt-plugin"))]
fn main() {}
