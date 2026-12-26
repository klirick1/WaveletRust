#!/system/bin/sh
STAGED=/data/adb/modules_update/wavelet_rust
LIVE=/data/adb/modules/wavelet_rust
for n in $(seq 1 30); do
    if [ ! -e "$STAGED/customize.sh" ] && [ -e "$LIVE/update" ] &&
        cmp -s "$STAGED/module.prop" "$LIVE/module.prop"; then
        exec sh "$STAGED/apply-live.sh"
    fi
    sleep 1
done
echo "Staging incomplete; reboot required"
