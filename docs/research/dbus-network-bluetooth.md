# Network & Bluetooth D-Bus Interfaces (`NetworkManager` and `BlueZ`)

Research notes grounded in live `busctl --system introspect` / `get-property` / `call` outputs and installed package artifacts on Fedora 45 (`NetworkManager-1.58.1-3.fc45.x86_64`, `bluez-5.88-1.fc45.x86_64`).

---

## 1. NetworkManager (`org.freedesktop.NetworkManager`)

**Primary sources:** Live `busctl --system introspect` / `call` / `get-property` on `org.freedesktop.NetworkManager`, installed `libnm` GI typelib (`NM 1.0`, version `1.58.1`), `/usr/share/dbus-1/system.d/org.freedesktop.NetworkManager.conf`, `/usr/share/polkit-1/actions/org.freedesktop.NetworkManager.policy`, `/usr/share/man/man5/nm-settings-dbus.5.gz`, and official D-Bus API docs (`https://networkmanager.dev/docs/api/latest/`).

- **Bus:** System
- **Service name:** `org.freedesktop.NetworkManager` (owned by `root`, systemd unit `NetworkManager.service`)
- **D-Bus access policy (`/usr/share/dbus-1/system.d/org.freedesktop.NetworkManager.conf`):** Default users may access `org.freedesktop.DBus.Properties` / `ObjectManager`, read-only interfaces (`AccessPoint`, `Connection.Active`, `IP4Config`, etc.), and Polkit-gated interfaces (`NetworkManager`, `Device`, `Device.Wireless`, `Settings`, `Settings.Connection`). Root-only denials apply to `SetLogging`, `Sleep`, `Settings.LoadConnections`, and `Settings.ReloadConnections`.

### 1.1 Daemon Object (`/org/freedesktop/NetworkManager`, interface `org.freedesktop.NetworkManager`)

| Kind | Member | Signature / Type | Observed Live Value / Notes |
| :--- | :--- | :--- | :--- |
| Method | `ActivateConnection` | `(o connection, o device, o specific_object) -> o active_connection` | Pass `"/"` for `connection` to auto-select best profile for `device`, or `"/"` for `specific_object` (for Wi-Fi, pass AP object path or `"/"`). Polkit: `network-control` |
| Method | `AddAndActivateConnection` | `(a{sa{sv}} connection, o device, o specific_object) -> (o path, o active_connection)` | Creates profile (auto-completing missing settings from device/AP) and activates it. Variant `AddAndActivateConnection2` takes `(a{sa{sv}}, o, o, a{sv}) -> (o, o, a{sv})` (`NMSettingsAddConnection2Flags`: `1`=to-disk, `2`=in-memory, `32`=block-autoconnect) |
| Method | `DeactivateConnection` | `(o active_connection) -> ()` | Tears down an active connection object (e.g., `/org/freedesktop/NetworkManager/ActiveConnection/5`). Polkit: `network-control` |
| Method | `CheckConnectivity` | `() -> u` | Triggers connectivity probe and returns `NMConnectivityState` |
| Method | `GetPermissions` | `() -> a{ss}` | Returns caller's Polkit status (`"yes"`, `"no"`, `"auth"`) per action ID |
| Property | `WirelessEnabled` | `b` (`readwrite`, `emits-change`) | Observed `true`; Polkit `org.freedesktop.NetworkManager.enable-disable-wifi` |
| Property | `WirelessHardwareEnabled` | `b` (`read`, `emits-change`) | Observed `true`; `false` when hardware/rfkill switch blocks Wi-Fi |
| Property | `WwanEnabled` | `b` (`readwrite`, `emits-change`) | Observed `false`; Polkit `org.freedesktop.NetworkManager.enable-disable-wwan` |
| Property | `WwanHardwareEnabled` | `b` (`read`, `emits-change`) | Observed `true` |
| Property | `Connectivity` | `u` (`read`, `emits-change`) | Observed `4` (`NMConnectivityState`: `0`=Unknown, `1`=None, `2`=Portal, `3`=Limited, `4`=Full) |
| Property | `PrimaryConnection` | `o` (`read`, `emits-change`) | Observed `"/org/freedesktop/NetworkManager/ActiveConnection/5"` (or `"/"` when none; points to underlying connection if a default-route VPN is active) |
| Property | `ActiveConnections` | `ao` (`read`, `emits-change`) | Observed 6 active connection object paths |
| Property | `Devices` | `ao` (`read`, `emits-change`) | Observed 11 managed device paths (`AllDevices` also includes unrealized devices) |
| Property | `State` | `u` (`read`, `emits-change`) | Observed `70` (`NMState`: `0`=Unknown, `10`=Asleep, `20`=Disconnected, `30`=Disconnecting, `40`=Connecting, `50`=ConnectedLocal, `60`=ConnectedSite, `70`=ConnectedGlobal) |
| Signal | `DeviceAdded` / `DeviceRemoved` | `(o device)` | Emitted on device hotplug/removal |
| Signal | `StateChanged` | `(u state)` | Emitted on global `NMState` transitions |
| Signal | `CheckPermissions` | `()` | Emitted when Polkit permissions change |

