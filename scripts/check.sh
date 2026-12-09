#!/usr/bin/env bash
set -euo pipefail

BUILD_DIR="${BUILD_DIR:-build}"

cargo fmt --check
cargo test --locked
cargo clippy --all-targets -- -D warnings
cargo clippy --all-targets --features qt-plugin -- -D warnings
cmake -S . -B "$BUILD_DIR" -G Ninja
cmake --build "$BUILD_DIR"
QMLLINT="$(command -v qmllint-qt6 || command -v qmllint || true)"
if [ -n "$QMLLINT" ]; then
  "$QMLLINT" --missing-property disable -I "$BUILD_DIR/qml" plasmoid/contents/ui/*.qml
fi
QT_QPA_PLATFORM=offscreen ctest --test-dir "$BUILD_DIR" --output-on-failure
