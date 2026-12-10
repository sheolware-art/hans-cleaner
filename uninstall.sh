#!/usr/bin/env bash
set -Eeuo pipefail

APP_NAME=hans-cleaner
APP_ID=com.sheolware.hans
LEGACY_ID=dev.centaurs.hans
SELF=$(readlink -f "${BASH_SOURCE[0]}")
SYSTEM_DIR=/opt/$APP_NAME
USER_DIR=$HOME/.local/lib/$APP_NAME
USER_SHARE=${XDG_DATA_HOME:-$HOME/.local/share}
TITLE="Hans Cleaner"

gui=0
[ "${1:-}" != --gui ] || gui=1

message() {
    if [ "$gui" = 0 ]; then
        if [ "$1" = error ]; then echo "Error: $2" >&2; else echo "$2"; fi
    elif command -v kdialog >/dev/null 2>&1; then
        if [ "$1" = error ]; then kdialog --title "$TITLE" --error "$2"; else kdialog --title "$TITLE" --msgbox "$2"; fi
    elif command -v zenity >/dev/null 2>&1; then
        zenity "--$1" --title "$TITLE" --text "$2"
    elif command -v notify-send >/dev/null 2>&1; then
        notify-send -a "$TITLE" "$TITLE" "$2"
    fi
}

confirm() {
    [ "$gui" = 1 ] || return 0
    if command -v kdialog >/dev/null 2>&1; then
        kdialog --title "$TITLE" --warningyesno "$1" --yes-label "Uninstall" --no-label "Cancel"
    elif command -v zenity >/dev/null 2>&1; then
        zenity --question --title "$TITLE" --text "$1" --ok-label "Uninstall" --cancel-label "Cancel"
    else
        message error "Could not open the confirmation window. Remove it from a terminal: $SELF"
        return 1
    fi
}

[ "$gui" = 0 ] || trap 'message error "Something went wrong while uninstalling."' ERR

remove_install() {
    local app_dir=$1 bin_dir=$2 share_dir=$3 SUDO=$4

    echo "==> Removing: $app_dir"
    [ -z "$SUDO" ] || echo "    (the sudo password may be asked to remove system folders)"
    if [ -L "$bin_dir/$APP_NAME" ] && [ "$(readlink "$bin_dir/$APP_NAME")" = "$app_dir/$APP_NAME" ]; then
        $SUDO rm -f "$bin_dir/$APP_NAME"
    fi
    local id
    for id in "$APP_ID" "$LEGACY_ID"; do
        $SUDO rm -f "$share_dir/applications/$id.desktop"
        $SUDO rm -f "$share_dir"/icons/hicolor/*/apps/"$id".png
        if [ "$app_dir" = "$SYSTEM_DIR" ] && grep -qs "$SYSTEM_DIR/" "/usr/share/polkit-1/actions/$id.policy"; then
            $SUDO rm -f "/usr/share/polkit-1/actions/$id.policy"
        fi
    done
    $SUDO rm -rf "$app_dir"

    if command -v update-desktop-database >/dev/null 2>&1 && [ -d "$share_dir/applications" ]; then
        $SUDO update-desktop-database -q "$share_dir/applications" || true
    fi
    if [ -d "$share_dir/icons/hicolor" ]; then
        $SUDO touch "$share_dir/icons/hicolor"
        if command -v gtk-update-icon-cache >/dev/null 2>&1 && [ -f "$share_dir/icons/hicolor/icon-theme.cache" ]; then
            $SUDO gtk-update-icon-cache -q -t -f "$share_dir/icons/hicolor" || true
        fi
    fi
}

remove_shortcut() {
    local desk id
    desk=$(xdg-user-dir DESKTOP 2>/dev/null || true)
    [ -n "$desk" ] || return 0
    for id in "$APP_ID" "$LEGACY_ID"; do
        if [ -f "$desk/$id.desktop" ] && grep -q -e "$SYSTEM_DIR/" -e "$USER_DIR/" "$desk/$id.desktop"; then
            rm -f "$desk/$id.desktop"
        fi
    done
}

system_installed() {
    [ -e "$SYSTEM_DIR" ] || [ -e "/usr/local/share/applications/$APP_ID.desktop" ] || [ -e "/usr/local/share/applications/$LEGACY_ID.desktop" ]
}
user_installed() {
    [ "$(id -u)" -ne 0 ] && { [ -e "$USER_DIR" ] || [ -e "$USER_SHARE/applications/$APP_ID.desktop" ]; }
}

if ! system_installed && ! user_installed; then
    message info "No $TITLE install found."
    exit 0
fi

confirm "Remove $TITLE from this computer?

The app is closed if it is open. Your settings are kept." || exit 0

if [ "$(id -u)" -ne 0 ]; then
    pkill -x "$APP_NAME" 2>/dev/null || true
fi

if system_installed; then
    if [ "$(id -u)" -eq 0 ]; then
        remove_install "$SYSTEM_DIR" /usr/local/bin /usr/local/share ""
    elif [ "$gui" = 1 ]; then
        status=0
        pkexec "$SELF" || status=$?
        if [ "$status" = 126 ] || [ "$status" = 127 ]; then
            message error "Administrator permission was not given; $TITLE was not removed."
            exit 1
        elif [ "$status" != 0 ]; then
            message error "Something went wrong while uninstalling."
            exit 1
        fi
    else
        remove_install "$SYSTEM_DIR" /usr/local/bin /usr/local/share sudo
    fi
fi
if user_installed; then
    remove_install "$USER_DIR" "$HOME/.local/bin" "$USER_SHARE" ""
fi
if [ "$(id -u)" -ne 0 ]; then
    remove_shortcut
fi

message info "$TITLE was removed."