---

### 1.2 Wi-Fi Device (`/org/freedesktop/NetworkManager/Devices/*`)

Interfaces on a Wi-Fi device (observed live on `/org/freedesktop/NetworkManager/Devices/3`, `Interface = "wlp1s0"`, `DeviceType = 2`):

**`org.freedesktop.NetworkManager.Device`:**

| Kind | Member | Signature / Type | Observed Live Value / Notes |
| :--- | :--- | :--- | :--- |
| Property | `DeviceType` | `u` (`read`, `emits-change`) | `2` (`NM_DEVICE_TYPE_WIFI`); `30` is `WIFI_P2P` (e.g., `p2p-dev-wlp1s0`) |
| Property | `Interface` | `s` (`read`, `emits-change`) | Observed `"wlp1s0"` |
| Property | `State` | `u` (`read`, `emits-change`) | Observed `100` (`NMDeviceState`: `0`=Unknown, `10`=Unmanaged, `20`=Unavailable, `30`=Disconnected, `40`=Prepare, `50`=Config, `60`=NeedAuth, `70`=IpConfig, `80`=IpCheck, `90`=Secondaries, `100`=Activated, `110`=Deactivating, `120`=Failed) |
| Property | `StateReason` | `(uu)` (`read`, `emits-change`) | Observed `(100, 0)` — `(NMDeviceState, NMDeviceStateReason)` (key reasons: `0`=None, `7`=NoSecrets, `8`=SupplicantDisconnect, `9`=SupplicantConfigFailed, `18`/`19`=SharedStartFailed/SharedFailed, `39`=UserRequested, `53`=SsidNotFound, `78`=NetworkingOff) |
| Property | `ActiveConnection` | `o` (`read`, `emits-change`) | Observed `"/org/freedesktop/NetworkManager/ActiveConnection/5"` (or `"/"`) |
| Property | `AvailableConnections` | `ao` (`read`, `emits-change`) | Observed `["/org/freedesktop/NetworkManager/Settings/21"]`; profiles compatible with current device state/scan |
| Signal | `StateChanged` | `(u new_state, u old_state, u reason)` | Device state transition |

**`org.freedesktop.NetworkManager.Device.Wireless`:**

| Kind | Member | Signature / Type | Observed Live Value / Notes |
| :--- | :--- | :--- | :--- |
| Method | `GetAllAccessPoints` | `() -> ao` | Returns all visible APs, including hidden SSIDs (prefer over deprecated `GetAccessPoints`) |
| Method | `RequestScan` | `(a{sv} options) -> ()` | Triggers scan; optional `"ssids": aay` probes hidden SSIDs. Polkit: `org.freedesktop.NetworkManager.wifi.scan` |
| Property | `AccessPoints` | `ao` (`read`, `emits-change`) | Observed 15 AP object paths |
| Property | `ActiveAccessPoint` | `o` (`read`, `emits-change`) | Observed `"/org/freedesktop/NetworkManager/AccessPoint/109"` (or `"/"`) |
| Property | `LastScan` | `x` (`read`, `emits-change`) | `CLOCK_BOOTTIME` milliseconds (`13414815` observed) |
| Property | `Mode` | `u` (`read`, `emits-change`) | Observed `2` (`NM80211Mode`: `0`=Unknown, `1`=Adhoc, `2`=Infra, `3`=AP, `4`=Mesh) |
| Property | `WirelessCapabilities` | `u` (`read`, `emits-change`) | Observed `3967` (`NMDeviceWifiCapabilities`: `64`=AP, `512`=2GHz, `1024`=5GHz, `2048`=6GHz, etc.) |
| Signal | `AccessPointAdded` | `(o access_point)` | Emitted when a BSSID enters scan cache |
| Signal | `AccessPointRemoved` | `(o access_point)` | Emitted when a BSSID ages out or disappears |

