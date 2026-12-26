#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
: "${ANDROID_JAR:?Set ANDROID_JAR to an Android 33+ android.jar}"
: "${D8:?Set D8 to the Android SDK d8 executable}"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp/classes" "$tmp/dex" "$root/artifacts"
javac -source 8 -target 8 -bootclasspath "$ANDROID_JAR" -d "$tmp/classes" "$root/java/EqualizerBridge.java"
"$D8" --lib "$ANDROID_JAR" --min-api 33 --output "$tmp/dex" "$tmp/classes/org/waveletrust/EqualizerBridge.class"
(cd "$tmp/dex" && zip -q "$root/artifacts/equalizer-bridge.jar" classes.dex)
