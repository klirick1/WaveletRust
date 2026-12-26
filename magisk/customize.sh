#!/system/bin/sh
if [ "$ARCH" != "arm64" ]; then
    abort "WaveletRust requires ARM64"
fi
set_perm_recursive "$MODPATH" 0 0 0755 0644
set_perm "$MODPATH/service.sh" 0 0 0755
set_perm_recursive "$MODPATH/bin" 0 0 0755 0755
