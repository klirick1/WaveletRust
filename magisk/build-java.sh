#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
build="$(cd "$root/../.build" && pwd)"
export JAVA_HOME="${JAVA_HOME:-$build/jdk-21.0.13.1+2}"
export PATH="$JAVA_HOME/bin:$PATH"
android="${ANDROID_JAR:-$build/sdk/android-33-ext5/android.jar}"
d8="${D8:-$build/sdk/android-15/d8}"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp/classes" "$tmp/dex" "$root/artifacts"
javac -source 8 -target 8 -bootclasspath "$android" -d "$tmp/classes" "$root/java/EqualizerBridge.java"
"$d8" --lib "$android" --min-api 33 --output "$tmp/dex" "$tmp/classes/org/waveletrust/EqualizerBridge.class"
(cd "$tmp/dex" && zip -q "$tmp/bridge.jar" classes.dex)
install -m 644 "$tmp/bridge.jar" "$root/artifacts/equalizer-bridge.jar"
