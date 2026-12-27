# WaveletRust roadmap

## Current baseline

Version 0.1.18 provides a Rust controller, Android DynamicsProcessing bridge,
31-band EQ, presets, session detection and a web dashboard. The X00TD dashboard,
active Spotify session and preset selector were observed on-device. Rust tests
and ZIP checksum passed during the release build. Full frequency response,
clipping, latency and long-term battery cost remain unmeasured.

## Agreed priorities

The manual preamp and channel balance are implemented in source. Device
assignments are also implemented in source using Android's reported Bluetooth
route name. Reconnect behavior still requires device validation. Names can
collide between devices. Release 0.1.18 predates these changes.

1. **Automatic preamp:** derive conservative headroom from combined gains.
   Expose the attenuation and test boosted presets for clipping.
2. **Limiter:** evaluate Android DynamicsProcessing limiter support and expose
   bounded controls after output tests. Verify bypass and channel behavior.
3. **GraphicEQ import:** validate frequency/gain data, interpolate to the
   supported grid and account for headroom. Use independently licensed data.
4. **Bluetooth profiles:** support manual assignment first, then restore
   assignments on reconnect with an override. Avoid exporting raw addresses.

## Validation

Test speaker and TWS routes, session changes and AudioFX conflicts on X00TD.
Repeat matched EQ on/off CPU samples and measure latency and clipping where
possible. Mark untested routes and codecs explicitly. APK analysis in
`../WAVELET_APK_ANALYSIS.md` is historical reference and contains limitations.
