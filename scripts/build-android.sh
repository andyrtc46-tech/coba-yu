#!/usr/bin/env bash
set -euo pipefail

# Build obs-core shared library for Android arm64-v8a using cargo-ndk.
# Prerequisites:
#   cargo install cargo-ndk
#   rustup target add aarch64-linux-android
#   ANDROID_NDK_HOME pointing to your Android NDK installation.

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
OUT_DIR="$REPO_ROOT/android/jniLibs"

mkdir -p "$OUT_DIR"

if ! command -v cargo-ndk >/dev/null 2>&1; then
    echo "Error: cargo-ndk is not installed. Run: cargo install cargo-ndk" >&2
    exit 1
fi

echo "Building obs-core for Android arm64-v8a..."
cargo ndk -t arm64-v8a -o "$OUT_DIR" build --release \
    --manifest-path "$REPO_ROOT/crates/obs-core/Cargo.toml"

echo "Built shared library in: $OUT_DIR/arm64-v8a/libobs_core.so"
