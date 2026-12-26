#!/system/bin/sh
DIR=${0%/*}
unset ANDROID_SOCKET_usap_pool_primary ANDROID_SOCKET_zygote
export CLASSPATH="$DIR/equalizer-bridge.jar"
exec /system/bin/app_process /system/bin org.waveletrust.EqualizerBridge "$@"
