# Expand v2 Control Tray to ten subsystems with bounded daily controls

v2 of the **Control Tray** expands from v1's five **Subsystems** to ten—retaining **Night Light**, **Screen Brightness**, **Battery**, **Power Profile**, and conditional **Plasma Vault**, and adding **Audio**, **Network** (Wi-Fi, **Hotspot**, **Airplane Mode**), **Bluetooth**, **Do Not Disturb**, and **Power Actions**—while keeping every surface strictly bounded to fast daily controls inside a single 360–420 px **Expanded Popup**. Notification history, clipboard, MPRIS media controls, third-party SNI tray hosting, Bluetooth pairing (`org.bluez.Agent1`), Enterprise 802.1X/hidden Wi-Fi forms, first-time **Hotspot** profile creation, and >100% audio volume boost remain explicitly out of scope for v2.

## Considered Options

- **Keep v1 five-subsystem scope (`ADR-0003`, dropped)**: Proved the `cxx-qt` + Plasma 6.8 architecture, but left users splitting daily **Audio**, **Network**, **Bluetooth**, **Do Not Disturb**, and **Power Actions** across Plasma's built-in System Tray and Application Launcher.
- **Full System Tray and System Settings replacement**: Hosting SNI icons, notification history, clipboard, MPRIS, Bluetooth PIN/passkey pairing agents, and full network configuration dialogs would bloat the compact popover and duplicate KDE System Settings (`kcmshell6`).

## Consequences

- The **Expanded Popup** uses an in-popup `StackView` (`Home` plus **Network**, **Bluetooth**, **Audio**, and **Battery** **Sub-Views**) styled with `Kirigami.Theme` tokens; **Power Profile** moves into the **Battery** **Sub-View**, **Plasma Vault** renders only when at least one vault exists, and unavailable **Power Actions** (e.g., `Hibernate` when `CanHibernate` is `"na"`) hide cleanly.
- Advanced setup (new Bluetooth pairing, Enterprise 802.1X/hidden Wi-Fi, first-time **Hotspot** profile creation) delegates to KDE System Settings (`kcmshell6`).
- User **Do Not Disturb** toggles via `plasmanotifyrc` (`[DoNotDisturb] Until` + KConfig notify) rather than `org.freedesktop.Notifications.Inhibit()`, preserving external application inhibitions; `Power Off` routes through `org.kde.LogoutPrompt.promptShutDown()`.
