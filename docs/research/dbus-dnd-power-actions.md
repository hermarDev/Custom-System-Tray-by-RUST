# KDE Plasma 6.8 Do Not Disturb & Power Action D-Bus Interfaces

Research notes grounded in primary sources: local Fedora 45 / KDE Plasma `6.8.4` (`plasma-workspace-6.8.4-1.fc45`, `kscreenlocker-6.8.4-1.fc45`, `powerdevil-6.8.4-1.fc45`) and `systemd-262.2-1.fc45` binaries, KConfig schemas, `.qmltypes`, D-Bus service/XML files, Polkit policies, live `busctl --system` calls, and upstream KDE / freedesktop specifications.

> **Verification boundary:** Live user session D-Bus introspection (`busctl --user`) was unavailable in the sandbox (`Connection refused` on the user scope bus). Session-bus interface XMLs, object paths, and behavior below were extracted directly from installed Plasma `6.8.4` compiled shared libraries/executables (`Q_CLASSINFO("D-Bus Introspection", ...)`, `nm -DC`, UTF-16LE literals), `.kcfg` / `.qmltypes` / `.service` files, and upstream repositories. System-bus `org.freedesktop.login1` signatures and `Can*` return values were verified live via `busctl --system`.

---

## 1. Plasma 6 Do Not Disturb (`org.freedesktop.Notifications` & `plasmanotifyrc`)

