#!/usr/bin/env bash
set -euo pipefail

root="$(cd "${1:?Usage: package.sh PROJECT_ROOT OUTPUT_ZIP}" && pwd)"
dest="${2:?Usage: package.sh PROJECT_ROOT OUTPUT_ZIP}"
mkdir -p "$(dirname "$dest")"
dest="$(cd "$(dirname "$dest")" && pwd)/$(basename "$dest")"
src="$root/magisk"
controller="$root/target/aarch64-linux-android/release/wavelet-native-controller"

if [[ "$(od -An -tx1 -N5 "$controller" | tr -d ' \n')" != 7f454c4602 ||
      "$(od -An -tx1 -j18 -N2 "$controller" | tr -d ' \n')" != b700 ]]; then
    echo "Not an AArch64 ELF: $controller" >&2
    exit 1
fi

stage="$(mktemp -d)"
archive_dir="$(mktemp -d "${dest}.XXXXXX")"
archive="$archive_dir/module.zip"
trap 'rm -rf "$stage" "$archive_dir"' EXIT
mkdir -p "$stage/bin" "$stage/META-INF/com/google/android"
install -m 644 "$src/module.prop" "$stage/module.prop"
for name in service.sh customize.sh wait-live.sh apply-live.sh; do
    install -m 755 "$src/$name" "$stage/$name"
done
touch "$stage/skip_mount"
install -m 755 "$src/update-binary" "$stage/META-INF/com/google/android/update-binary"
printf '#MAGISK\n' > "$stage/META-INF/com/google/android/updater-script"
install -m 755 "$controller" "$stage/bin/wavelet-native-controller"
install -m 755 "$src/audio-bridge.sh" "$stage/bin/waveletrust-audio-bridge"
install -m 755 "$root/artifacts/equalizer-bridge.jar" "$stage/bin/equalizer-bridge.jar"
(cd "$stage" && zip -q -r -9 "$archive" .)
unzip -tq "$archive"
mv -f "$archive" "$dest"
printf '%s\n' "$dest"
