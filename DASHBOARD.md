# WaveletRust dashboard

Open `http://127.0.0.1:8766` on the phone. The daemon also accepts private
LAN clients on port 8766. LAN clients can change EQ and presets, so use a
trusted network. Update installation is restricted to loopback.

## Controls

- The header shows EQ state, session, and WaveletRust RAM and CPU usage.
  It becomes compact while scrolling.
- Drag a slider knob to change gain. Changes apply and persist automatically.
- The preset selector groups built-in and saved presets. Selecting one applies
  it immediately. Enter a name to save or replace a preset. Rename and Delete
  require a selected saved preset.
- Check for update compares the installed version with GitHub. Install update
  verifies the release signature and checksum before Magisk installation.
  The dashboard refreshes when the target version is active.

Session detection currently targets Spotify. An active status indicates bridge
attachment, and audible response still depends on the ROM and output route.

## Device profiles

Create a saved preset, then select it under Device profiles while Bluetooth
audio is connected. Save assignment to restore its EQ bands when the route
returns. Preamp and balance remain global. Route detection uses the Android
route name, so identically named devices cannot be distinguished. Automatic
switching is checked every ten seconds and needs validation on the phone.
