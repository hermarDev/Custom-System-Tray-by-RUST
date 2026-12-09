# Use in-process libpulse-binding for Audio over pipewire-rs or private Plasma QML

The **Audio** **Subsystem** talks to `pipewire-pulse` in-process from the `cxx-qt` Rust plugin via `libpulse-binding` (`pa_threaded_mainloop`), exposing default output sink, default microphone source (excluding monitor sources), and per-app playback streams (`SinkInputInfo`) alongside the existing D-Bus controllers. This gives first-class mixer semantics (`@DEFAULT_SINK@`, `monitor_of_sink`, `has_volume`/`volume_writable`, `application.icon_name`) without `bindgen`/`libclang` or private KDE QML APIs.

## Considered Options

- **`pipewire-rs` (`pipewire` crate)**: Requires `pipewire-devel` plus `bindgen`/`libclang`, and forces manual tracking of PipeWire `Registry` globals, WirePlumber `default` metadata, SPA pods, and internal filter/DSP nodes that `pipewire-pulse` already normalizes.
- **Spawning `pactl` / `wpctl` subprocesses**: Adds fork/exec latency during continuous slider drags, relies on fragile CLI parsing, and lacks structured per-app stream JSON in `wpctl`.
- **KDE `org.kde.plasma.private.volume` QML plugin**: Private unstable KDE API (`*.private.*`) that bypasses the Rust backend architecture and can break across Plasma releases.

## Consequences

- Build hosts must install `pulseaudio-libs-devel` (for `libpulse.pc` / `-lpulse`), with no `libclang` or `bindgen` dependency.
- `pa_threaded_mainloop` runs on its own background thread independent of `plasmashell`'s Qt/GLib event loop, pushing immutable snapshots to Qt via `CxxQtThread` and reconnecting with bounded backoff when `pipewire-pulse` restarts.
- Works identically on PipeWire (`pipewire-pulse`) and legacy PulseAudio hosts.