---

### 1.3 Access Points, SSID Grouping & Saved-Network Detection

**Access Point (`org.freedesktop.NetworkManager.AccessPoint`, e.g. `/org/freedesktop/NetworkManager/AccessPoint/109`):**

| Property | Wire Type | Flags | Observed Live Value / Semantics (`libnm 1.58.1`) |
| :--- | :--- | :--- | :--- |
| `Ssid` | `ay` | `read`, `emits-change` | Raw 802.11 SSID bytes (0–32 bytes; not guaranteed UTF-8; empty `ay []` = hidden SSID). Observed `9 73 112 104 111 110 101 32 49 50` (`"Iphone 12"`) |
| `Strength` | `y` | `read`, `emits-change` | Signal quality `0`–`100` (`u8`). Observed `83` / `75` |
| `Flags` | `u` | `read`, `emits-change` | `NM80211ApFlags` bitmask (`0`=None, `1`=Privacy/WEP-capable, `2`=WPS, `4`=WPS_PBC, `8`=WPS_PIN). Observed `1` |
| `WpaFlags` | `u` | `read`, `emits-change` | `NM80211ApSecurityFlags` for WPA1. Observed `0` |
| `RsnFlags` | `u` | `read`, `emits-change` | `NM80211ApSecurityFlags` for RSN/WPA2/WPA3 (`0`=None, `1`=PairWep40, `2`=PairWep104, `4`=PairTkip, `8`=PairCcmp, `16`=GroupWep40, `32`=GroupWep104, `64`=GroupTkip, `128`=GroupCcmp, `256`=KeyMgmtPsk, `512`=KeyMgmt8021X, `1024`=KeyMgmtSae, `2048`=KeyMgmtOwe, `4096`=KeyMgmtOweTm, `8192`=KeyMgmtEapSuiteB192). Observed `1416` (`8 \| 128 \| 256 \| 1024` = CCMP + PSK + SAE WPA2/WPA3 transition) |
| `Frequency` | `u` | `read`, `emits-change` | Channel frequency in MHz (e.g., `2412`, `5745`) |
| `HwAddress` | `s` | `read`, `emits-change` | AP BSSID MAC (e.g., `"92:A1:02:D0:F8:B6"`) |
| `Mode` | `u` | `read`, `emits-change` | `NM80211Mode` (`2`=Infra) |

**Grouping SSIDs & Detecting Saved vs. New Connections:**
1. **Group scan results by raw `Ssid` (`Vec<u8>`) + security class** (and ignore or separate empty `Ssid` `[]` hidden APs): a single ESSID frequently appears as multiple `AccessPoint` objects across BSSIDs and 2.4/5/6 GHz bands. Within each group, display the highest `Strength` (or `ActiveAccessPoint` if present in the group) and mark the group active if `ActiveAccessPoint` belongs to it. Decode `Ssid` lossily (`String::from_utf8_lossy`) only for UI display, keeping raw `ay` bytes as the key.
2. **Saved-profile matching (`org.freedesktop.NetworkManager.Settings` at `/org/freedesktop/NetworkManager/Settings`):**
   - Call `ListConnections() -> ao` (or read `Settings.Connections` `ao` + watch `NewConnection(o)` / `ConnectionRemoved(o)`), then call `GetSettings() -> a{sa{sv}}` on each `org.freedesktop.NetworkManager.Settings.Connection` object (watch `Updated` / `Removed`).
   - Observed live on `/org/freedesktop/NetworkManager/Settings/21`: `"connection"` has `"type" = s "802-11-wireless"`, `"id" = s "Iphone 12"`, `"uuid" = s "..."`; `"802-11-wireless"` has `"ssid" = ay 9 ...`, `"mode" = s "infrastructure"`.
   - Match a saved profile to an AP group when `connection.type == "802-11-wireless"`, `802-11-wireless.mode` is `"infrastructure"` or absent (not `"ap"`/`"adhoc"`), and `802-11-wireless.ssid` (`ay`) equals the AP `Ssid` (`ay`). Note: `Device.AvailableConnections` (`ao`) already provides NM's pre-filtered list of saved profiles matching currently visible APs, while `ListConnections` covers all saved profiles even out-of-range.
   - **Connect action:** If a saved profile exists, call `ActivateConnection(profile_path, wifi_device_path, best_ap_path_or_slash)`. If new, build a minimal `a{sa{sv}}` dict (`connection`, `802-11-wireless` with `ssid: ay`, and `802-11-wireless-security` with `key-mgmt` + `psk` when secured) and call `AddAndActivateConnection(settings, wifi_device_path, ap_path)`.

