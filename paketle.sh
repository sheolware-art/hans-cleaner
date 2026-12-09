#!/usr/bin/env bash
set -euo pipefail

APP_NAME=hans-cleaner
APP_ID=com.sheolware.hans
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
OUT=$HERE/dist/install.sh

build=1
[ "${1:-}" != --no-build ] || build=0

if [ "$build" = 1 ]; then
    [ -f "$HOME/.cargo/env" ] && ! command -v cargo >/dev/null 2>&1 && . "$HOME/.cargo/env"
    (
        cd "$HERE"
        if [ ! -f node_modules/.package-lock.json ] || [ package-lock.json -nt node_modules/.package-lock.json ]; then npm ci; fi
        npm run build
    )
fi

BIN=$HERE/src-tauri/target/release/$APP_NAME
[ -x "$BIN" ] || { echo "No built app: $BIN" >&2; exit 1; }

stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
mkdir -p "$stage/icons"
install -m755 "$BIN" "$stage/$APP_NAME"
strip "$stage/$APP_NAME" 2>/dev/null || true
install -m755 "$HERE/install.sh" "$stage/install.sh"
install -m755 "$HERE/uninstall.sh" "$stage/uninstall.sh"
install -m644 "$HERE/src-tauri/polkit/$APP_ID.policy" "$stage/$APP_ID.policy"
install -m644 "$HERE/src-tauri/icons/icon.png" "$stage/icons/icon.png"
for icon in "$HERE"/src-tauri/icons/*x*.png; do
    install -m644 "$icon" "$stage/icons/$(basename "$icon")"
done

mkdir -p "$HERE/dist"
{
    cat <<'HEADER'
#!/usr/bin/env bash
set -euo pipefail
tmp=$(mktemp -d "${TMPDIR:-/tmp}/hans-cleaner.XXXXXX")
trap 'rm -rf "$tmp"' EXIT
line=$(awk '/^__HANS_CLEANER_PAYLOAD__$/ { print NR + 1; exit }' "$0")
tail -n +"$line" "$0" | tar -xz -C "$tmp"
status=0
bash "$tmp/install.sh" --from "$tmp" "$@" || status=$?
exit "$status"
__HANS_CLEANER_PAYLOAD__
HEADER
    tar -C "$stage" -czf - .
} > "$OUT"
chmod 755 "$OUT"

echo "Ready: $OUT ($(du -h "$OUT" | cut -f1))"
