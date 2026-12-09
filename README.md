# Control Tray

Control Tray is a standalone Plasma 6 panel widget. The Compact Strip shows
Battery charge on horizontal panels, a Battery icon on vertical panels,
active/inhibited Night Light, non-balanced Power Profiles, and open Plasma Vaults.
Left-click to open or close the Expanded Popup with charge state and time
estimates, per-display Screen Brightness sliders, Night Light inhibit toggle,
3-way Power Profile selector, and inline Plasma Vault open/close/browse controls.
Scroll over the Compact Strip to adjust the built-in display (or first
controllable display) brightness, and middle-click to toggle Night Light.
When Battery is unavailable, the strip shows a brightness icon.

## Build and test

Install Rust, CMake 3.26+, a C++ compiler, the host Qt 6 Core and QML development
tools, and Plasma 6. Build with the same Qt installation that runs
`plasmashell`. The target desktop uses Plasma 6.8.4 and Qt 6.11.2.

```sh
cargo test --locked
cmake -S . -B build
cmake --build build
ctest --test-dir build --output-on-failure
```

Cargo tests use fake UPower, PowerDevil, KWin Night Light, Power Profiles,
and Plasma Vault adapters. CTest checks the QML views and compiled
`dev.hermar.customtray` module offscreen. It also uses Qt DBus and
`dbus-run-session` to exercise service re-attachment on a private bus.

## Install for your user

```sh
cmake --build build --target install-local
```

The default prefix is `~/.local`. The target also writes
`plasma-workspace/env/customtray-qml.sh` under `$XDG_CONFIG_HOME` (default
`~/.config`). The drop-in keeps any existing `QML_IMPORT_PATH` entries.

First install:

1. Log out and back in so `plasmashell` picks up `customtray-qml.sh`.
2. Right-click the panel -> **Enter Edit Mode** -> **Add Widgets...** and add **Control Tray**.

To preview in a standalone window before logging out:

```sh
source ~/.config/plasma-workspace/env/customtray-qml.sh
plasmawindowed dev.hermar.customtray
```

### Replace overlapping System Tray entries

**Control Tray** replaces the Power/Battery, Brightness/Night Light, and Vault
applets, while leaving Audio, Network, Bluetooth, Notifications, and app tray
icons to the default **System Tray**:

1. Right-click **System Tray** -> **Configure System Tray...** -> **Entries**.
2. Set **Brightness and Color**, **Power and Battery**, and **Vaults** to **Disabled**.

### Reload after code changes

After the first login, you do not need to log out again to load code edits:

```sh
./scripts/check.sh
cmake --build build --target install-local
systemctl --user restart plasma-plasmashell.service
```

For packaging, use `cmake --install build --prefix <prefix>` or stage with
`DESTDIR`. This installs the plasmoid and QML module under that prefix.
To stage the user-local layout including the session drop-in, set `DESTDIR`
when running the `install-local` target.
