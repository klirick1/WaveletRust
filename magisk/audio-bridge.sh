#!/system/bin/sh
DIR=${0%/*}
export CLASSPATH="$DIR/equalizer-bridge.jar"
exec /system/bin/app_process /system/bin org.waveletrust.EqualizerBridge "$@"
