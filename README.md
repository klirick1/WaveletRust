# WaveletRust native bridge

Magisk module for the X00TD running LineageOS 20. The Rust daemon manages
Spotify sessions, settings and the local web dashboard. Android's
DynamicsProcessing effect performs audio processing through the Java bridge.
The private C++ bridge and APK prototype are historical experiments.

## Build

From this directory run `bash magisk/build.sh` with the local Rust toolchain,
Android NDK, Java SDK and Node dependencies installed. The script builds CSS,
the Java bridge and the ARM64 daemon, runs Rust tests and packages a ZIP.
Set `WAVELET_ZIP` to choose the output path. Release signing uses the local
key under `.release-keys/`; keep it private. Run
`bash magisk/sign-release.sh` after packaging the version in
`magisk/module.prop` to generate the checksum and signature.

## Current features

- 31-band pre-EQ, 20 Hz–20 kHz, applied through Android DynamicsProcessing.
- Automatic Spotify session detection, optional AudioFX takeover on enable,
  persisted settings and built-in or saved presets.
- Web dashboard on port 8766, process metrics and LAN controls.
  Installation of signed updates is restricted to the phone's loopback
  dashboard. LAN control has no authentication; use a trusted network.
- Magisk updates can activate without reboot on the tested device. The
  dashboard refreshes after it observes the target version.

See [DASHBOARD.md](DASHBOARD.md) for controls and
[ROADMAP.md](ROADMAP.md) for planned work and validation limits.
