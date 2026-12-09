# System Power D-Bus Interfaces (`UPower` and `tuned-ppd`)

Research notes grounded in live `busctl --system introspect` / `GetAll` calls and installed package files on Fedora 45 (`upower-1.91.5-1.fc45.x86_64`, `tuned-ppd-2.29.0-1.fc45.noarch`).

---

## 1. UPower (`org.freedesktop.UPower`)

**Primary sources:** Live `busctl --system introspect` on `org.freedesktop.UPower` (`/org/freedesktop/UPower`, `/org/freedesktop/UPower/devices/DisplayDevice`, `battery_BAT0`) and `upower.freedesktop.org/docs/`.

- **Bus:** System
- **Service name:** `org.freedesktop.UPower`

**Daemon Object (`/org/freedesktop/UPower`, interface `org.freedesktop.UPower`):**

| Kind | Member | Signature / Type | Observed Live Value / Notes |
| :--- | :--- | :--- | :--- |
| Method | `EnumerateDevices` | `() -> ao` | All power device paths |
| Method | `EnumerateKbdBacklights` | `() -> ao` | Keyboard backlight object paths |
| Method | `GetCriticalAction` | `() -> s` | Configured critical power action |
| Method | `GetDisplayDevice` | `() -> o` | Composite path (`/org/freedesktop/UPower/devices/DisplayDevice`) |
| Property | `DaemonVersion` | `s` (`read`, `emits-change`) | `"1.91.5"` |
| Property | `LidIsClosed` | `b` (`read`, `emits-change`) | `false` |
| Property | `LidIsPresent` | `b` (`read`, `emits-change`) | `true` |
| Property | `OnBattery` | `b` (`read`, `emits-change`) | `true` |
| Signal | `DeviceAdded` | `(o device)` | Device added |
| Signal | `DeviceRemoved` | `(o device)` | Device removed |

**Device / DisplayDevice Objects (`/org/freedesktop/UPower/devices/DisplayDevice` & `/org/freedesktop/UPower/devices/*`, interface `org.freedesktop.UPower.Device`):**

- **Methods:** `EnableChargeThreshold(b)`, `GetHistory(s, u, u) -> a(udu)`, `GetStatistics(s) -> a(dd)`, `Refresh()`
- **Key Properties (`emits-change`, observed live on `DisplayDevice` and `battery_BAT0`):**
  - Core status: `Type` (`u`: `1`=Line Power, `2`=Battery, `3`=UPS, etc.), `State` (`u`: `0`=Unknown, `1`=Charging, `2`=Discharging, `3`=Empty, `4`=Fully charged, `5`=Pending charge, `6`=Pending discharge), `Percentage` (`d`), `TimeToEmpty` (`x`, seconds), `TimeToFull` (`x`, seconds), `WarningLevel` (`u`: `0`=Unknown, `1`=None, `2`=Discharging, `3`=Low, `4`=Critical, `5`=Action, `6`=Emergency), `BatteryLevel` (`u`), `IsPresent` (`b`), `IsRechargeable` (`b`), `Online` (`b`), `PowerSupply` (`b`), `IconName` (`s`).
  - Energy / hardware metrics: `Energy` (`d`), `EnergyEmpty` (`d`), `EnergyFull` (`d`), `EnergyFullDesign` (`d`), `EnergyRate` (`d`), `Capacity` (`d`), `ChargeCycles` (`i`), `Voltage` (`d`), `VoltageMaxDesign` (`d`), `VoltageMinDesign` (`d`), `Temperature` (`d`), `Technology` (`u`), `Model` (`s`), `Vendor` (`s`), `Serial` (`s`), `NativePath` (`s`), `UpdateTime` (`t`), `HasHistory` (`b`), `HasStatistics` (`b`).
  - Charge thresholds (observed on `1.91.5`): `ChargeStartThreshold` (`u`), `ChargeEndThreshold` (`u`), `ChargeThresholdEnabled` (`b`), `ChargeThresholdSupported` (`b`), `ChargeThresholdSettingsSupported` (`u`).
  - Deprecated properties still present: `CapacityLevel` (`s`), `Luminosity` (`d`).

---

## 2. `tuned-ppd` (`org.freedesktop.UPower.PowerProfiles` & `net.hadess.PowerProfiles`)

**Primary sources:** Local `tuned-ppd-2.29.0-1.fc45.noarch` source (`/usr/lib/python*/site-packages/tuned/consts.py`, `tuned/ppd/controller.py`), D-Bus activation files (`/usr/share/dbus-1/system-services/*.service`), live `busctl --system introspect` and `GetAll`.

`tuned-ppd` implements the `power-profiles-daemon` (`0.23` API) compatibility layer and registers **both** the modern UPower namespace and the legacy `net.hadess` namespace on the **system** bus:

| Role | Service Name | Object Path | Interface |
| :--- | :--- | :--- | :--- |
| **Primary (UPower)** | `org.freedesktop.UPower.PowerProfiles` | `/org/freedesktop/UPower/PowerProfiles` | `org.freedesktop.UPower.PowerProfiles` |
| **Legacy (`hadess`)** | `net.hadess.PowerProfiles` | `/net/hadess/PowerProfiles` | `net.hadess.PowerProfiles` |

**Interface Members (`org.freedesktop.UPower.PowerProfiles` / `net.hadess.PowerProfiles`):**

| Kind | Member | Signature / Type | Live Observed / Notes |
| :--- | :--- | :--- | :--- |
| Method | `HoldProfile` | `(s profile, s reason, s app_id) -> u cookie` | Polkit `hold-profile`; `tuned-ppd` only allows holding `"power-saver"` or `"performance"` |
| Method | `ReleaseProfile` | `(u cookie) -> ()` | Polkit `release-profile`; caller must match hold owner |
| Signal | `ProfileReleased` | `(u cookie)` | Emitted when hold is cancelled/released |
| Property | `ActiveProfile` | `s` (`readwrite`) | Polkit `switch-profile` on write; observed `"power-saver"`; setting clears active holds |
| Property | `Profiles` | `aa{sv}` (`read`) | Observed 3 dicts: `Profile` (`"power-saver"`, `"balanced"`, `"performance"`), `Driver` (`"tuned"`) |
| Property | `Actions` | `as` (`read`) | Observed `[]` (none in `tuned-ppd`) |
| Property | `PerformanceDegraded` | `s` (`read`) | Observed `""`; possible values in `controller.py`: `""`, `"high-operating-temperature"`, `"lap-detected"` |
| Property | `ActiveProfileHolds` | `aa{sv}` (`read`) | Observed `[]`; dicts contain `"ApplicationId"`, `"Profile"`, `"Reason"` |
| Property | `Version` | `s` (`read`) | Observed `"0.23"` (`PPD_API_COMPATIBILITY`) |
