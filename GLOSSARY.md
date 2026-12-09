# Control Tray

A standalone KDE Plasma panel widget that consolidates daily system status indicators and quick controls into one place.

## Language

### Surface

**Control Tray**:
The standalone Plasma panel widget that surfaces system status and quick controls in one place.
_Avoid_: custom system tray, applet, tray hub

**Compact Strip**:
The always-visible panel representation of the **Control Tray**, showing active status indicators and accepting direct click and scroll shortcuts.
_Avoid_: panel bar, tray icons, collapsed view

**Expanded Popup**:
The popover opened from the **Compact Strip** containing interactive controls for every available **Subsystem**.
_Avoid_: full view, drawer, control center, menu

### Subsystems

**Subsystem**:
One of the five independent system capabilities surfaced by the **Control Tray**: **Night Light**, **Screen Brightness**, **Battery**, **Power Profile**, and **Plasma Vault**.
_Avoid_: module, service, widget, plugin

**Night Light**:
Color-temperature shifting managed by the compositor, which the **Control Tray** can inhibit or resume.
_Avoid_: night color, redshift, blue-light filter

**Screen Brightness**:
Per-display backlight or luminance level controlled across attached displays.
_Avoid_: backlight, dimmer

**Primary Display**:
The display targeted by direct **Compact Strip** brightness scrolling—preferring the built-in internal panel when present, otherwise the first controllable display.
_Avoid_: main screen, default monitor

**Battery**:
Aggregate device power status, charge percentage, and remaining time to empty or full.
_Avoid_: power supply, UPS

**Power Profile**:
The active system performance-versus-efficiency mode (`Power Saver`, `Balanced`, or `Performance`).
_Avoid_: governor, tuned profile, power mode

**Plasma Vault**:
An encrypted user folder that can be mounted (open) or unmounted (closed) from the **Expanded Popup**.
_Avoid_: encrypted folder, cryo container
