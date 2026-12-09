# KDE Plasma 6.8 Session D-Bus Interfaces

Research notes grounded in primary sources: local Fedora 45 / KDE Plasma `6.8.4` compiled shared libraries (`Q_CLASSINFO("D-Bus Introspection", ...)`, `nm -DC`, UTF-16LE literals) and upstream KDE repositories.

> **Verification boundary:** Live user session D-Bus introspection (`busctl --user`) was unavailable in the sandbox (`Connection refused` on `/run/user/1000/bus`). Definitions below were extracted from compiled Plasma `6.8.4` binaries and upstream headers.

---

## 1. Night Light (`org.kde.KWin.NightLight`)

**Primary sources:** `/usr/lib64/qt6/plugins/kwin/plugins/nightlight.so`, `/usr/lib64/qt6/qml/org/kde/plasma/private/brightnesscontrolplugin/libbrightnesscontrolplugin.so`, `invent.kde.org/plasma/kwin`.

**Plasma 6 change:** Replaced Plasma 5's `org.kde.kwin.ColorCorrect` at `/ColorCorrect` (confirmed absent from `nightlight.so` and `libkwin.so.6`).

- **Bus:** Session
- **Service name:** `org.kde.KWin.NightLight` (also exposed via `org.kde.KWin`)
- **Object path:** `/org/kde/KWin/NightLight`
- **Interface:** `org.kde.KWin.NightLight`

| Kind | Member | Signature / Type | Access / Notes |
| :--- | :--- | :--- | :--- |
| Method | `inhibit` | `() -> (u cookie)` | Inhibits Night Light; returns cookie |
| Method | `uninhibit` | `(u cookie) -> ()` | Releases inhibition |
| Method | `preview` | `(u temperature) -> ()` | Temporarily previews Kelvin temperature |
| Method | `stopPreview` | `() -> ()` | Ends preview |
| Property | `inhibited` | `b` | `read` |
| Property | `enabled` | `b` | `read` |
| Property | `running` | `b` | `read` |
| Property | `available` | `b` | `read` |
| Property | `currentTemperature` | `u` | `read` (Kelvin) |
| Property | `targetTemperature` | `u` | `read` (Kelvin) |
| Property | `mode` | `u` | `read` |
| Property | `daylight` | `b` | `read` |
| Property | `previousTransitionDateTime` | `t` | `read` |
| Property | `previousTransitionDuration` | `u` | `read` |
| Property | `scheduledTransitionDateTime` | `t` | `read` |
| Property | `scheduledTransitionDuration` | `u` | `read` |

All properties are read-only; state changes use standard `org.freedesktop.DBus.Properties.PropertiesChanged`. Also shipped locally: `/usr/share/dbus-1/interfaces/org.kde.NightTime.xml` (`org.kde.NightTime.Manager` at `/org/kde/NightTime/Manager`).

---

## 2. Screen Brightness (`org.kde.ScreenBrightness`)

**Primary sources:** `/usr/lib64/libpowerdevilcore.so.2`, `/usr/lib64/qt6/plugins/powerdevil/action/powerdevil_brightnesscontrolaction.so`, `/usr/lib64/qt6/plugins/powerdevil/action/powerdevil_screenbrightnesscontrolaction.so`, `invent.kde.org/plasma/powerdevil` (`daemon/dbus/`).

**Plasma 6 change:** Starting in Plasma 6.2, PowerDevil introduced per-display `org.kde.ScreenBrightness` + `org.kde.ScreenBrightness.Display`. Legacy `org.kde.Solid.PowerManagement.Actions.BrightnessControl` remains for backward compatibility.

### Primary Per-Display API (Plasma 6.2+ / 6.8.4)
- **Bus:** Session
- **Service name:** `org.kde.ScreenBrightness`

**Manager Object (`/org/kde/ScreenBrightness`, interface `org.kde.ScreenBrightness`):**