---

### 1.4 Hotspot Creation/Toggle & Airplane Mode Semantics

**Wi-Fi Hotspot (`mode = "ap"` + `ipv4.method = "shared"`):**
- **Sources:** `nm-settings-dbus(5)` (`"ap"` in `802-11-wireless.mode`; `"shared"` in `ipv4.method`, which enables forwarding and allocates `10.42.x.0/24` + `dnsmasq` DHCP/NAT), `Device.Wireless.WirelessCapabilities` bit `64` (`AP`), and `org.freedesktop.NetworkManager.policy`.
- **Start / Create:** Call `AddAndActivateConnection(settings, wifi_device_path, "/")` (or `ActivateConnection(existing_ap_profile, wifi_device_path, "/")` if an AP profile is already saved) with:
  - `"connection"`: `{"type": "802-11-wireless", "id": "Hotspot", "autoconnect": false}`
  - `"802-11-wireless"`: `{"ssid": <ay>, "mode": "ap"}` (optional `"band": "bg" | "a"`)
  - `"802-11-wireless-security"`: `{"key-mgmt": "wpa-psk", "psk": <password>}` (or omit for open AP)
  - `"ipv4"`: `{"method": "shared"}`, `"ipv6"`: `{"method": "ignore"}` (or `"shared"`)
- **Stop / Toggle:** Inspect `ActiveConnections` (`org.freedesktop.NetworkManager.Connection.Active`) or the profile's `802-11-wireless.mode == "ap"`; deactivate via `DeactivateConnection(active_connection_path)` (or `Device.Disconnect()`). Note that on single-radio adapters, starting AP mode disconnects an active STA Wi-Fi connection on the same device.

**Airplane Mode & Polkit Permissions:**
- Linux has no single standard "Airplane Mode" D-Bus daemon; desktop trays implement Airplane Mode by toggling all wireless radios together:
  1. NetworkManager `org.freedesktop.NetworkManager.WirelessEnabled = false` (`b`)
  2. NetworkManager `org.freedesktop.NetworkManager.WwanEnabled = false` (`b`)
  3. BlueZ `org.bluez.Adapter1.Powered = false` (`b`) for each adapter (`/org/bluez/hci*`).
