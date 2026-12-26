import sys
import zipfile
from pathlib import Path

root, dest = map(Path, sys.argv[1:])
src = root / "magisk"
files = {
    "module.prop": (src / "module.prop").read_bytes(),
    "service.sh": (src / "service.sh").read_bytes(),
    "customize.sh": (src / "customize.sh").read_bytes(),
    "skip_mount": b"",
    "wait-live.sh": (src / "wait-live.sh").read_bytes(),
    "apply-live.sh": (src / "apply-live.sh").read_bytes(),
    "META-INF/com/google/android/update-binary": (src / "update-binary").read_bytes(),
    "META-INF/com/google/android/updater-script": b"#MAGISK\n",
    "bin/wavelet-native-controller": (root / "target/aarch64-linux-android/release/wavelet-native-controller").read_bytes(),
    "bin/waveletrust-audio-bridge": (src / "audio-bridge.sh").read_bytes(),
    "bin/equalizer-bridge.jar": (root / "artifacts/equalizer-bridge.jar").read_bytes(),
}
for name in ("bin/wavelet-native-controller",):
    data = files[name]
    if data[:4] != b"\x7fELF" or data[4] != 2 or int.from_bytes(data[18:20], "little") != 183:
        raise SystemExit(f"Not an AArch64 ELF: {name}")
with zipfile.ZipFile(dest, "w", compression=zipfile.ZIP_DEFLATED, compresslevel=9) as archive:
    for name, data in files.items():
        info = zipfile.ZipInfo(name)
        info.create_system = 3
        mode = 0o755 if name.startswith("bin/") or name.endswith(".sh") or name.endswith("update-binary") else 0o644
        info.external_attr = (0o100000 | mode) << 16
        info.compress_type = zipfile.ZIP_DEFLATED
        archive.writestr(info, data)
with zipfile.ZipFile(dest) as archive:
    if archive.testzip() is not None:
        raise SystemExit("ZIP integrity check failed")
print(dest.resolve())
