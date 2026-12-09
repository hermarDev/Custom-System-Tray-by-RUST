#!/usr/bin/env bash
set -euo pipefail

BUILD_DIR="${BUILD_DIR:-build}"

cargo fmt --check
timeout 60 cargo test --locked
cargo clippy --all-targets -- -D warnings
cargo clippy --all-targets --features qt-plugin -- -D warnings
cmake -S . -B "$BUILD_DIR" -G Ninja
cmake --build "$BUILD_DIR"
mapfile -t QML_FILES < <(find plasmoid/contents/ui -name '*.qml' | sort)
QMLLINT="$(command -v qmllint-qt6 || command -v qmllint || true)"
if [ -n "$QMLLINT" ]; then
  "$QMLLINT" --missing-property disable -I "$BUILD_DIR/qml" "${QML_FILES[@]}"
elif [ -n "${CI:-}" ]; then
  echo "error: qmllint not found in CI environment" >&2
  exit 1
fi
while IFS= read -r icon; do
  if [[ "$icon" != *-symbolic ]]; then
    echo "error: non-symbolic QML fallback icon '$icon'" >&2
    exit 1
  fi
  if [ -d /usr/share/icons/breeze ] && ! find /usr/share/icons/breeze -name "${icon}.svg" -print -quit | grep -q .; then
    echo "error: QML fallback icon '$icon' not found in /usr/share/icons/breeze" >&2
    exit 1
  fi
done < <(grep -hoE '(icon\.name|source|fallback):\s*"[^"]+"' "${QML_FILES[@]}" | sed -E 's/.*"([^"]+)".*/\1/' | sort -u)
QT_QPA_PLATFORM=offscreen ctest --test-dir "$BUILD_DIR" --output-on-failure
