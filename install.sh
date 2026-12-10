#!/usr/bin/env bash
set -euo pipefail

APP_NAME=hans-cleaner
APP_ID=com.sheolware.hans
LEGACY_ID=dev.centaurs.hans
TITLE="Hans Cleaner"
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
SELF="$(readlink -f "${BASH_SOURCE[0]}")"

mode=system
build=1
from=""
system_part=0
while [ $# -gt 0 ]; do
    case "$1" in
        --user) mode=user ;;
        --no-build) build=0 ;;
        --from) shift; from="${1:-}"; build=0 ;;
        --system-part) system_part=1 ;;
        -h|--help) sed -n '2,9p' "$0" | sed 's/^# \{0,1\}//'; exit 0 ;;
        *) echo "Unknown option: $1 (see --help)" >&2; exit 2 ;;
    esac
    shift
done
if [ -z "$from" ] && [ ! -f "$HERE/package.json" ] && [ -x "$HERE/$APP_NAME" ]; then
    from=$HERE
    build=0
fi

gui=0
if [ -n "$from" ] && [ "$system_part" = 0 ] && [ ! -t 0 ] && { [ -n "${DISPLAY:-}" ] || [ -n "${WAYLAND_DISPLAY:-}" ]; }; then
    gui=1
fi

message() {
    if [ "$gui" = 0 ]; then
        if [ "$1" = error ]; then echo "Error: $2" >&2; else echo "$2"; fi
    elif command -v kdialog >/dev/null 2>&1; then
        if [ "$1" = error ]; then kdialog --title "$TITLE" --error "$2"; else kdialog --title "$TITLE" --msgbox "$2"; fi
    elif command -v zenity >/dev/null 2>&1; then
        zenity "--$1" --title "$TITLE" --width 360 --text "$2"
    elif command -v notify-send >/dev/null 2>&1; then
        notify-send -a "$TITLE" "$TITLE" "$2"
    fi
}

confirm() {
    if command -v kdialog >/dev/null 2>&1; then
        kdialog --title "$TITLE" --yesno "$1" --yes-label "Install" --no-label "Cancel"
    elif command -v zenity >/dev/null 2>&1; then
        zenity --question --title "$TITLE" --width 360 --text "$1" --ok-label "Install" --cancel-label "Cancel"
    else
        return 0
    fi
}

alert() {
    printf '\a'
    if command -v notify-send >/dev/null 2>&1 && { [ -n "${DISPLAY:-}" ] || [ -n "${WAYLAND_DISPLAY:-}" ]; }; then
        notify-send -a "$TITLE" -i "${2:-dialog-information}" "$TITLE" "$1" 2>/dev/null || true
    fi
}

fail() {
    [ "$gui" = 1 ] || alert "$*" dialog-error
    message error "$*"
    exit 1
}

keepalive=""
stop_keepalive() {
    [ -n "$keepalive" ] || return 0
    pkill -P "$keepalive" 2>/dev/null || true
    kill "$keepalive" 2>/dev/null || true
    keepalive=""
}
trap stop_keepalive EXIT

need_sudo() {
    [ -n "$SUDO" ] || return 0
    if ! sudo -n true 2>/dev/null; then
        alert "The installer is waiting for your administrator password." dialog-password
        echo "==> Asking for your administrator password. It will not be asked again during this install."
        sudo -v || fail "No password entered; $TITLE was not installed and nothing was changed. Run the script again to retry."
    fi
    ( while sleep 50; do sudo -n true 2>/dev/null || exit 0; done ) &
    keepalive=$!
}

deps_stale() {
    [ ! -f node_modules/.package-lock.json ] || [ package-lock.json -nt node_modules/.package-lock.json ]
}

root_owned_chain() {
    local p owner perm
    p=$(readlink -f "$1") || return 1
    while :; do
        owner=$(stat -c %u "$p") || return 1
        perm=$(stat -c %a "$p") || return 1
        [ "$owner" = 0 ] || return 1
        [ $((8#$perm & 8#022)) = 0 ] || return 1
        [ "$p" = / ] && return 0
        p=$(dirname "$p")
    done
}

if [ -z "$from" ] && [ ! -t 0 ] && [ -z "${HANS_IN_TERMINAL:-}" ] && { [ -n "${DISPLAY:-}" ] || [ -n "${WAYLAND_DISPLAY:-}" ]; }; then
    export HANS_IN_TERMINAL=1
    run='"$0" "$@"; status=$?; echo; read -r -p "Press Enter to close... " _; exit $status'
    for term in konsole gnome-terminal kgx xfce4-terminal mate-terminal tilix kitty alacritty foot xterm; do
        command -v "$term" >/dev/null 2>&1 || continue
        case "$term" in
            gnome-terminal|kgx|tilix) exec "$term" -- bash -c "$run" "$SELF" "$@" ;;
            xfce4-terminal|mate-terminal) exec "$term" -x bash -c "$run" "$SELF" "$@" ;;
            kitty|foot) exec "$term" bash -c "$run" "$SELF" "$@" ;;
            *) exec "$term" -e bash -c "$run" "$SELF" "$@" ;;
        esac
    done
    gui=1
    fail "No terminal found. To install, run this in a terminal: $SELF"
