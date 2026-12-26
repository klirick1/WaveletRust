#!/system/bin/sh
if [ "$ARCH" != "arm64" ]; then
    abort "WaveletRust requires ARM64"
fi
set_perm_recursive "$MODPATH" 0 0 0755 0644
set_perm "$MODPATH/service.sh" 0 0 0755
set_perm_recursive "$MODPATH/bin" 0 0 0755 0755

set_perm "$MODPATH/wait-live.sh" 0 0 0755
set_perm "$MODPATH/apply-live.sh" 0 0 0755
# Run only after the Magisk installer has finished staging the update.
if [ "${BOOTMODE:-false}" = true ] && [ "$(getprop sys.boot_completed)" = 1 ] &&
    [ "$MODPATH" = /data/adb/modules_update/wavelet_rust ] &&
    [ -d /data/adb/modules/wavelet_rust ]; then
    if command -v setsid >/dev/null 2>&1; then
        setsid sh "$MODPATH/wait-live.sh" </dev/null >/data/adb/wavelet-rust-promote.log 2>&1 3>&- 4>&- 5>&- 6>&- 7>&- 8>&- 9>&- &
    else
        nohup sh "$MODPATH/wait-live.sh" </dev/null >/data/adb/wavelet-rust-promote.log 2>&1 3>&- 4>&- 5>&- 6>&- 7>&- 8>&- 9>&- &
    fi
fi
