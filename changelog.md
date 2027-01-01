# WaveletRust changelog

## v0.1.29

- Add per-band minus and plus buttons for 0.1 dB EQ adjustments.

## v0.1.28

- Remove temporary DSP gain and limiter diagnostic file writes.

## v0.1.27

- Save the latest DSP gain and limiter readback to local diagnostic files when Android logd is unavailable.

## v0.1.26

- Log gain and limiter readback from the active Dynamics Processing instance for diagnostics.

## v0.1.25

- Start with Low, Mid, High and Audio Settings collapsed.
- Mark modified presets with an asterisk and undo changes to the active preset.
- Save EQ and Audio Effects in new presets while retaining legacy preset compatibility.
- Restore effects alongside EQ for device profiles.

## v0.1.24

- Move Preamp Gain and Channel Balance to Audio Settings.
- Expand gain and balance ranges to ±20 dB.

## v0.1.23

- Fix hidden slider inputs causing horizontal viewport overflow.
- Keep the compact header within the viewport and show Audio Effects slider fill.
- Map Dynamic Boost to the FxSound gain curve.
- Refine Android approximations for Clarity, Ambience, Surround and Bass Boost.

## v0.1.22

- Fix header positioning and use vertical EQ sliders in Low, Mid and High groups.
- Limit EQ sliders to ±12 dB.
- Add experimental Dynamic Boost gain mapping with EQ headroom and a limiter.

## v0.1.21

- Keep the dashboard header fixed while scrolling.
- Group EQ bands into collapsible Bass, Mid and Treble sections with horizontal sliders.
- Keep the EQ graph visible within the equalizer section.

## v0.1.20

- Detect active media sessions across application packages.
- Use a generic audio waiting status in the dashboard.
- Restrict slider dragging to the thumb.

## v0.1.19

- Add manual preamp and channel balance.
- Add device preset assignments and Android audio effects with 0–10 sliders.
- Effects are experimental and require device validation.

## v0.1.18

- Combine built-in and saved presets into one grouped selector with instant application.
- Compact the header while scrolling and restrict preset management to saved presets.

## v0.1.17

- Compact the dashboard header and simplify EQ session status.
- Improve preset fields and button spacing.
- Declare UTF-8 for the dashboard and refresh after the new version is active.
- Simplify update progress messages.

## v0.1.16

- Move Flat and Bass cut into built-in presets.
- Restrict slider dragging to the knob to prevent accidental EQ changes while scrolling.

## v0.1.15

- Move session status and EQ toggle into the sticky header.

## v0.1.8

- Add signed update checks and Magisk installation from the dashboard.

## v0.1.7

- Show pending changes, applying, active, waiting and error states on the dashboard.

## v0.1.6

- Set a valid working directory for the Android audio bridge after live updates.

## v0.1.5

- Clear inherited Android socket variables before starting the audio bridge.
- Stop retrying after repeated bridge failures.

## v0.1.4

- Enable EQ automatically requests AudioFX control.

## v0.1.3

- Activate staged Magisk updates without reboot when possible, with daemon rollback on failure.

## v0.1.2

- Add Magisk update metadata and release download URL.

## v0.1.1

- Use Android Equalizer API for the audio bridge.

## v0.1.0

- Initial experimental Magisk module.
## v0.1.10

- Allow private LAN clients to control EQ and presets. Restrict update installation to loopback clients.

## v0.1.9

- Compile dashboard styling locally with Tailwind CSS and embed the generated stylesheet in the daemon.

## v0.1.11

- Replace the five-band Android Equalizer bridge with Dynamics Processing 31-band pre-EQ, with logarithmic cutoffs from 20 Hz to 20 kHz.
- Migrate legacy five-band settings and presets to the nearest cutoff.

## v0.1.14

- Keep the dashboard header and process metrics visible while scrolling.

## v0.1.13

- Show RAM and CPU usage for the WaveletRust daemon and audio bridge only.

## v0.1.12

- Apply EQ switches, sliders and loaded presets automatically and persist settings across daemon restarts.
- Display system RAM and CPU usage in the dashboard header.