fi

[ "$(uname -s)" = Linux ] || fail "This app is for Linux only."

if [ "$mode" = system ]; then
    APP_DIR=/opt/$APP_NAME
    BIN_DIR=/usr/local/bin
    SHARE_DIR=/usr/local/share
    if [ "$(id -u)" -eq 0 ]; then SUDO=""; else SUDO="sudo"; fi
else
    [ "$(id -u)" -ne 0 ] || fail "Run the --user install as your own user, not as root."
    APP_DIR=$HOME/.local/lib/$APP_NAME
    BIN_DIR=$HOME/.local/bin
    SHARE_DIR=${XDG_DATA_HOME:-$HOME/.local/share}
    SUDO=""
fi

if [ -n "$from" ]; then
    SRC=$(readlink -f "$from")
    BINARY=$SRC/$APP_NAME
    ICONS=$SRC/icons
    POLICY=$SRC/$APP_ID.policy
    UNINSTALL=$SRC/uninstall.sh
else
    BINARY=$HERE/src-tauri/target/release/$APP_NAME
    ICONS=$HERE/src-tauri/icons
    POLICY=$HERE/src-tauri/polkit/$APP_ID.policy
    UNINSTALL=$HERE/uninstall.sh
    [ -f "$HERE/package.json" ] || fail "Source folder not found: $HERE"
fi
if [ "$gui" = 0 ] && [ "$system_part" = 0 ]; then
    need_sudo
fi
if [ "$build" = 1 ]; then
    [ "$(id -u)" -ne 0 ] || fail "Do not build as root. Run the script without sudo; the password is asked when needed."
    [ -f "$HOME/.cargo/env" ] && ! command -v cargo >/dev/null 2>&1 && . "$HOME/.cargo/env"
    command -v npm >/dev/null 2>&1 || fail "Building needs Node.js 20+ and npm."
    command -v cargo >/dev/null 2>&1 || fail "Building needs Rust (cargo): https://rustup.rs"
    if command -v pkg-config >/dev/null 2>&1 && ! pkg-config --exists webkit2gtk-4.1; then
        fail "The webkit2gtk-4.1 development package is missing (Arch: webkit2gtk-4.1, Debian/Ubuntu: libwebkit2gtk-4.1-dev, Fedora: webkit2gtk4.1-devel)."
    fi
    echo "==> Building the app (the first build can take a few minutes)..."
    (
        cd "$HERE"
        if deps_stale; then npm ci; fi
        npm run build
    )
fi
[ -x "$BINARY" ] || fail "App to install not found: $BINARY"

if [ "$system_part" = 0 ] && command -v ldd >/dev/null 2>&1; then
    missing=$(ldd "$BINARY" 2>/dev/null | awk '/not found/ { print $1 }' | tr '\n' ' ')
    if [ -n "$missing" ]; then
        fail "Libraries the app needs are missing: $missing

Install this package first:
  Arch/CachyOS/Manjaro: sudo pacman -S webkit2gtk-4.1
  Debian/Ubuntu/Mint: sudo apt install libwebkit2gtk-4.1-0
  Fedora: sudo dnf install webkit2gtk4.1
  openSUSE: sudo zypper install libwebkit2gtk-4_1-0"
    fi
    if ldd "$BINARY" 2>&1 | grep -q "GLIBC_.*not found"; then
        fail "The glibc of this system is too old for this build. Use a newer distribution or build from source."
    fi
fi

