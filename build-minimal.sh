#!/usr/bin/env bash
set -euo pipefail
# Compile only. Linking requires matching device platform libraries.
here="$(cd "$(dirname "$0")" && pwd)"
deps="${WAVELET_DEPS:-$here/deps}"
ndk="${ANDROID_NDK_HOME:-/home/klirick/Public/Rust/toolchains/ndk/android-ndk-r26d}"
out="${WAVELET_OUT:-$here/artifacts}"
aidl="${AIDL:-$deps/wavelet-bt33/android-13/aidl}"
av="$deps/wavelet-frameworks-av"
base="$deps/wavelet-frameworks-base"
native="$deps/wavelet-frameworks-native"
gen="$out/generated"
mkdir -p "$gen/include" "$gen/src"
"$aidl" --lang=cpp --structured --version=1 --hash=notfrozen --stability=vintf \
  -I"$base/media/aidl" -h"$gen/include" -o"$gen/src" "$base"/media/aidl/android/media/audio/common/*.aidl
"$aidl" --lang=cpp --structured -I"$av/aidl" -I"$av/media/libaudioclient/aidl" \
  -I"$av/media/libshmem/aidl" -I"$base/media/aidl" -I"$native/libs/permission/aidl" \
  -h"$gen/include" -o"$gen/src" "$av"/media/libaudioclient/aidl/android/media/*.aidl \
  "$av"/media/libshmem/aidl/android/media/*.aidl "$av"/aidl/android/media/*.aidl \
  "$native/libs/permission/aidl/android/content/AttributionSourceState.aidl"
compiler="$ndk/toolchains/llvm/prebuilt/linux-x86_64/bin/aarch64-linux-android33-clang++"
mkdir -p "$out/cxx-overlay"
cp "$ndk/toolchains/llvm/prebuilt/linux-x86_64/sysroot/usr/include/c++/v1/__config_site" "$out/cxx-overlay/__config_site"
sed -i 's/_LIBCPP_ABI_NAMESPACE __ndk1/_LIBCPP_ABI_NAMESPACE __1/' "$out/cxx-overlay/__config_site"
"$compiler" -std=c++17 -Wno-inconsistent-missing-override -Wno-deprecated-declarations \
  -I"$out/cxx-overlay" -I"$native/libs/binder/ndk/include_cpp" -I"$gen/include" -I"$av/include" \
  -I"$av/media/libmediahelper/include" -I"$av/media/libaudiofoundation/include" \
  -I"$av/media/liberror/include" -I"$av/media/libaudioclient/include" -I"$av/media/libmedia/include" \
  -I"$deps/wavelet-system-media/audio/include" -I"$deps/wavelet-system-core/libutils/include" \
  -I"$deps/wavelet-system-core/libcutils/include" -I"$native/libs/binder/include" \
  -I"$deps/wavelet-libbase/include" -I"$deps/wavelet-logging/liblog/include" \
  -c "$here/audio_bridge.cpp" -o "$out/audio_bridge.o"
echo "Compiled $out/audio_bridge.o (linking still required)"
