#!/usr/bin/env bash
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$here/.." && pwd)"
export RUSTUP_HOME="${RUSTUP_HOME:-/home/klirick/Public/Rust/toolchains/rustup}"
export CARGO_HOME="${CARGO_HOME:-/home/klirick/Public/Rust/toolchains/cargo}"
ndk="${ANDROID_NDK_HOME:-/home/klirick/Public/Rust/toolchains/ndk/android-ndk-r26d}"
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$ndk/toolchains/llvm/prebuilt/linux-x86_64/bin/aarch64-linux-android33-clang"
cargo="${CARGO:-$CARGO_HOME/bin/cargo}"
npm --prefix "$root" run css:build
bash "$here/build-java.sh"
"$cargo" test --manifest-path "$root/Cargo.toml"
"$cargo" build --release --target aarch64-linux-android --manifest-path "$root/Cargo.toml"
mkdir -p "$root/releases"
bash "$here/package.sh" "$root" "${WAVELET_ZIP:-$root/releases/WaveletRust-magisk-v0.1.12.zip}"
