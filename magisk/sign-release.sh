#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
key="${WAVELET_SIGNING_KEY:-$root/.release-keys/release.pem}"
test -f "$key" || { echo "Signing key missing" >&2; exit 1; }
cmp -s <(openssl pkey -in "$key" -pubout -outform DER) "$root/src/release-public-key.der" || { echo "Signing key mismatch" >&2; exit 1; }
version="$(sed -n 's/^version=//p' "$root/magisk/module.prop")"
[[ "$version" =~ ^v[0-9]+\.[0-9]+\.[0-9]+$ ]]
cd "$root/releases"
sha256sum "WaveletRust-magisk-$version.zip" > SHA256SUMS.txt
openssl pkeyutl -sign -rawin -inkey "$key" -in SHA256SUMS.txt -out SHA256SUMS.txt.sig
