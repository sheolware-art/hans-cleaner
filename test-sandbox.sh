#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")/src-tauri"
command -v bwrap >/dev/null 2>&1 || { echo "bubblewrap (bwrap) is required" >&2; exit 1; }
[ -f "$HOME/.cargo/env" ] && ! command -v cargo >/dev/null 2>&1 && . "$HOME/.cargo/env"
bin=$(cargo test --offline --no-run 2>&1 | sed -n 's/.*Executable unittests src\/lib.rs (\(.*\))/\1/p' | tail -1)
[ -n "$bin" ] && [ -x "$bin" ] || { echo "test binary not found" >&2; exit 1; }
bin=$(readlink -f "$bin")
run() {
    bwrap \
    --ro-bind / / \
    --dev /dev \
    --proc /proc \
    --tmpfs /tmp \
    --tmpfs /run \
    --tmpfs /var/cache/pacman/pkg \
    --tmpfs /opt \
    --tmpfs /usr/local/bin \
    --tmpfs /usr/local/share \
    --unshare-all \
    --die-with-parent \
    --setenv HOME /run/hans-sandbox/home \
    --setenv HANS_SANDBOX 1 \
    --setenv XDG_DATA_HOME /run/hans-sandbox/home/.local/share \
    --setenv XDG_CACHE_HOME /run/hans-sandbox/home/.cache \
    --setenv XDG_CONFIG_HOME /run/hans-sandbox/home/.config \
    "$@"
}
run "$bin" --ignored --test-threads=1 sandbox_tests "$@"
run --unshare-user --uid 0 --gid 0 --tmpfs /var "$bin" --ignored --exact core::sandbox_tests::system_leftover_removal_as_root_keeps_a_backup core::sandbox_tests::bleachbit_system_paths_run_as_root
