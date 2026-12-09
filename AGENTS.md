## Agent skills

### Issue tracker

Issues and specs are tracked in GitHub Issues (`hermarDev/Custom-System-Tray-by-RUST`) via `gh`. See `docs/agents/issue-tracker.md`.

### Triage labels

Default five-role vocabulary (`needs-triage`, `needs-info`, `ready-for-agent`, `ready-for-human`, `wontfix`). See `docs/agents/triage-labels.md`.

### Domain docs

Single-context layout (`GLOSSARY.md` and `docs/adr/` at the repo root). See `docs/agents/domain.md`.

### Verification

Run `./scripts/check.sh` after code changes (`cargo fmt`, `cargo test --locked`, `clippy` with and without `qt-plugin`, Ninja build, offscreen `ctest`).

### Research

Consult `docs/research/plasma-6-8-cxx-qt.md`, `docs/research/dbus-session-kde.md`, `docs/research/dbus-system-power.md`, `docs/research/audio-pipewire-plasma.md`, `docs/research/dbus-network-bluetooth.md`, or `docs/research/dbus-dnd-power-actions.md` before changing Plasma packaging, `cxx-qt` bindings, PipeWire audio, or D-Bus contracts.