- **Interaction with `rfkill` (`/dev/rfkill`):** Writing `WirelessEnabled = false` in NetworkManager soft-blocks Wi-Fi via kernel `rfkill`; BlueZ (`bluetoothd`) monitors `rfkill` events and reflects kernel blocks via `Adapter1.Powered = false` and `Adapter1.PowerState = "off-blocked"` (if an adapter is `rfkill`-blocked, setting `Adapter1.Powered = true` fails until `rfkill` unblocks it). Conversely, `WirelessHardwareEnabled == false` indicates an un-overridable hardware kill switch (or kernel rfkill block). On this host, `/dev/rfkill` carries a `systemd-logind` `uaccess` ACL (`crw-rw-r--+ ... user:hrmr:rw-`), though using NM + BlueZ D-Bus APIs avoids direct `/dev/rfkill` ioctls for normal per-radio toggles.
- **Polkit Actions (`/usr/share/polkit-1/actions/org.freedesktop.NetworkManager.policy`, confirmed live via `GetPermissions()`):**
  - `org.freedesktop.NetworkManager.enable-disable-wifi`: `allow_active = yes`, `allow_inactive = no`
  - `org.freedesktop.NetworkManager.enable-disable-wwan`: `allow_active = yes`, `allow_inactive = no`
  - `org.freedesktop.NetworkManager.network-control`: `allow_active = yes`, `allow_inactive = yes`, `allow_any = auth_admin`
  - `org.freedesktop.NetworkManager.wifi.scan`: `allow_active = yes`, `allow_inactive = yes`, `allow_any = auth_admin`
  - `org.freedesktop.NetworkManager.wifi.share.protected` / `.open`: `allow_active = yes`, `allow_inactive = no`
  - `org.freedesktop.NetworkManager.settings.modify.own`: `allow_active = yes`, `allow_inactive = yes`, `allow_any = auth_self_keep`
  - `org.freedesktop.NetworkManager.settings.modify.system`: `allow_active = auth_admin_keep` (`GetPermissions()` returned `"yes"` for active local session user here due to Fedora wheel/desktop policy, or `"auth"` when admin auth is required)
  - BlueZ (`/usr/share/dbus-1/system.d/bluetooth.conf`) uses D-Bus policy (`<allow send_destination="org.bluez"/>` for `context="default"`) rather than Polkit for `Adapter1` / `Device1` control.

---

## 2. BlueZ (`org.bluez`)

**Primary sources:** Live `busctl --system introspect` and `GetManagedObjects` on `org.bluez` (`/`, `/org/bluez/hci0`, `/org/bluez/hci0/dev_13_08_AC_00_0B_92`), `/usr/share/dbus-1/system.d/bluetooth.conf`, and official BlueZ D-Bus specs (`https://git.kernel.org/pub/scm/bluetooth/bluez.git/tree/doc/org.bluez.Adapter.rst`, `org.bluez.Device.rst`, `org.bluez.Battery.rst`).

- **Bus:** System
- **Service name:** `org.bluez` (owned by `root`, systemd unit `bluetooth.service`)

### 2.1 ObjectManager (`/`, interface `org.freedesktop.DBus.ObjectManager`)

| Kind | Member | Signature | Notes |
| :--- | :--- | :--- | :--- |
| Method | `GetManagedObjects` | `() -> a{oa{sa{sv}}}` | Returns full snapshot of adapters (`/org/bluez/hci*`) and devices (`/org/bluez/hci*/dev_XX_XX_XX_XX_XX_XX`) with all interfaces and properties |
| Signal | `InterfacesAdded` | `(o object_path, a{sa{sv}} interfaces_and_properties)` | Emitted when an adapter, discovered/paired device, or `org.bluez.Battery1` interface appears |
| Signal | `InterfacesRemoved` | `(o object_path, as interfaces)` | Emitted when an adapter, temporary discovered device, or `org.bluez.Battery1` interface is removed |

### 2.2 Adapter (`/org/bluez/hci*`, interface `org.bluez.Adapter1`)

Observed live on `/org/bluez/hci0`:

| Kind | Member | Signature / Type | Observed Live Value / Notes |
| :--- | :--- | :--- | :--- |
| Method | `StartDiscovery` | `() -> ()` | Starts device discovery; BlueZ ref-counts discovery sessions per D-Bus client (auto-stops if client disconnects) |
| Method | `StopDiscovery` | `() -> ()` | Stops this client's discovery session |
| Method | `RemoveDevice` | `(o device) -> ()` | Unpairs/forgets a device object |
| Property | `Powered` | `b` (`readwrite`, `emits-change`) | Observed `true`; switches controller radio on/off |
| Property | `PowerState` | `s` (`read`, `emits-change`) | Observed `"on"`; values: `"on"`, `"off"`, `"off-enabling"`, `"on-disabling"`, `"off-blocked"` (when rfkill-blocked) |
| Property | `Discovering` | `b` (`read`, `emits-change`) | Observed `false`; `true` while any client is discovering |
| Property | `Alias` | `s` (`readwrite`, `emits-change`) | Observed `"Fedora"`; falls back to `Name` when unset |
| Property | `Address` | `s` (`read`, `emits-change`) | Observed `"94:BB:43:51:93:E1"` |

