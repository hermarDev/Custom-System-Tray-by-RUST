# Lock v1 to five D-Bus subsystems with fast daily controls only

v1 of the **Control Tray** surfaces exactly five **Subsystems**—**Night Light**, **Screen Brightness**, **Battery**, **Power Profile**, and **Plasma Vault**—scoped strictly to daily toggles, sliders, and status readouts. Audio (PipeWire), network (NetworkManager), Bluetooth, notifications, clipboard, third-party SNI tray hosting, and settings/management dialogs (Night Light temperature/schedule, battery history/charge thresholds, vault creation/import/deletion) are explicitly out of scope for v1.

## Considered Options

- **Full System Tray replacement (SNI + PipeWire + NetworkManager + Bluetooth)**: Dramatically larger D-Bus/protocol surface and higher risk of regressions before proving the `cxx-qt` + Plasma 6.8 architecture end-to-end.

## Consequences

- Users keep Plasma's built-in System Tray (or other applets) for audio, network, notifications, and third-party SNI icons while v1 proves the core architecture.
- Unavailable **Subsystems** hide cleanly and dynamically re-attach if their D-Bus service appears later.
