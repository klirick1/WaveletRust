#!/usr/bin/env bash
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
libs="${DEVICE_LIB_DIR:?Set DEVICE_LIB_DIR to matching Android ROM arm64 libraries}"
ndk="${ANDROID_NDK_HOME:-/home/klirick/Public/Rust/toolchains/ndk/android-ndk-r26d}"
compiler="$ndk/toolchains/llvm/prebuilt/linux-x86_64/bin/aarch64-linux-android33-clang++"
for lib in libaudioclient.so libaudiofoundation.so framework-permission-aidl-cpp.so libutils.so libbinder.so libc++.so; do
  [[ -f "$libs/$lib" ]] || { echo "Missing $libs/$lib" >&2; exit 1; }
done
# Use the device's C++ runtime across the private platform ABI.
"$compiler" -nostdlib++ "$here/artifacts/audio_bridge.o" \
  -Wl,--allow-shlib-undefined "$libs/libaudioclient.so" "$libs/libaudiofoundation.so" \
  "$libs/framework-permission-aidl-cpp.so" "$libs/libutils.so" \
  "$libs/libbinder.so" "$libs/libc++.so" -o "$here/artifacts/waveletrust-audio-bridge"
echo "Linked bridge; validate loader and permissions on the matching ROM."
