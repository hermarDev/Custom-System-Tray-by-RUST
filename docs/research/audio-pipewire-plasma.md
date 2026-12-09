# Audio & Per-App Streams on KDE Plasma 6 (PipeWire + `pipewire-pulse`)

Research notes grounded in primary sources: local Fedora 45 / KDE Plasma `6.8.4` runtime inspection (`pipewire 1.6.12`, `pipewire-pulseaudio 1.6.12`, `wireplumber 0.5.19`, `pulseaudio-libs 17.0`, `pulseaudio-qt-qt6 1.8.1`, `plasma-pa 6.8.4`), live `pactl` / `wpctl` / `pw-dump` output, `libKF6PulseAudioQt.so.5` / `libpulse.so.0` binary inspection, and upstream PulseAudio, PipeWire, WirePlumber, `libpulse-binding`, and `pipewire-rs` documentation.

> **Verification boundary:** Live `pactl`, `wpctl`, `pw-dump`, and `systemctl --user` ran against the active PipeWire (`pipewire-0`) and `pipewire-pulse` (`/run/user/1000/pulse/native`) user daemons on this host. Because no audio playback stream was active during capture, `sink-inputs` (`[]`) and `media.role` filtering were verified via `libKF6PulseAudioQt.so.5`, `PulseObjectFilterModel.qml`, and upstream `pulseaudio-qt` / `plasma-pa` / `module-protocol-pulse` sources. Neither `pulseaudio-libs-devel` nor `pipewire-devel` is currently installed (`pkg-config --modversion libpulse libpipewire-0.3` fails; `/usr/lib64/` has `.so.0` runtime symlinks only).

---

## 1. Host Runtime Stack & Protocol Translation

**Primary sources:** `pactl info`, `systemctl --user status pipewire pipewire-pulse wireplumber`, `/usr/share/pipewire/pipewire-pulse.conf`, `docs.pipewire.org`.

On Fedora 45 KDE Plasma `6.8.4`, audio runs on three user systemd units:
- `pipewire.service` (`/usr/bin/pipewire`, `1.6.12`, core `pipewire-0`)
- `wireplumber.service` (`/usr/bin/wireplumber`, `0.5.19`, policy/routing/default-node selection)
- `pipewire-pulse.service` (`/usr/bin/pipewire-pulse`, `1.6.12`, loading `libpipewire-module-protocol-pulse`, listening on `/run/user/1000/pulse/native`)

`pactl info` reports:
- `Server Name: PulseAudio (on PipeWire 1.6.12)`
- `Server Version: 15.0.0` (PulseAudio protocol version `35`)
- `Default Sink: alsa_output.pci-0000_03_00.6.analog-stereo`
- `Default Source: alsa_input.pci-0000_03_00.6.analog-stereo`

`/usr/share/pipewire/pipewire-pulse.conf` loads `module-always-sink`, `module-device-manager`, `module-device-restore`, and `module-stream-restore` by default, so PulseAudio `libpulse` clients (`pactl`, `libKF6PulseAudioQt.so.5`, `libpulse-binding`) see full PulseAudio sink/source/sink-input semantics backed by WirePlumber and PipeWire SPA nodes.

---

## 2. Default Output Sink & Default Microphone Source

**Primary sources:** `pw-dump` (objects `40`, `55`, `56`), `pactl -f json list sinks`, `pactl -f json list sources`, `/usr/share/wireplumber/scripts/default-nodes/*.lua`, `freedesktop.org/software/pulseaudio/doxygen/`, `docs.rs/libpulse-binding`.

### 2.1 Default Device Resolution

| Concept | PipeWire / WirePlumber Native | PulseAudio / `pipewire-pulse` (`libpulse`) |
| :--- | :--- | :--- |
| **Active default sink** | `default` metadata (`id: 40`), key `default.audio.sink` (`{"name": "..."}`) | `ServerInfo.default_sink_name` (`Option<Cow<'static, str>>`), or `"@DEFAULT_SINK@"` |
| **Configured preference** | `default` metadata key `default.configured.audio.sink` (persists across unplug; observed holding `bluez_output.95_DB_27_B8_19_97.1` while active fallback was `alsa_output.pci-0000_03_00.6.analog-stereo`) | Managed internally by WirePlumber (`state-default-nodes.lua`, `find-selected-default-node.lua`) |
| **Active default source** | `default` metadata key `default.audio.source` | `ServerInfo.default_source_name`, or `"@DEFAULT_SOURCE@"` |
| **Switch default device** | Set `default.configured.audio.sink` / `.source` in `default` metadata | `Introspector::set_default_sink(name)` / `set_default_source(name)` (`pa_context_set_default_sink` / `_source`) |

### 2.2 Sinks, Sources, and Monitor Filtering

