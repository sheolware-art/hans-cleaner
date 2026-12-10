#!/usr/bin/env bash
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$HERE"
BIN=${1:-src-tauri/target/release/hans-cleaner}
OUT=${2:-dist}
[ -x "$BIN" ] || { echo "No built app: $BIN" >&2; exit 1; }
command -v nfpm >/dev/null 2>&1 || { echo "nfpm is required: https://nfpm.goreleaser.com" >&2; exit 1; }
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' src-tauri/Cargo.toml | head -1)
case "$(uname -m)" in
    x86_64) deb=amd64; rpm=x86_64; arch=x86_64; tgz=x86_64 ;;
    aarch64|arm64) deb=arm64; rpm=aarch64; arch=aarch64; tgz=aarch64 ;;
    *) echo "Unsupported machine: $(uname -m)" >&2; exit 1 ;;
esac
mkdir -p "$OUT"
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
install -m755 "$BIN" "$stage/hans-cleaner"
strip "$stage/hans-cleaner" 2>/dev/null || true
pack() {
    sed -e "s|\${PKG_ARCH}|$2|; s|\${PKG_VERSION}|$VERSION|; s|\${PKG_BIN}|$stage/hans-cleaner|" packaging/nfpm.yaml > "$stage/nfpm-$1.yaml"
    nfpm package -f "$stage/nfpm-$1.yaml" -p "$1" -t "$3"
}
pack deb "$deb" "$OUT/hans-cleaner_${VERSION}_${deb}.deb"
pack rpm "$rpm" "$OUT/hans-cleaner-${VERSION}-1.${rpm}.rpm"
pack archlinux "$arch" "$OUT/hans-cleaner-${VERSION}-1-${arch}.pkg.tar.zst"
tdir=$stage/hans-cleaner-$VERSION
mkdir -p "$tdir/icons"
install -m755 "$stage/hans-cleaner" "$tdir/hans-cleaner"
install -m755 install.sh uninstall.sh "$tdir/"
install -m644 src-tauri/polkit/com.sheolware.hans.policy "$tdir/com.sheolware.hans.policy"
install -m644 src-tauri/icons/icon.png src-tauri/icons/*x*.png "$tdir/icons/"
install -m644 LICENSE README.md "$tdir/"
tar -C "$stage" -czf "$OUT/hans-cleaner-${VERSION}-linux-${tgz}.tar.gz" "hans-cleaner-$VERSION"
ls -la "$OUT"
