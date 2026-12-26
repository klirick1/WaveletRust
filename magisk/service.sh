#!/system/bin/sh
MODDIR=${0%/*}
DATA=/data/adb/wavelet-rust
umask 077
mkdir -p "$DATA" || exit 1
chmod 700 "$DATA"
while [ "$(getprop sys.boot_completed)" != "1" ]; do
    sleep 2
done
cd / || exit 1
exec "$MODDIR/bin/wavelet-native-controller" --dashboard "$DATA/wavelet.conf" "$MODDIR/bin/waveletrust-audio-bridge" --safe-start >/dev/null 2>&1
