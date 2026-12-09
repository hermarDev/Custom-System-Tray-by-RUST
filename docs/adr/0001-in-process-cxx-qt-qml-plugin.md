# In-process cxx-qt dynamic QML plugin with per-subsystem controllers

We implement the **Control Tray** backend as a single in-process `cxx-qt` dynamic QML plugin (`cdylib`, QML URI `dev.hermar.customtray`) loaded directly by `plasmashell`, exposing five focused `#[qml_element]` controller QObjects (`NightLightController`, `BrightnessController`, `BatteryController`, `PowerProfileController`, `VaultController`) backed by one shared `tokio` + `zbus` background runtime marshalling updates via `CxxQtThread`. This avoids maintaining a separate helper daemon and custom IPC hop while keeping QML bindings isolated per **Subsystem**.

## Considered Options

- **Standalone Rust D-Bus daemon + pure QML plasmoid**: Decouples from host Qt 6 ABI upgrades, but adds a second process lifecycle, systemd unit, and a custom D-Bus API layer just to proxy existing system/session D-Bus interfaces.
- **Single monolithic `TrayBackend` QObject**: Simpler boilerplate, but couples unrelated **Subsystem** signals and re-renders into one god-object.

## Consequences

- The `.so` plugin must be built against the host's Qt 6 ABI (recompilation required across Qt minor ABI breaks).
- User-local installs (`~/.local/lib64/qml/`) require `QML_IMPORT_PATH` configured via `~/.config/plasma-workspace/env/` because `QT_INSTALL_QML` points only to `/usr/lib64/qt6/qml`.
- `cxx-qt` permits only one `PluginType::Dynamic` module per `cdylib`, so all five controllers live in `dev.hermar.customtray`.
