#!/system/bin/sh
set -eu
SRC=/data/adb/modules_update/wavelet_rust
LIVE=/data/adb/modules/wavelet_rust
DATA=/data/adb/wavelet-rust
NEW=/data/adb/wavelet-rust-module-new
OLD=/data/adb/wavelet-rust-module-backup
mkdir -p "$DATA"
chmod 700 "$DATA"
mkdir "$DATA/promote.lock" 2>/dev/null || exit 1
trap 'rmdir "$DATA/promote.lock" 2>/dev/null || true' EXIT
[ -d "$LIVE" ] && [ ! -e "$LIVE/disable" ] && [ ! -e "$LIVE/remove" ] || exit 1
[ ! -e "$NEW" ] && [ ! -e "$OLD" ] || { echo "Previous backup needs inspection"; exit 1; }
for f in module.prop service.sh bin/wavelet-native-controller bin/waveletrust-audio-bridge bin/equalizer-bridge.jar; do
    [ -s "$SRC/$f" ] || exit 1
done
mkdir "$NEW"
cp -a "$SRC/." "$NEW/"
rm -f "$NEW/update" "$NEW/customize.sh"
chmod 755 "$NEW/service.sh" "$NEW/bin/wavelet-native-controller" "$NEW/bin/waveletrust-audio-bridge"
for f in module.prop service.sh bin/wavelet-native-controller bin/waveletrust-audio-bridge bin/equalizer-bridge.jar; do
    cmp -s "$SRC/$f" "$NEW/$f" || { rm -rf "$NEW"; exit 1; }
done
stop_daemon() {
    for pid in $(pidof wavelet-native-controller 2>/dev/null || true); do
        exe=$(readlink "/proc/$pid/exe" || true)
        case "$exe" in */wavelet-native-controller|*/wavelet-native-controller\ \(deleted\)) kill "$pid" 2>/dev/null || true;; esac
    done
    for n in $(seq 1 10); do
        [ -z "$(pidof wavelet-native-controller 2>/dev/null || true)" ] && return 0
        sleep 1
    done
    return 1
}
start_daemon() {
    (cd / || exit 1; exec nohup "$LIVE/bin/wavelet-native-controller" --dashboard "$DATA/wavelet.conf" "$LIVE/bin/waveletrust-audio-bridge" --safe-start) </dev/null >/dev/null 2>&1 &
    pid=$!
    sleep 2
    kill -0 "$pid" 2>/dev/null && cmp -s "/proc/$pid/exe" "$LIVE/bin/wavelet-native-controller"
}
if ! stop_daemon; then rm -rf "$NEW"; echo "Daemon did not stop"; exit 1; fi
if ! mv "$LIVE" "$OLD"; then rm -rf "$NEW"; start_daemon || true; exit 1; fi
if ! mv "$NEW" "$LIVE"; then mv "$OLD" "$LIVE"; start_daemon || true; exit 1; fi
if ! start_daemon; then
    stop_daemon || { echo "New daemon still running; manual recovery required"; exit 1; }
    mv "$LIVE" "$NEW"
    mv "$OLD" "$LIVE"
    start_daemon || true
    rm -rf "$NEW"
    echo "Activation failed; previous module restored"
    exit 1
fi
if cmp -s "$SRC/module.prop" "$LIVE/module.prop" && cmp -s "$SRC/bin/wavelet-native-controller" "$LIVE/bin/wavelet-native-controller"; then
    rm -f "$LIVE/update"
    rm -rf "$SRC"
fi
rm -rf "$OLD"
echo "Update activated"
