# Standalone Plasma 6 panel plasmoid instead of System Tray child

We ship the **Control Tray** (`dev.hermar.customtray`, `X-Plasma-API-Minimum-Version: 6.0`) as a standalone Plasma 6 panel plasmoid rather than a System Tray child (`X-Plasma-NotificationArea: true`). This lets the **Compact Strip** own its horizontal multi-indicator layout, direct brightness wheel scrolling, middle-click **Night Light** toggle, and single unified **Expanded Popup**.

## Considered Options

- **System Tray child applet (`X-Plasma-NotificationArea: true`)**: Automatically grouped inside Plasma's built-in System Tray, but constrained to a single square tray icon slot with no multi-indicator **Compact Strip** control.