| Kind | Member | Signature / Type | Notes |
| :--- | :--- | :--- | :--- |
| Property | `DisplaysDBusNames` | `as` (`read`) | Active controllable display names (e.g. `display0`) |
| Method | `AdjustBrightnessRatio` | `(d delta, u flags)` | Relative adjustment across displays |
| Method | `AdjustBrightnessRatioWithContext` | `(d delta, u flags, s source_client_context)` | Same with client context |
| Method | `AdjustBrightnessStep` | `(u step_action, u flags)` | Step adjustment |
| Method | `AdjustBrightnessStepWithContext` | `(u step_action, u flags, s source_client_context)` | Step adjustment with client context |
| Signal | `DisplayAdded` | `(s display_dbus_name)` | Display registered |
| Signal | `DisplayRemoved` | `(s display_dbus_name)` | Display removed |
| Signal | `BrightnessChanged` | `(s display_dbus_name, i brightness, s source_client_name, s source_client_context)` | Brightness changed |
| Signal | `BrightnessRangeChanged` | `(s display_dbus_name, i max_brightness, i brightness)` | Range/value changed |

**Per-Display Object (`/org/kde/ScreenBrightness/<display_dbus_name>`, interface `org.kde.ScreenBrightness.Display`):**

| Kind | Member | Signature / Type | Notes |
| :--- | :--- | :--- | :--- |
| Property | `Label` | `s` (`read`) | Human-readable display label |
| Property | `IsInternal` | `b` (`read`) | `true` for built-in panel |
| Property | `MaxBrightness` | `i` (`read`) | Maximum brightness value |
| Property | `Brightness` | `i` (`read`) | Current brightness value |
| Method | `SetBrightness` | `(i brightness, u flags)` | Set target brightness |
| Method | `SetBrightnessWithContext` | `(i brightness, u flags, s source_client_context)` | Set brightness with client context |

### Legacy Global API
- **Bus:** Session · **Service:** `org.kde.Solid.PowerManagement` · **Path:** `/org/kde/Solid/PowerManagement/Actions/BrightnessControl` · **Interface:** `org.kde.Solid.PowerManagement.Actions.BrightnessControl`
- **Methods:** `setBrightness(i)`, `setBrightnessSilent(i)`, `brightness() -> i`, `brightnessMax() -> i`, `brightnessMin() -> i`, `knownSafeBrightnessMin() -> i`, `brightnessSteps() -> i`

---

## 3. Plasma Vault (`org.kde.plasmavault`)

**Primary sources:** `/usr/lib64/qt6/plugins/kf6/kded/plasmavault.so`, `/usr/lib64/qt6/plugins/plasma/applets/org.kde.plasma.vault.so`, [Plasma 6.8.4 `service.h`](https://github.com/KDE/plasma-vault/blob/v6.8.4/kded/service.h), [Plasma 6.8.4 `vaultinfo.h`](https://github.com/KDE/plasma-vault/blob/v6.8.4/common/vaultinfo.h).

- **Bus:** Session (`kded6`)
- **Service name:** `org.kde.kded6` (Plasma 5 used `org.kde.kded5`)
- **Object path:** `/modules/plasmavault`
- **Interface:** `org.kde.plasmavault` (exported via `Q_CLASSINFO("D-Bus Interface", "org.kde.plasmavault")` on `PlasmaVaultService`)

**`Q_SCRIPTABLE` Methods:**
- `availableDevices()` -> `PlasmaVault::VaultInfoList` (`a(sssqsasb)`)
- `hasOpenVaults()` -> `bool`
- `openVault(QString device)`, `closeVault(QString device)`, `forceCloseVault(QString device)`
- `closeAllVaults()`, `forceCloseAllVaults()`
- `configureVault(QString device)`, `deleteVault(QString device, QString name)`
- `openVaultInFileManager(QString device)`
- `requestNewVault()`, `requestImportVault()`, `updateStatus()`

**Signals:**
- `vaultAdded(PlasmaVault::VaultInfo vaultData)`
- `vaultChanged(PlasmaVault::VaultInfo vaultData)`
- `vaultRemoved(QString device)`
- `hasOpenVaultsChanged(bool)`

**`VaultInfo` wire layout (`(sssqsasb)`):**
Fields in wire order: name (`s`), encrypted device path (`s`), mount point (`s`), unsigned 16-bit status (`q`), message (`s`), activities (`as`), offline-only flag (`b`). Status values for an open and a closed vault are `1` and `2`, respectively (`vaultinfo.h`).
