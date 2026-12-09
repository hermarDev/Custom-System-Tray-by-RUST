# Coding Standards

Reviewed against diffs after implementation. Mechanical Rust/formatting checks belong in `./scripts/check.sh`; rules here cover repo-specific judgement calls.

## D-Bus service lifecycle

- Pair every D-Bus watcher's in-flight calls with `NameOwnerChanged` teardown (`service_owner`), clearing stale state immediately on owner loss and re-hydrating cleanly on replacement owners.
- Drain queued commands on reconnect, cap startup retries for optional module probing (such as the `kded6` Plasma Vault module), and back off on watcher exit so absent services or broken streams never poll or spin CPU; service-owner reconnect loops in `src/runtime.rs` use bounded reconnect backoff rather than a startup cap.
- Release held external resources (such as **Night Light** inhibition cookies) both on explicit toggle and on owner loss or controller teardown.

## QML theming and icons

- Tint active states consistently with `Kirigami.Theme.highlightColor` across both **Compact Strip** and **Expanded Popup**.
- Co-locate each subsystem's status badges with its controls, and guard interactive bindings (such as `when: !slider.pressed`) against external D-Bus updates mid-interaction.
- Use verified Breeze `-symbolic` icon names via `Kirigami.Icon`, providing a verified Breeze fallback whenever a D-Bus-supplied icon name is empty or unavailable (`./scripts/check.sh` enforces `-symbolic` QML fallback names; review checks visual icon appropriateness and D-Bus fallbacks).

## CMake install targets

- Keep every install and `install-local` target `DESTDIR`-safe and prefix-clean so both staged packaging (`DESTDIR=... cmake --install ...`) and user-local installs succeed without unexpected side effects.
