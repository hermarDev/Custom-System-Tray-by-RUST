# Control Tray

A standalone KDE Plasma panel widget that consolidates daily system status indicators and quick controls into one place.

## Language

### Surface

**Control Tray**:
The standalone Plasma panel widget that surfaces system status and quick controls in one place.
_Avoid_: custom system tray, applet, tray hub

**Compact Strip**:
The always-visible panel representation of the **Control Tray**, showing active status indicators and accepting direct click, middle-click, and scroll shortcuts.
_Avoid_: panel bar, tray icons, collapsed view

**Expanded Popup**:
The compact floating popover (labeled "Control Center") opened from the **Compact Strip**, containing quick toggles, sliders, status cards, and **Sub-Views** for available **Subsystems**.
_Avoid_: full view, drawer, menu

**Sub-View**:
A dedicated drill-down page inside the **Expanded Popup** for a single **Subsystem** (such as **Network**, **Bluetooth**, **Audio**, or **Battery**), navigated via a back button or direct **Compact Strip** click.
_Avoid_: sub-panel, modal, dialog, second popup

### Subsystems

**Subsystem**:
One of the ten independent system capabilities surfaced by the **Control Tray**: **Night Light**, **Screen Brightness**, **Battery**, **Power Profile**, **Plasma Vault**, **Audio**, **Network**, **Bluetooth**, **Do Not Disturb**, and **Power Actions**.
_Avoid_: module, service, widget, plugin

**Night Light**:
Color-temperature shifting managed by the compositor, which the **Control Tray** can inhibit or resume.
_Avoid_: night color, redshift, blue-light filter

**Screen Brightness**:
Per-display backlight or luminance level controlled across attached displays.
_Avoid_: backlight, dimmer

**Primary Display**:
The display targeted by the default **Screen Brightness** slider and direct **Compact Strip** brightness scrolling—preferring the built-in internal panel when present, otherwise the first controllable display.
_Avoid_: main screen, default monitor

**Battery**:
Aggregate device power status, charge percentage, and remaining time to empty or full.
_Avoid_: power supply, UPS

**Power Profile**:
The active system performance-versus-efficiency mode (`Power Saver`, `Balanced`, or `Performance`), surfaced inside the **Battery** **Sub-View**.
_Avoid_: governor, tuned profile, power mode

**Plasma Vault**:
An encrypted user folder that can be mounted (open) or unmounted (closed) from the **Expanded Popup** when at least one vault is configured.
_Avoid_: encrypted folder, cryo container

**Audio**:
System output volume, microphone input volume, default device selection, and per-application playback stream volume and mute controls.
_Avoid_: sound, mixer, volume applet

**Network**:
Wireless network connectivity managed by the **Control Tray**, covering Wi-Fi radio power, visible and saved access points, **Hotspot**, and **Airplane Mode**.
_Avoid_: Wi-Fi manager, internet, connection manager

**Hotspot**:
A Wi-Fi access point hosted by the device using an existing saved sharing profile to share connectivity with other devices.
_Avoid_: tethering, access point mode, AP

**Airplane Mode**:
A composite toggle that disables all wireless radios (**Network** Wi-Fi/WWAN and **Bluetooth**) together and restores their prior states when turned off.
_Avoid_: flight mode, offline mode, radio kill

**Bluetooth**:
Short-range wireless adapter power and connection management for already-paired devices, including live device battery percentages when reported.
_Avoid_: BT, wireless peripherals

**Do Not Disturb**:
Notification suppression state reflecting both manual user silencing and active external application or automatic inhibitions.
_Avoid_: DND, silent mode, mute notifications

**Power Actions**:
Session and host lifecycle controls—Lock, Sleep, Hibernate, and Power Off—surfaced at the bottom of the **Expanded Popup** according to host availability.
_Avoid_: session menu, shutdown bar, leave actions
