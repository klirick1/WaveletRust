# WaveletRust

An experimental Android equalizer service written in Rust with a C++ platform audio bridge and a local web dashboard. The Magisk module targets ARM64 devices with compatible private Android audio APIs.

## Install

Download `WaveletRust-magisk-v0.1.0.zip` from the repository and install it in Magisk. Reboot, then open `http://127.0.0.1:8766` on the device. EQ starts disabled. Enable it and save settings to apply gains to an active Spotify session. AudioFX takeover is optional and may displace another equalizer.

The module is experimental. Magisk startup and ROM compatibility must be validated on the target device. Disable the module in Magisk if it causes problems.

## Build

Run `bash magisk/build.sh` with Rust, the `aarch64-linux-android` Rust target, Python 3, and Android NDK r26d installed. Set `ANDROID_NDK_HOME`, `RUSTUP_HOME`, and `CARGO_HOME` to your local paths. The script runs unit tests and builds the controller, then packages it with the existing bridge binary.

To rebuild the bridge, provide matching Android platform headers and AIDL tools as described in `build-minimal.sh`, then run `DEVICE_LIB_DIR=/path/to/rom/libs bash link-minimal.sh`. Platform dependencies and compiled bridge artifacts are excluded from Git. The packaging script expects the resulting bridge at `artifacts/waveletrust-audio-bridge`.

## Source

- `src/` contains the controller, session detection, settings, presets and web dashboard.
- `audio_bridge.cpp` implements the native audio bridge.
- `magisk/` contains the installer and packaging scripts.

Run `cargo test` for host unit tests. Private audio ABI compatibility, SELinux and device startup require separate on-device testing.