**Primary sources:** `/usr/lib64/libnotificationmanager.so.6.8.4`, `/usr/lib64/qt6/plugins/plasma/applets/org.kde.plasma.notifications.so`, `/usr/lib64/qt6/qml/org/kde/notificationmanager/notificationmanager.qmltypes`, `/usr/share/config.kcfg/notifications_donotdisturbsettings.kcfg`, `/usr/share/config.kcfg/notificationsettings.kcfg`, `/usr/share/dbus-1/services/org.kde.plasma.Notifications.service`, [Desktop Notifications Specification](https://specifications.freedesktop.org/notification-spec/latest/), [`invent.kde.org/plasma/plasma-workspace`](https://invent.kde.org/plasma/plasma-workspace/-/tree/v6.8.4/libnotificationmanager).

### 1.1 Session D-Bus Interface (`org.freedesktop.Notifications`)

- **Bus:** Session (`plasmashell` via `libnotificationmanager.so.6.8.4`; D-Bus activation file executes `/usr/bin/plasma_waitforname org.freedesktop.Notifications`)
- **Service name:** `org.freedesktop.Notifications`
- **Object path:** `/org/freedesktop/Notifications`
- **Interfaces:** `org.freedesktop.Notifications` and KDE-internal `org.kde.NotificationManager`

Standard freedesktop methods/signals (`Notify`, `CloseNotification`, `GetCapabilities`, `GetServerInformation`, `NotificationClosed`, `ActionInvoked`) are extended in `libnotificationmanager` with KDE inhibition and reply members (extracted from `libnotificationmanager.so.6.8.4`):

| Kind | Member | Signature / Type | Access / Notes |
| :--- | :--- | :--- | :--- |
| Method | `Inhibit` | `(s desktop_entry, s reason, a{sv} hints) -> (u cookie)` | KDE extension; adds app-scoped inhibition for caller's bus name |
| Method | `UnInhibit` | `(u cookie) -> ()` | Releases inhibition created by `Inhibit` |
| Property | `Inhibited` | `b` | `read` (`EmitsChangedSignal = true`); effective DND state |
| Signal | `NotificationReplied` | `(u id, s text)` | KDE extension; inline reply submitted |
| Signal | `ActivationToken` | `(u id, s activation_token)` | XDG activation token before action invocation |

Companion `org.kde.NotificationManager` interface (extracted from `libnotificationmanager.so.6.8.4`): `RegisterWatcher()`, `UnRegisterWatcher()`, `InvokeAction(u id, s action_key)`.

### 1.2 How Plasma 6 Toggles DND Without Clobbering App Inhibitions

`org.freedesktop.Notifications.Inhibited` is **read-only** over D-Bus. Plasma 6 keeps **manual/policy Do Not Disturb** and **external application `Inhibit()` cookies** in separate state layers:

1. **Application inhibitions (`NotificationManager::Server`):**
   - External apps call `org.freedesktop.Notifications.Inhibit(desktop_entry, reason, hints) -> u cookie` and `UnInhibit(u cookie)`.
   - `NotificationManager::Server` tracks active app cookies per D-Bus sender (cleaning up automatically if the sender unregisters) and exposes read-only `inhibitedByApplication` (`bool`), `inhibitionApplications` (`QStringList`), and `inhibitionReasons` (`QStringList`), mirrored on `NotificationManager::Settings` (`notificationsInhibitedByApplication`, `notificationInhibitionApplications`, `notificationInhibitionReasons`).
2. **User DND & automatic triggers (`NotificationManager::Settings` + `plasmanotifyrc`):**
   - Defined in `/usr/share/config.kcfg/notifications_donotdisturbsettings.kcfg` (file `plasmanotifyrc`, group `[DoNotDisturb]`):
     - `Until` (`DateTime`, exposed as `Settings.notificationsInhibitedUntil`) — expiration timestamp for manual DND; empty/invalid or in the past means manual DND is off.
     - `WhenScreensMirrored` (`Bool`, default `true`), `WhenScreenSharing` (`Bool`, default `true`), `WhenFullscreen` (`Bool`, default `true`), `NotificationSoundsMuted` (`Bool`, default `false`).
   - `libnotificationmanager` watches `plasmanotifyrc` via `KConfigWatcher::create(...)` (`configChanged` signal).
3. **Combination in the Notifications applet (`org.kde.plasma.notifications`):**
   - In `Globals.qml` (`checkInhibition()` / `toggleDoNotDisturbMode()`), Plasma evaluates effective DND as active when **any** of the following holds: `notificationsInhibitedUntil` is in the future, `notificationsInhibitedByApplication` is `true`, or enabled automatic triggers (`screensMirrored`, `fullscreenFocused`, screen sharing) are active.
   - It writes that combined boolean to `Server.inhibited` (`NotificationManager::Server::setInhibited(bool)`), which emits `Inhibited` `PropertiesChanged` on `org.freedesktop.Notifications`.
   - Toggling manual DND only writes or clears `[DoNotDisturb] Until` in `plasmanotifyrc`; it does **not** touch `Server`'s app-inhibition cookie table. Explicit dismissal of app blocks requires `Settings.revokeApplicationInhibitions()` (which in `libnotificationmanager.so.6.8.4` tail-calls `NotificationManager::Server::clearInhibitions()`).

> **Implication for external tray apps:** Do **not** call `org.freedesktop.Notifications.Inhibit(...)` to toggle user DND — Plasma treats that as an application suppression (`notificationsInhibitedByApplication = true`), displays the tray app as blocking notifications, and drops the state if the tray restarts. Instead, read effective state from `org.freedesktop.Notifications.Inhibited` (or `[DoNotDisturb] Until` for manual state) and toggle manual DND via `plasmanotifyrc` (`[DoNotDisturb] Until`), notifying KConfig watchers (e.g., `kwriteconfig6 --file plasmanotifyrc --group DoNotDisturb --key Until <ISO-8601> --notify` or `--delete --notify`).

---

## 2. Screen Lock (`org.freedesktop.ScreenSaver`, `org.kde.screensaver`, `login1`)

**Primary sources:** `/usr/lib64/libKScreenLocker.so.6.8.4`, `/usr/lib64/libkworkspace6.so.6.8.4`, `/usr/share/dbus-1/interfaces/org.freedesktop.login1.Manager.xml`, `/usr/share/dbus-1/interfaces/org.freedesktop.login1.Session.xml`, [`invent.kde.org/plasma/kscreenlocker`](https://invent.kde.org/plasma/kscreenlocker/-/tree/v6.8.4).

### 2.1 Session D-Bus (`kscreenlocker` via `kwin_wayland`)

On Plasma Wayland, `kwin_wayland` links `libKScreenLocker.so.6.8.4` (`ScreenLocker::KSldApp`) and registers both interfaces at `/ScreenSaver` on the **session** bus:

- **Bus:** Session
- **Service name:** `org.freedesktop.ScreenSaver` (also `org.kde.screensaver`)
- **Object path:** `/ScreenSaver`

| Interface | Kind | Member | Signature / Type | Notes |
| :--- | :--- | :--- | :--- | :--- |
| `org.freedesktop.ScreenSaver` | Method | `Lock` | `() -> ()` | Immediately locks the session via `kscreenlocker_greet` |
| `org.freedesktop.ScreenSaver` | Method | `GetActive` | `() -> (b)` | Returns `true` while locked |
| `org.freedesktop.ScreenSaver` | Method | `SetActive` | `(b e) -> (b)` | Activates/requests lock |
| `org.freedesktop.ScreenSaver` | Method | `GetActiveTime` | `() -> (u seconds)` | Seconds since lock activated |
| `org.freedesktop.ScreenSaver` | Method | `GetSessionIdleTime` | `() -> (u seconds)` | Idle time in seconds |
| `org.freedesktop.ScreenSaver` | Method | `SimulateUserActivity` | `() -> ()` | Resets idle timer |
| `org.freedesktop.ScreenSaver` | Method | `Inhibit` / `UnInhibit` | `(s app, s reason) -> (u cookie)` / `(u cookie) -> ()` | Inhibits idle locking |
| `org.freedesktop.ScreenSaver` | Method | `Throttle` / `UnThrottle` | `(s app, s reason) -> (u cookie)` / `(u cookie) -> ()` | Throttles screensaver |
| `org.freedesktop.ScreenSaver` | Signal | `ActiveChanged` | `(b)` | Emitted on lock/unlock |
| `org.kde.screensaver` | Method | `configure` | `() -> ()` | Reloads locker configuration |
| `org.kde.screensaver` | Signal | `AboutToLock` | `()` | Emitted immediately before locking |

Disassembly of `SessionManagement::lock()` in `/usr/lib64/libkworkspace6.so.6.8.4` confirms Plasma itself locks the screen by calling `org.freedesktop.ScreenSaver` at `/ScreenSaver` `.Lock()` on the session bus (after checking `KAuthorized::authorizeAction`).

### 2.2 System D-Bus (`org.freedesktop.login1`)

- `org.freedesktop.login1.Manager` (`/org/freedesktop/login1`): `LockSession(s session_id)` sends the `Lock` signal to that session object; `LockSessions()` locks all active sessions and is gated by Polkit action `org.freedesktop.login1.lock-sessions` (`allow_active = auth_admin_keep` by default).
- `org.freedesktop.login1.Session` (`/org/freedesktop/login1/session/<id>`): exposes `CanLock` (`b`), `LockedHint` (`b`), `Lock()`, `Unlock()`, and signals `Lock()` / `Unlock()`, which `KSldApp` listens to.

---

## 3. Sleep & Hibernate (`org.freedesktop.login1` & PowerDevil)

**Primary sources:** `/usr/share/dbus-1/interfaces/org.freedesktop.login1.Manager.xml`, `/usr/libexec/org_kde_powerdevil`, `/usr/lib64/libpowerdevilcore.so.6.8.4`, `/usr/lib64/qt6/plugins/powerdevil/action/powerdevil_suspendsessionaction.so`, `/usr/lib64/libkworkspace6.so.6.8.4`, [`www.freedesktop.org/software/systemd/man/latest/org.freedesktop.login1.html`](https://www.freedesktop.org/software/systemd/man/latest/org.freedesktop.login1.html).

### 3.1 System D-Bus (`org.freedesktop.login1.Manager`)

- **Bus:** System · **Service:** `org.freedesktop.login1` · **Path:** `/org/freedesktop/login1` · **Interface:** `org.freedesktop.login1.Manager`

| Kind | Member | Signature | Notes |
| :--- | :--- | :--- | :--- |
| Method | `CanSuspend` | `() -> (s result)` | `"yes"`, `"no"`, `"challenge"`, or `"na"` |
| Method | `CanHibernate` | `() -> (s result)` | Same 4-state availability/Polkit string |
| Method | `CanHybridSleep` | `() -> (s result)` | Same |
| Method | `CanSuspendThenHibernate` | `() -> (s result)` | Same |
| Method | `Suspend` | `(b interactive) -> ()` | `interactive=true` allows Polkit auth prompt |
| Method | `Hibernate` | `(b interactive) -> ()` | Same |
| Method | `HybridSleep` | `(b interactive) -> ()` | Same |
| Method | `SuspendThenHibernate` | `(b interactive) -> ()` | Same |

(`systemd-262.2` also exposes `*WithFlags(t flags)` and `Sleep(t flags)` / `CanSleep() -> s`.)

### 3.2 Session D-Bus (`org_kde_powerdevil` / `SuspendSession`)

- **Bus:** Session · **Service:** `org.kde.Solid.PowerManagement` (also `org.freedesktop.PowerManagement` in `org_kde_powerdevil`)
- **Suspend action path:** `/org/kde/Solid/PowerManagement/Actions/SuspendSession` · **Interface:** `org.kde.Solid.PowerManagement.Actions.SuspendSession`:
  - **Methods:** `suspendToRam()`, `suspendToDisk()`, `suspendHybrid()`
  - **Signals:** `aboutToSuspend()`, `resumingFromSuspend()`
- **Standard PM interface (`org.freedesktop.PowerManagement`):**
  - **Methods:** `Suspend()`, `Hibernate()`, `CanSuspend() -> (b)`, `CanHibernate() -> (b)`, `CanHybridSuspend() -> (b)`, `CanSuspendThenHibernate() -> (b)`
  - **Signals:** `CanSuspendChanged(b)`, `CanHibernateChanged(b)`, `CanHybridSuspendChanged(b)`, `CanSuspendThenHibernateChanged(b)`

Disassembly of `SuspendController` in `libpowerdevilcore.so.6.8.4` shows `SuspendController::suspend()`, `hibernate()`, `hybridSuspend()`, `canSuspend()`, `canHibernate()`, and `canHybridSuspend()` delegate directly to `SessionManagement` (`libkworkspace6.so.6.8.4`, which calls `org.freedesktop.login1.Manager`). Routing sleep through PowerDevil / `SessionManagement` additionally coordinates PowerDevil `PolicyAgent` inhibitions, MPRIS playback pausing (`pausePlayersOnSuspend`), and `PrepareForSleep` / screen-locking hooks.

---

## 4. Power Off, Reboot & Logout (`org.kde.Shutdown` vs `login1`)

**Primary sources:** `/usr/bin/plasma-shutdown`, `/usr/libexec/ksmserver-logout-greeter`, `/usr/lib64/libkworkspace6.so.6.8.4`, `/usr/share/dbus-1/services/org.kde.Shutdown.service`, `/usr/share/dbus-1/services/org.kde.LogoutPrompt.service`, `/usr/share/dbus-1/interfaces/org.freedesktop.login1.Manager.xml`.

### 4.1 Session D-Bus (`org.kde.Shutdown` & `org.kde.LogoutPrompt`)

- **Bus:** Session
- **Immediate action service:** `org.kde.Shutdown` · **Path:** `/Shutdown` · **Interface:** `org.kde.Shutdown` (D-Bus activated via `/usr/bin/plasma-shutdown`)
- **Interactive prompt service:** `org.kde.LogoutPrompt` · **Path:** `/LogoutPrompt` · **Interface:** `org.kde.LogoutPrompt` (D-Bus activated via `/usr/libexec/ksmserver-logout-greeter`)

| Service & Interface | Path | Methods | Behavior |
| :--- | :--- | :--- | :--- |
| `org.kde.Shutdown` | `/Shutdown` | `logout()`, `logoutAndShutdown()`, `logoutAndReboot()`, `saveSession()` | Immediate; no confirmation dialog |
| `org.kde.LogoutPrompt` | `/LogoutPrompt` | `promptLogout()`, `promptShutDown()`, `promptReboot()`, `promptAll()` | Opens Plasma confirmation/countdown greeter |

### 4.2 Why KDE Uses `org.kde.Shutdown` Over `login1.Manager.PowerOff(b)`

Calling `org.freedesktop.login1.Manager.PowerOff(b interactive)` or `Reboot(b interactive)` directly powers down the host without letting Plasma exit the graphical session cleanly. `plasma-shutdown` (`org.kde.Shutdown`) coordinates `org.kde.ksmserver` (`/KSMServer`) / `plasma-fallback-session-save`, `org.kde.KWin` (`/Session`, `org.kde.KWin.Session`), and `plasma-workspace/shutdown` teardown before invoking `org.freedesktop.login1.Manager` `PowerOff` / `Reboot` (`SessionManagement::requestShutdown` / `requestReboot` in `libkworkspace6.so.6.8.4` target `/Shutdown` for `Skip` confirmation or `/LogoutPrompt` for `ForcePrompt`).

---

## 5. Polkit & Availability Checks (`Can*` Return Values)

**Primary sources:** Live `busctl --system call` on `org.freedesktop.login1`, `/usr/share/polkit-1/actions/org.freedesktop.login1.policy`, [`org.freedesktop.login1(5)`](https://www.freedesktop.org/software/systemd/man/latest/org.freedesktop.login1.html).

All `Can*()` methods on `org.freedesktop.login1.Manager` (`CanSuspend`, `CanHibernate`, `CanHybridSleep`, `CanSuspendThenHibernate`, `CanPowerOff`, `CanReboot`) return one of four strings:

| Return Value | Meaning |
| :--- | :--- |
| `"yes"` | Supported by kernel/hardware and allowed for the caller without extra auth |
| `"challenge"` | Supported, but Polkit requires interactive authentication (only succeeds with `interactive=true`) |
| `"no"` | Forbidden by policy / disabled |
| `"na"` | Unavailable on this hardware, kernel, or swap/firmware configuration |

**Live observed values on this Fedora 45 host (`busctl --system call org.freedesktop.login1 /org/freedesktop/login1 org.freedesktop.login1.Manager <Method>`):**
- `CanSuspend` -> `"yes"`
- `CanHibernate` -> `"na"`
- `CanHybridSleep` -> `"na"`
- `CanSuspendThenHibernate` -> `"na"`
- `CanPowerOff` -> `"yes"`
- `CanReboot` -> `"yes"`

**Polkit defaults in `/usr/share/polkit-1/actions/org.freedesktop.login1.policy`:**
- `org.freedesktop.login1.power-off`, `power-off-multiple-sessions`, `reboot`, `reboot-multiple-sessions`, `suspend`, `suspend-multiple-sessions`, `hibernate`, `hibernate-multiple-sessions`: `allow_active = yes`, `allow_inactive = auth_admin_keep`, `allow_any = auth_admin_keep`.
- `org.freedesktop.login1.power-off-ignore-inhibit`, `reboot-ignore-inhibit`, `suspend-ignore-inhibit`, `hibernate-ignore-inhibit`, and `lock-sessions`: `allow_active = auth_admin_keep`.