### 2.3 Device (`/org/bluez/hci*/dev_*`, `org.bluez.Device1` & `org.bluez.Battery1`)

Observed live on `/org/bluez/hci0/dev_13_08_AC_00_0B_92` (`SM66 BT5.0`), `dev_95_DB_27_B8_19_97`, `dev_A0_5A_5E_B5_6C_3C`:

| Interface | Kind | Member | Signature / Type | Observed Live Value / Notes |
| :--- | :--- | :--- | :--- | :--- |
| `org.bluez.Device1` | Method | `Connect` | `() -> ()` | Connects all auto-connectable profiles |
| `org.bluez.Device1` | Method | `Disconnect` | `() -> ()` | Disconnects active profiles and link |
| `org.bluez.Device1` | Method | `Pair` | `() -> ()` | Initiates pairing (requires a registered `org.bluez.Agent1` for PIN/passkey confirmation) |
| `org.bluez.Device1` | Property | `Name` | `s` (`read`, `emits-change`) | Observed `"SM66 BT5.0"`; optional remote name (may be absent on unnamed BLE devices) |
| `org.bluez.Device1` | Property | `Alias` | `s` (`readwrite`, `emits-change`) | Observed `"SM66 BT5.0"`; always present (custom alias -> `Name` -> `Address`; writing `""` resets) |
| `org.bluez.Device1` | Property | `Address` | `s` (`read`, `emits-change`) | Observed `"13:08:AC:00:0B:92"` |
| `org.bluez.Device1` | Property | `Icon` | `s` (`read`, `emits-change`) | Observed `"input-mouse"`, `"audio-headset"`, `"input-gaming"` (XDG icon naming) |
| `org.bluez.Device1` | Property | `Paired` | `b` (`read`, `emits-change`) | Observed `true` (`Bonded` also `true`) |
| `org.bluez.Device1` | Property | `Trusted` | `b` (`readwrite`, `emits-change`) | Observed `true` |
| `org.bluez.Device1` | Property | `Connected` | `b` (`read`, `emits-change`) | Observed `false` |
| `org.bluez.Device1` | Property | `Adapter` | `o` (`read`, `emits-change`) | Observed `"/org/bluez/hci0"` |
| `org.bluez.Battery1` | Property | `Percentage` | `y` (`read`, `emits-change`) | `0`–`100` (`u8`). Interface appears dynamically on the device path (`InterfacesAdded` / `InterfacesRemoved`) only while connected and battery reporting is available (absent on disconnected devices here) |
| `org.bluez.Battery1` | Property | `Source` | `s` (`read`, optional) | Informational source string (e.g., `"HFP 1.7"`, `"HID"`, `"GATT Battery Service"`) |

### 2.4 Service Lifecycle (`NameOwnerChanged`) & Multi-Adapter Handling

- **Daemon lifecycle (`org.freedesktop.DBus.NameOwnerChanged`):** Subscribe to `NameOwnerChanged(s name, s old_owner, s new_owner)` on `/org/freedesktop/DBus` (interface `org.freedesktop.DBus`, verified live) filtered to `name == "org.bluez"` (and similarly `"org.freedesktop.NetworkManager"`).
  - When `new_owner == ""`: `bluetoothd` stopped/crashed — clear cached adapters/devices and mark Bluetooth unavailable without assuming `Powered=false`.
  - When `new_owner != ""` (and on initial startup if `NameHasOwner("org.bluez")` is true): call `GetManagedObjects()` after subscribing to `InterfacesAdded`, `InterfacesRemoved`, and `PropertiesChanged` so no updates are missed across the snapshot boundary.
- **Multi-adapter handling:** Never hardcode `/org/bluez/hci0`. Track all objects implementing `org.bluez.Adapter1` from `GetManagedObjects()` + `InterfacesAdded`/`InterfacesRemoved`, and associate devices via `Device1.Adapter` (`o`) rather than path-prefix parsing. Aggregate tray state across adapters (e.g., Bluetooth enabled if any adapter has `Powered == true`; Airplane Mode / global toggle writes `Adapter1.Powered` on **all** present adapters; discovery/pairing targets a selected adapter or all powered adapters).