- **Output sinks (`SinkInfo` / `Audio/Sink`):** Match `SinkInfo.name` against `ServerInfo.default_sink_name`. Useful fields: `index`, `name`, `description` (`"Ryzen HD Audio Controller Analog Stereo"`), `volume` (`ChannelVolumes`), `mute` (`bool`), `base_volume`, `ports` (`PortInfo`, e.g. `Speakers` vs `Headphones` with `available` status), `active_port`, and `proplist` (`device.icon_name`, e.g. `"audio-card-analog"`).
- **Microphone sources (`SourceInfo` / `Audio/Source`):** `pactl -f json list sources` and PulseAudio `get_source_info_list` return **both** physical capture sources (`index: 56`, `alsa_input.pci-0000_03_00.6.analog-stereo`, `monitor_of_sink: None`) **and** sink monitor sources (`index: 55`, `alsa_output...analog-stereo.monitor`, `monitor_of_sink: Some(55)`).
  - **Filter rule for device lists:** Exclude monitor sources where `SourceInfo.monitor_of_sink.is_some()` (and dummy sink `"auto_null"`, matching KDE's `PulseObjectFilterModel.qml`).
- **Selecting default sink/source volume:** Passing `"@DEFAULT_SINK@"` / `"@DEFAULT_SOURCE@"` to `get_sink_info_by_name` / `get_source_info_by_name` or `set_sink_volume_by_name` / `set_sink_mute_by_name` works in `libpulse`, or keep a cached `ServerInfo.default_sink_name` / `default_source_name` updated on `Facility::Server` events so UI device selectors and volume/mute stay consistent.

---

## 3. Per-App Playback Streams (`SinkInput` vs. PipeWire Nodes)

**Primary sources:** `libKF6PulseAudioQt.so.5` (`nm -DC`, `strings`), `/usr/lib64/qt6/qml/org/kde/plasma/private/volume/PulseObjectFilterModel.qml`, `docs.rs/libpulse-binding`, `invent.kde.org/libraries/pulseaudio-qt`, `invent.kde.org/plasma/plasma-pa`.

### 3.1 Representation

- **Via `pipewire-pulse` (`libpulse`):** Each active playback stream is a `SinkInputInfo` (`pa_sink_input_info`), with:
  - `index: u32`, `name: Option<Cow<'static, str>>` (`media.name` / stream name)
  - `client: Option<u32>` (index into `ClientInfo` via `get_client_info` / `get_client_info_list`)
  - `sink: u32` (target sink index), `corked: bool`
  - `volume: ChannelVolumes`, `mute: bool`, `has_volume: bool`, `volume_writable: bool` (must guard `set_sink_input_volume` / `set_sink_input_mute` on `has_volume && volume_writable`)
  - `proplist: Proplist`
- **Via native PipeWire:** Streams appear as `PipeWire:Interface:Node` with `media.class == "Stream/Output/Audio"`, linked to sinks via `PipeWire:Interface:Link`. Volume/mute live on SPA `Param::Props` (`SPA_PROP_channelVolumes`, `SPA_PROP_mute`).

### 3.2 App Name & Icon Resolution

Verified in `libKF6PulseAudioQt.so.5` strings and `PulseObject::iconName()`:
1. **Display name:** Check stream `proplist` keys `application.name` -> fallback `ClientInfo.proplist.get_str("application.name")` -> fallback `ClientInfo.name` -> fallback `SinkInputInfo.name` (`media.name`).
2. **Icon name (`application.icon_name`):** Check `SinkInputInfo.proplist.get_str("application.icon_name")` -> fallback `ClientInfo.proplist.get_str("application.icon_name")` -> fallback `application.id` (desktop ID) -> fallback `application.process.binary` -> generic `"audio-x-generic"`.

### 3.3 Filtering Out Internal & Event Streams

Confirmed directly in `/usr/lib64/libKF6PulseAudioQt.so.5` strings and `PulseObjectFilterModel.qml`:
- **`media.role == "event"`:** `pulseaudio-qt` logs `"Ignoring event role sink input."` and filters out system notification/feedback event streams (`sink-input-by-media-role:event`, e.g., `libcanberra` feedback sounds; note `pw-dump` metadata `id: 42` also shows `restore.stream.Output/Audio.media.role:Notification` on this host).
- **GStreamer probe streams (`virtualStream`):** `libKF6PulseAudioQt.so.5` explicitly checks for `"pulsesink probe"` (`SinkInputInfo.name`), plus `application.id` values `"org.PulseAudio.pavucontrol"` and `"org.gnome.VolumeControl"` (used by mixers/monitors) and virtual streams.
- **Streams without adjustable volume:** Filter or disable sliders when `!has_volume || !volume_writable`.
- **Internal routing / filter nodes (if using PipeWire directly):** Also exclude nodes with `node.virtual == "true"` or `node.link-group` (smart filter / loopback internals seen in `find-best-default-node.lua`).

---

## 4. Architecture Comparison for an In-Process `cxx-qt` QML Plugin

**Primary sources:** `Cargo.toml` (`crate-type = ["cdylib"]`, `cxx-qt 0.10`, `tokio 1`, `zbus 5`), `docs/research/plasma-6-8-cxx-qt.md`, `docs.rs/libpulse-binding`, `crates.io/crates/libpulse-sys`, `gitlab.freedesktop.org/pipewire/pipewire-rs`, `/usr/lib64/qt6/qml/org/kde/plasma/private/volume/`.

| Criterion | `libpulse-binding` (`pa_threaded_mainloop`) | `pipewire-rs` (`pipewire` crate) | Spawning `wpctl` / `pactl` | KDE `org.kde.plasma.private.volume` |
| :--- | :--- | :--- | :--- | :--- |
| **Protocol / Backend** | PulseAudio protocol over `/run/user/$UID/pulse/native` (`pipewire-pulse`) | Native PipeWire protocol (`pipewire-0`) + SPA pods | Child processes (`pactl subscribe`, `pactl -f json`, `wpctl`) | C++ QML plugin (`libplasma-volume-declarative.so` -> `libKF6PulseAudioQt.so.5` -> `libpulse-mainloop-glib`) |
| **Build dependencies on Fedora 45** | `libpulse-sys` uses pre-written FFI + `pkg-config` (needs `pulseaudio-libs-devel` for `libpulse.pc` and `/usr/lib64/libpulse.so`, **no `libclang`/`bindgen`**) | `pipewire-sys` runs `bindgen` + `system-deps` (needs `pipewire-devel` **and** `clang-devel`/`libclang` headers) | None beyond `tokio::process` | QML import only; bypasses Rust backend |
| **API ergonomics for mixer UI** | First-class `ServerInfo`, `SinkInfo`, `SourceInfo`, `SinkInputInfo`, `ChannelVolumes`, `monitor_of_sink` | Low-level: must track `Registry` globals + `Metadata` (`default`) + `Node` params (`Spa:Pod`) + `Link` graph manually | Fragile CLI text/JSON parsing; `wpctl` has no structured per-app stream JSON | Ready-made QAbstractListModels (`SinkModel`, `SinkInputModel`), **but private unstable KDE API** (`*.private.*`) |
| **Runtime overhead & reliability** | In-process socket + event callback; zero forks | In-process socket; zero forks | Fork/exec overhead on every volume drag or subscribe line; zombie/pipe hazard in `plasmashell` | In-process, shares `plasmashell` GLib main loop (`libpulse-mainloop-glib`) |
| **Cross-desktop / future risk** | Works identically on PipeWire (`pipewire-pulse`) and legacy PulseAudio | PipeWire-only; exposes internal filter/DSP nodes that `pipewire-pulse` already normalizes | High latency for smooth slider drags | Breaks outside Plasma or if `plasma-pa` private QML types change across Plasma releases |

**Recommendation:** Use **`libpulse-binding`** (`pa_threaded_mainloop`) inside the Rust `cxx-qt` plugin. It talks directly to `pipewire-pulse` in-process, avoids `bindgen`/`libclang` and SPA pod parsing complexity, gives exact PulseAudio mixer semantics (`@DEFAULT_SINK@`, `monitor_of_sink`, `SinkInputInfo.has_volume` / `application.icon_name`), and keeps all state/D-Bus/audio architecture unified in Rust. *(Requires installing `pulseaudio-libs-devel` on the build host so `ld` finds `-lpulse` / `libpulse.pc`.)*

---

## 5. Volume Scaling, Event Subscription, Threading & Reconnect Lifecycle

**Primary sources:** `<pulse/volume.h>` (freedesktop.org Doxygen), `libpulse.so.0` verified via `ctypes`, `libKF6PulseAudioQt.so.5` disassembly (`objdump -d`), `docs.rs/libpulse-binding`, `docs/research/plasma-6-8-cxx-qt.md`.

### 5.1 Volume Scaling & Maximum Cap

Verified directly against `/usr/lib64/libpulse.so.0` and `libKF6PulseAudioQt.so.5`:
- **Scale:** PulseAudio `pa_volume_t` (`u32`, `Volume(pub u32)`) uses a **cubic** perceptual scale where:
  - `PA_VOLUME_MUTED` = `0` (`0%`)
  - `PA_VOLUME_NORM` (`Volume::NORMAL`) = `65536` (`0x10000`, `100%`, `0.00 dB`, linear `1.0`)
  - Linear amplitude relation: $\text{linear} = (\text{vol} / 65536)^3$, $\text{dB} = 20 \log_{10}(\text{linear}) = 60 \log_{10}(\text{vol} / 65536)$.
  - Verified on this host's mic source (`id: 56`): `pactl` reports `17990 / 27% / -33.69 dB`, `wpctl` reports `0.27`, `pw-dump` reports `channelVolumes: [0.020685, 0.020685]`, and `libpulse.so.0` `pa_sw_volume_to_linear(17990) == 0.020685`.
  - Use `pa_volume_t` percentage directly for UI sliders (`pct = (vol.0 as f64 / 65536.0) * 100.0`, or `Volume::print` / `ChannelVolumes::avg()`) rather than converting to linear and re-cubing; `pipewire-pulse` already translates `pa_volume_t <-> SPA_PROP_channelVolumes` cubically.
- **100% vs. >100% cap:**
  - `PulseAudioQt::normalVolume()` returns `0x10000` (`65536`).
  - `PulseAudioQt::maximumUIVolume()` calls `pa_sw_volume_from_dB(11.0)`, which `libpulse.so.0` evaluates to `99957` (`1.5252x` of `PA_VOLUME_NORM`), matching PulseAudio's `PA_VOLUME_UI_MAX`.
  - KDE `plasma-pa` (`GlobalConfig.raiseMaximumVolume`) caps standard sliders at `100%` (`65536`) by default, and allows `150%` (`98304` = `1.5 * 65536`) when `raiseMaximumVolume` is enabled. Expose a configurable max (default `100%`, optional boost to `150%` / `PA_VOLUME_UI_MAX`) and clamp incoming slider writes before calling `ChannelVolumes::set(channels, Volume(v))`.

### 5.2 Event Subscription & Coalescing

1. On `Context` reaching `State::Ready`, register `context.set_subscribe_callback(...)` and call `context.subscribe(InterestMaskSet::SINK | InterestMaskSet::SOURCE | InterestMaskSet::SINK_INPUT | InterestMaskSet::CLIENT | InterestMaskSet::SERVER, ...)`.
2. Perform an initial full introspection snapshot (`get_server_info`, `get_sink_info_list`, `get_source_info_list`, `get_sink_input_info_list`, `get_client_info_list`).
3. On subsequent events `(facility, operation, index)`:
   - `Operation::Removed`: drop the item from local state by `(facility, index)` immediately.
   - `Operation::New` / `Operation::Changed`: trigger targeted `get_*_info_by_index(index)` (or `get_server_info` for `Facility::Server`, which updates `default_sink_name` / `default_source_name`).
   - Coalesce/debounce rapid slider writes (e.g. latest-value-wins or 16–30 ms throttle) to avoid flooding `pipewire-pulse` during drag gestures.

### 5.3 Thread-Safety Inside `plasmashell`

- Generated `cxx-qt` `QObject`s are `!Send + !Sync` and must only be mutated on the Qt GUI thread (`CxxQtThread` via `self.qt_thread()`).
- **Why `pa_threaded_mainloop` (`libpulse_binding::mainloop::threaded::Mainloop`) fits best:**
  - It owns an isolated background OS thread and recursive mutex (`ml.lock()` / `ml.unlock()`), independent of `plasmashell`'s Qt/GLib main event loop (unlike `libpulse-mainloop-glib`, avoiding re-entrancy or main-thread stalls if `pipewire-pulse` blocks).
  - Run a dedicated Rust command/actor task (or `std::thread` + `tokio::sync::mpsc`) that owns `Mainloop` and `Context`, executes PulseAudio commands under `ml.lock()`, and pushes immutable audio state snapshots to Qt via `qt_thread.queue(|mut qobj| ...)`.
  - Never call `ml.lock()` from inside a PulseAudio callback (the background loop already holds the lock during callbacks), and call `ml.stop()` only with the lock released.

### 5.4 Reconnect Lifecycle (`pipewire-pulse` Restart)

When `systemctl --user restart pipewire-pulse` (or `pipewire`) runs, the Unix socket closes and `Context::get_state()` transitions to `State::Failed` or `State::Terminated`:
1. In the `context.set_state_callback(...)` handler, detect `State::Failed | State::Terminated`.
2. Emit an unavailable/disconnected state to Qt and clear stale sink/source/stream models (matching `PulseAudioQt::Context::reconnectDaemon()`).
3. Tear down the old `Context` (and `Mainloop` if restarting the loop), wait with bounded exponential backoff (e.g. `250 ms` -> `500 ms` -> `1 s` -> `2 s` cap) so `pipewire-pulse.socket` activation completes cleanly, then construct a fresh `Context`, reconnect (`FlagSet::NOFLAGS`), and re-run initial subscription + introspection once `State::Ready` fires.