install_files() {
    echo "==> Kuruluyor: $APP_DIR"
    $SUDO rm -rf "$APP_DIR"
    $SUDO rm -f "$SHARE_DIR/applications/$LEGACY_ID.desktop" "$SHARE_DIR"/icons/hicolor/*/apps/"$LEGACY_ID".png
    [ "$mode" != system ] || $SUDO rm -f "/usr/share/polkit-1/actions/$LEGACY_ID.policy"
    $SUDO install -d -m755 "$APP_DIR"
    $SUDO mkdir -p "$BIN_DIR"
    $SUDO install -m755 "$BINARY" "$APP_DIR/$APP_NAME"
    $SUDO install -m755 "$UNINSTALL" "$APP_DIR/uninstall.sh"
    $SUDO install -m644 "$ICONS/icon.png" "$APP_DIR/icon.png"
    $SUDO ln -sfn "$APP_DIR/$APP_NAME" "$BIN_DIR/$APP_NAME"

    local icon size
    for icon in "$ICONS"/*x*.png; do
        [ -f "$icon" ] || continue
        size=$(basename "$icon" .png)
        $SUDO install -Dm644 "$icon" "$SHARE_DIR/icons/hicolor/$size/apps/$APP_ID.png"
    done

    if [ "$mode" = system ]; then
        local policy
        policy=$(mktemp)
        sed "s|/usr/bin/hans-cleaner|$APP_DIR/$APP_NAME|" "$POLICY" > "$policy"
        $SUDO install -Dm644 "$policy" "/usr/share/polkit-1/actions/$APP_ID.policy"
        rm -f "$policy"
        root_owned_chain "$APP_DIR/$APP_NAME" || echo "Warning: $APP_DIR is not owned by root or is writable by others; system cleaning stays off." >&2
    fi

    local desktop
    desktop=$(mktemp)
    cat > "$desktop" <<EOF
[Desktop Entry]
Type=Application
Name=Hans Cleaner
GenericName=System Cleaner
GenericName[tr]=Sistem Temizleyici
Comment=Free up disk space on Linux safely
Comment[tr]=Linux'ta disk alanını güvenle boşaltın
Exec="$APP_DIR/$APP_NAME"
Icon=$APP_DIR/icon.png
Terminal=false
Categories=System;Filesystem;
Keywords=clean;cleaner;cache;junk;disk;space;trash;logs;
StartupWMClass=$APP_NAME
StartupNotify=true
Actions=uninstall;

[Desktop Action uninstall]
Name=Uninstall
Name[tr]=Kaldır
Icon=edit-delete
Exec="$APP_DIR/uninstall.sh" --gui
EOF
    $SUDO install -Dm644 "$desktop" "$SHARE_DIR/applications/$APP_ID.desktop"
    rm -f "$desktop"

    if command -v update-desktop-database >/dev/null 2>&1; then
        $SUDO update-desktop-database -q "$SHARE_DIR/applications" || true
    fi
    if [ -d "$SHARE_DIR/icons/hicolor" ]; then
        $SUDO touch "$SHARE_DIR/icons/hicolor"
        if command -v gtk-update-icon-cache >/dev/null 2>&1 && [ -f "$SHARE_DIR/icons/hicolor/icon-theme.cache" ]; then
            $SUDO gtk-update-icon-cache -q -t -f "$SHARE_DIR/icons/hicolor" || true
        fi
    fi
}

install_shortcut() {
    [ "$(id -u)" -ne 0 ] || return 0
    local desk
    desk=$(xdg-user-dir DESKTOP 2>/dev/null || true)
    if [ -n "$desk" ] && [ "$desk" != "$HOME" ] && [ -d "$desk" ]; then
        rm -f "$desk/$APP_ID.desktop" "$desk/$LEGACY_ID.desktop"
        install -m755 "$SHARE_DIR/applications/$APP_ID.desktop" "$desk/$APP_ID.desktop"
        if command -v gio >/dev/null 2>&1; then gio set "$desk/$APP_ID.desktop" metadata::trusted true 2>/dev/null || true; fi
    fi
}

if [ "$system_part" = 1 ]; then
    [ "$(id -u)" -eq 0 ] || fail "--system-part only runs as administrator."
    install_files >/dev/null
    exit 0
fi

if [ "$gui" = 1 ]; then
    if [ "$mode" = system ]; then
        ask="Install $TITLE on this computer?

Your administrator password will be asked once."
    else
        ask="Install $TITLE for your user only?

This install cannot clean system areas."
    fi
    confirm "$ask" || exit 0
    if [ "$mode" = system ] && [ "$(id -u)" -ne 0 ]; then
        command -v pkexec >/dev/null 2>&1 || fail "pkexec not found. Run this in a terminal: $SELF --from $SRC"
        status=0
        pkexec "$(command -v bash)" "$SELF" --from "$SRC" --system-part || status=$?
        case "$status" in
            0) ;;
            126|127) fail "Administrator permission was not given; $TITLE was not installed." ;;
            *) fail "Something went wrong during the install." ;;
        esac
    else
        install_files >/dev/null
    fi
    install_shortcut
    message info "$TITLE is installed.

Open it from the application menu or the desktop icon.
To remove it, right-click the icon and choose \"Uninstall\"."
    exit 0
fi

install_files
install_shortcut
stop_keepalive
alert "$TITLE is installed. Open it from the application menu or the desktop."

echo
echo "Install complete."
echo "  To start: \"Hans Cleaner\" in the application menu or on the desktop, or $APP_NAME in a terminal"
echo "  To remove: right-click the icon and choose \"Uninstall\", or run $APP_DIR/uninstall.sh"
if [ "$mode" = user ]; then
    echo "  Note: a --user install cleans only your own home folder. For security, root access for system caches,"
    echo "       logs and packages is off; run the script without --user for those."
    case ":$PATH:" in
        *":$BIN_DIR:"*) ;;
        *) echo "  Note: $BIN_DIR is not in your PATH; use the full path to start it from a terminal." ;;
    esac
fi
