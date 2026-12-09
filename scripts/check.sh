#!/usr/bin/env bash
set -euo pipefail

BUILD_DIR="${BUILD_DIR:-build}"

cargo fmt --check
cargo test --locked
cargo clippy --all-targets -- -D warnings
cargo clippy --all-targets --features qt-plugin -- -D warnings
cmake -S . -B "$BUILD_DIR" -G Ninja
cmake --build "$BUILD_DIR"
QT_QPA_PLATFORM=offscreen ctest --test-dir "$BUILD_DIR" --output-on-failure
