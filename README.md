# WaveletRust

Experimental Android equalizer service with a Rust controller, Android Equalizer API bridge and local web dashboard. The Magisk module targets ARM64 Android 13+.

## Install

Download the ZIP from [GitHub Releases](https://github.com/klirick1/WaveletRust/releases), install it in Magisk and reboot. Open `http://127.0.0.1:8766` on the phone. EQ starts OFF. Enable EQ and save settings while Spotify is playing. Optional takeover requests priority 101 and may displace AudioFX.

Device and ROM compatibility varies. The Android Equalizer bridge was tested with short control and gain commands on X00TD. Full Magisk startup and sustained playback with v0.1.1 still require validation.

## Layout

- `src/` contains the Rust controller, session detection, settings and dashboard.
- `java/` contains the Android Equalizer bridge used by v0.1.1.
- `audio_bridge.cpp` and the native build scripts preserve the earlier C++ prototype.
- `magisk/` contains installer and packaging scripts.
- `releases/` contains versioned Magisk ZIPs.

## Build

Run `cargo test` for host tests. For a full build, install the Rust Android target `aarch64-linux-android`, Android NDK, JDK, Android SDK platform and build tools. Set `ANDROID_NDK_HOME`, `RUSTUP_HOME`, `CARGO_HOME`, `ANDROID_JAR` and `D8` to the corresponding local paths.

Run `bash magisk/build-java.sh` to create `artifacts/equalizer-bridge.jar`, then `bash magisk/build.sh` to build and package the controller. Set `WAVELET_ZIP` to override the output filename. Build scripts default to the developer's local toolchain paths when environment overrides are absent.
