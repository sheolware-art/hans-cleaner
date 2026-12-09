# Architecture

This document is for contributors. It describes how Hans Cleaner is put together and which rules
must hold when the code changes. For users, see the [README](../README.md).

## Overview

```
┌──────────────────────────────┐        ┌───────────────────────────────┐
│ Frontend (WebKitGTK)         │ invoke │ Rust backend (user)           │
│ src/index.html, main.js,     │ ─────► │ src-tauri/src/commands.rs     │
│ i18n.js, styles.css          │ ◄───── │ src-tauri/src/core/*          │
└──────────────────────────────┘        └──────────────┬────────────────┘
                                                       │ JSON lines over stdin/stdout
                                                       ▼
                                        ┌───────────────────────────────┐
                                        │ Root helper (pkexec)          │
                                        │ hans-cleaner --elevated-helper│
                                        └───────────────────────────────┘
```

- The frontend never touches files. It only calls Tauri commands and renders the results.
- Home folder work always runs as the logged-in user.
- `hans-cleaner --cli …` runs without a window. As a user it covers the home folder, with sudo the
  system items. `clean`, `shred` and `wipe-free-space` ask first unless `--yes` is given, and
  without a terminal they refuse. Exit codes: 0 done, 1 refused or wrong usage, 2 partly done.
- System work runs in the root helper, started on demand through `pkexec` and stopped with
  **LOCK** or when the app exits. `commands.rs` merges the results of both sides.

## Tauri commands

| Command | Returns |
|---------|---------|
| `get_system_info()` | `{ is_root, elevated, can_elevate, package_manager, has_snap, has_flatpak, has_containers, version, locale, absent, custom }` |
| `get_disk_usage(path?)` | `{ total, free, used }` |
| `scan_items(ids, exclude, keepLocales)` | `[{ id, bytes, files, error }]` |
| `clean_items(ids, dryRun, protectSystem, backup, exclude, keepLocales, overwrite)` | `[{ id, bytes, files, error, failed, failure, paths }]` |
| `run_tool(id, paths?)` | `{ output, stats[3], items[{ path, size, group }] }` |
| `trash_files(paths)` | `{ moved[], bytes, errors[] }` |
| `list_backups()` | `[{ name, created, bytes, scope: user \| system }]` |
| `restore_backup(name, scope)` | number of restored files; existing files are never overwritten |
| `request_privileges()` | `true`, or an error code: `cancelled`, `not-authorized`, `no-agent`, `pkexec-missing` |
| `drop_privileges()` | stops the helper; fails with `running-as-root` if the whole app runs as root |
| `reload_custom_cleaners()` | `{ folder, files, items[{ id, cleaner, title, subtitle, warning, path }], issues[{ file, message }] }` |
| `open_custom_folder()` | creates the custom cleaner folder with `example.xml.sample` and opens it |
| `take_pending_shred()` | paths passed with `--shred` when the app was started from the file manager |
| `file_manager_status()` | `{ installed, managers[], available[] }` |
| `set_file_manager_integration(enable, label)` | adds or removes the menu entries; returns the new status |
| `cancel_tool(run)` | asks a running Shred Folder or Wipe Free Space to stop after the current file or chunk |

Events:

- `privileges-lost` is emitted when the helper dies unexpectedly.
- `shred-request` `[paths]` is emitted when the file manager opens a second instance with
  `--shred`; the running window shows the Secure Delete confirmation.
- `tool-progress` `{ id, percent }` is emitted while Secure Delete, Shred Folder and Wipe Free
  Space run.

`absent` lists items whose app or folder does not exist on this computer. The frontend hides them.

## Error codes

Rust returns one of these codes. The frontend maps each to a label and a colour in
`ERROR_LABELS` (`main.js`).

`denied` `immutable` `readonly` `busy` `missing` `unsupported` `notimpl` `protected`
`nobackup` `nogroup` `stopped` `appopen`

`appopen` means the browser that owns a profile is running, so the profile was skipped.

## Backend modules (`src-tauri/src/core`)

| Module | Responsibility |
|--------|----------------|
| `guard.rs` | Allow list of deletable locations and the protected system paths |
| `targets.rs` | Which paths, filters or system commands belong to each item id |
| `scanner.rs` | Walks targets and counts eligible files and bytes |
| `cleaner.rs` | Deletes or backs up eligible files, restores backups, prunes old backups |
| `safefs.rs` | Race-safe unlink, move and restore |
| `system.rs` | Package managers, journal, Snap, Flatpak, containers, CUPS |
| `custom.rs` | Custom, built-in and BleachBit cleaners: loads and validates CleanerML-style XML (`~/.config/hans-cleaner/cleaners`, `src-tauri/cleaners`, BleachBit folders), INI / JSON / SQLite edits, truncate |
| `cli.rs` | Command line mode: `hans-cleaner --cli list / preview / clean / shred / wipe-free-space / help` |
| `leftovers.rs` | Leftover App Folders: lists folders in `~/.config`, `~/.local/share` and `~/.local/state` whose program is no longer installed |
| `search.rs` | Runs Duplicate Files, Large File Analyzer and Leftover App Folders in a child process (`--hans-search-tool`) so that stopping kills it at once |
| `integration.rs` | "Shred with Hans Cleaner" in the file manager menu and the `--shred` argument |
| `browsers.rs` | Browser profiles: history, cookies, sessions, form history, passwords, SQLite vacuum |
| `tools.rs` | TRIM, duplicate finder, large files, snapd removal, shred, shred folder, wipe free space |
| `trash.rs` | freedesktop.org Trash specification |
| `helper.rs` | Root helper process and its JSON protocol |

## Deletion rules

These rules keep the cleaner safe. Do not weaken them.

1. **Symlinks are never followed.** A link is removed, never its target. Walks never cross into
   another file system (`same_file_system`).
2. **Every delete passes `guard.rs`.** A path that is not on the allow list is reported as
   `protected` and left alone. "Protect System Files" is enforced in Rust, not in the UI.
3. **All file operations go through `safefs.rs`.** Each parent folder is opened from `/` with
   `O_NOFOLLOW`, and the operation uses `unlinkat` / `renameat` on that descriptor. This prevents
   another local user from swapping a folder for a symlink while root cleans a world-writable
   folder such as `/tmp`, which would otherwise make root delete or create files elsewhere.
4. **walkdir:** never combine `contents_first` with `filter_entry`; it skips sibling folders.
   Folders are collected during the walk and removed afterwards in reverse order.
5. **Own data is excluded:** the app's settings and cache.
6. **Package managers run non-interactively** with stdin closed, so a prompt can never hang the
   app. Lock errors are reported as `busy`.
7. **Browser profiles of a running browser are never changed.** A profile counts as running when
   its lock link exists and a matching browser process is alive (zombies do not count). SQLite files are
   opened with a zero busy timeout, so a lock taken by a browser fails fast as `appopen`.
   Bookmarks, keywords, saved addresses and cards, extensions and `key4.db` are never touched.
   Profiles that are symlinks (for example moved to RAM by profile-sync-daemon) are resolved once
   when the profiles are listed (`browsers::linked_profile_targets`). The guard allows such a
   resolved folder only when it looks like a browser profile and is not the home folder or one of
   its parents; everything inside it is then handled through its real path.
   GNOME Web (Epiphany), Falkon and Konqueror have no lock link; they count as running when their
   process is alive. Site Data removes per-site storage (Local Storage, IndexedDB, databases,
   `storage/default` in Firefox) but keeps entries of extensions (`moz-extension…`,
   `chrome-extension…`). Falkon keeps its saved passwords: only the `history` table is emptied.
   Konqueror's cookies and site data live in its QtWebEngine profiles
   (`~/.local/share/konqueror/QtWebEngine/*`); the KDE-wide `kcookiejar` file is not touched.
8. **Wipe Free Space refuses to run as root** and refuses tmpfs / ramfs. Its temporary files are
   removed on every exit path: errors, cancellation and closing the app. If the app is killed,
   a marker in `~/.local/state/hans-cleaner` lets the next start remove them.
9. **Shredding never follows links.** Files are opened with `O_NOFOLLOW` from a parent folder
   opened through `safefs.rs`, and the open file must be the same inode that was checked. Files
   with other hard links are skipped.
10. **Unused languages only touch language folders.** Under `/usr/share/locale`, `/usr/share/man`
   and `/usr/share/help`, a path may be deleted only when its first folder is a language name
   (`targets::is_locale_name`) whose language is not English and not on the keep list. English,
   the languages of `LANG`, `LANGUAGE`, `LC_MESSAGES`, `LC_ALL`, `/etc/locale.conf` and
   `/etc/default/locale` are always kept. This is the only exception to Protect System Files.
11. **Custom cleaners are confined to the home folder.** Each pattern is validated when the XML
   is loaded (no `..`, no `**`, no patterns directly in the home folder, no whole `~/.config`,
   `~/.local/share`, `~/Documents` and similar) and is added to `guard.rs` as a glob, so a path
   can be deleted only when it is, or lies under, a match. `~/.ssh`, `~/.gnupg`, `~/.pki`,
   `~/.password-store`, keyrings and Hans' own folders are refused by the guard even then.
   As root, only BleachBit files from the system folders below are read, and only their actions
   outside the home folder are kept. DTDs are rejected by the XML parser.
   The XML format follows BleachBit's CleanerML: `delete`, `shred` (overwrite first), `truncate`,
   `sqlite.vacuum`, `ini`, `json`, `vscdb`, `chrome.history`, `chrome.favicons`, `chrome.autofill`,
   `chrome.databases_db`, `mozilla.url.history` and `mozilla.favicons`; `search` = `file`, `glob`,
   `walk.files`, `walk.all`, `walk.top`, `deep`; the `regex`, `nregex`, `wholeregex`,
   `nwholeregex`, `type` and `os` attributes; `<var>` with `$$name$$`. Other commands (`winreg`,
   `chrome.keywords`, package manager commands) and paths outside the home folder are skipped
   with a note instead of failing the option. `search="deep"` needs a regex, never enters hidden
   folders, and the guard allows only files under its folder whose path matches the rule.
   Cleaners of an installed BleachBit (`/usr/share/bleachbit/cleaners`,
   `/usr/local/share/bleachbit/cleaners`, `~/.config/bleachbit/cleaners`) are read in place, never
   copied, get ids `custom:bb-…`, are hidden when their paths do not exist, skip programs Hans
   handles itself (`BLEACHBIT_NATIVE`) and are never selected by default.
   Paths outside the home folder are used only from a trusted file: it lies directly in
   `/usr/share/bleachbit/cleaners` or `/usr/local/share/bleachbit/cleaners`, and the file, that
   folder and its parent are owned by root and not writable by group or others. Such a path must
   lie under `/var/cache`, `/var/log`, `/var/tmp`, `/var/crash`, `/var/lib/systemd/coredump` or
   `/tmp` with a named folder or file below it (`custom::validate_system`), supports only
   `delete` and `shred`, and runs through the root helper like the other system items. The root
   helper parses these files itself; it never takes paths from the user's process.
12. **Deep scan only deletes known junk names.** The guard allows a path under the home folder
   only when no folder on the way is hidden or in `DEEP_SKIP_DIRS` and the file name passes
   `is_deep_junk_name` or `is_deep_backup_name`.
13. **Overwrite Before Deleting** opens each file with `O_NOFOLLOW` through `safefs.rs`, checks
   that it is still the same inode with a single link, writes one pass of random data, syncs,
   truncates and only then unlinks. Files with other hard links are unlinked without
   overwriting, because the data still belongs to the other name.
14. **INI / JSON edits** write a temporary file next to the original with `O_NOFOLLOW` and
   rename it over the original, so an interrupted write never leaves a half file.
15. **Manual items are never automated:** GRUB leftovers, Timeshift / Snapper
   snapshots, VM disk images and Samba state. A mistake there can leave a system unbootable or
   destroy data. They are not selected by default.
16. **Pacman leftovers.** Partial Downloads removes `/var/cache/pacman/pkg/download-*` folders only
   when `/var/lib/pacman/db.lck` is absent and the folder has not changed for an hour. On pacman
   systems Residual Configs removes `/etc/**/*.pacsave` files only when `pacman -Qo` says no
   installed package owns the original file. The guard allows `.pacsave` names under `/etc` and
   nothing else there; `.pacnew` files are never touched. With backup on, they are copied first.
17. **Leftover App Folders lists, the user decides.** It looks at the folders and files in
   `~/.config`, `~/.local/share`, `~/.local/state`, the hidden entries of the home folder, and as
   system entries `/opt`, `/usr/local/{share,lib,lib64,etc,include,src,games}` and broken links in
   `/usr/local/{bin,sbin}`. An entry is skipped when an installed package, Flatpak, Snap, program in
   `PATH`, `.desktop` entry or AppImage matches its name (`ALIASES` covers vendor folders such as
   `Kitware`), when a package owns it (`pacman -Qo`, `dpkg-query -S`, `rpm -qf`), or when it is on
   the `NEVER`, `NEVER_HOME` or `STRUCTURAL` lists (desktop settings, keyrings, credentials, shell
   files, language tool homes such as `.nvm` or `.rustup`). profile-sync-daemon folders ending in
   `-backup` or `-back-ovfs` are never listed; its `-backup-crashrecovery-*` copies are. The result
   is grouped: not installed, not sure (files, hidden home entries, short names), used in the last
   60 days, system. Nothing is preselected. Home entries go to the Trash (`trash.rs` accepts a
   folder only at those places). System entries need root: the helper moves them into a backup
   under `/var/backups/hans-cleaner` and writes `leftovers.list`, which lets Restore put exactly
   those paths back although the guard protects `/opt` and `/usr`.
## System panels

Four sidebar buttons (System, Processes, Startup, Packages) open one panel (`#sysPanel`) whose
content depends on the button. The backend lives in `sysinfo.rs`, `startup.rs` and `packages.rs`.

- **System** reads `/proc`, `/etc/os-release`, `uname`, `lspci` and `statvfs`. Resources are
  sampled every second only while the panel is open; rates come from the difference to the
  previous sample.
- **Processes** lists `/proc`, refreshed every two seconds while open. Ending a process needs two
  clicks; only the user's own processes are ended without root, through the helper otherwise.
  PID 1, the app, its parent and core desktop processes (`PROTECTED_PROCESSES`) are refused.
- **Startup apps** read `/etc/xdg/autostart` and `~/.config/autostart`. A system entry is never
  edited: turning it off writes a copy with `Hidden=true` to the user folder. Only entries that
  exist only in the user folder can be removed. Added entries are `hans-<name>.desktop`.
- **Services** use `systemctl` (`--user` for user services). System services change only
  through the root helper. Stop, restart and disable are refused for `PROTECTED_SERVICES`
  (systemd-*, dbus, polkit, display managers, getty and similar).
- **Packages** read `pacman -Qi`, `dpkg-query`, `rpm -qa`, `flatpak list` and `snap list`.
  Removal first runs a dry run (`pacman -Rs --print`, `apt-get -s`, `zypper --dry-run`) and
  refuses if any target is in `packages::PROTECTED` (kernel, libc, init, package managers,
  bootloader, display server and similar) or marked essential by dpkg. The user confirms with a
  second click and sees the extra packages that would go. Removal runs as root through the helper,
  except user Flatpaks.
- **Repositories** read apt (`.list` and deb822 `.sources`), `pacman.conf`, `yum.repos.d` and
  `zypp/repos.d`. Toggling needs root, keeps a copy of the file in `/var/backups/hans-repos` and
  writes through a temporary file. The commented example blocks of `pacman.conf` are not listed.
- **Hosts** (a tab of System) reads `/etc/hosts`. Lines for localhost, the IPv6 defaults and the
  machine's own name are locked. Adding, turning off (commenting) and removing need root, check the
  IP and host names, refuse a name that is already active, and compare the line text first so a
  file changed meanwhile is never edited blindly. Every change keeps a copy in
  `/var/backups/hans-hosts`.
- **File Search** (a tool) walks one folder (home by default) on one file system, skips hidden
  entries unless asked, and filters by name pattern (`*`, `?`, or plain text), extensions, size,
  age and files or folders. It stops at 2000 hits and can be stopped at once. Results can be shown
  in the file manager or moved to the Trash; it never deletes on its own.

## Tests

- `cargo test` runs the unit tests. They never touch the file system.
- `./test-sandbox.sh` runs the scan and clean tests in `core/sandbox_tests.rs` inside
  bubblewrap: `/` is mounted read-only, `/var/cache/pacman/pkg`, `/opt`, `/usr/local/bin` and
  `/usr/local/share` are empty tmpfs mounts, `HOME` points to an empty tmpfs under `/run/hans-sandbox`,
  and the tests refuse to run anywhere else. Nothing on the real disk can be changed. A second run
  uses a fake root (`--unshare-user --uid 0`, `/var` as tmpfs) to test removing system leftovers,
  restoring them and BleachBit cleaners for system folders. `repeated_scans_and_cleans_do_not_grow_memory` runs 45 scan and clean
  rounds and fails if the resident memory grows by more than 8 MB.
- Nothing the app keeps grows without a limit: backups keep the newest 5 and nothing older than
  30 days (pruned at start, after a clean and after removing system leftovers), notifications keep
  10, toasts are capped, and the WebKit HTTP cache is deleted when the app exits.
- `real_system_read_only_scan` and `real_overlay_default_clean` are skipped unless
  `HANS_REAL_OVERLAY=1` is set. Run them only in bubblewrap with the home folder mounted as a
  temporary overlay (`--overlay-src "$HOME" --tmp-overlay "$HOME"`), so every deletion lands in a
  throwaway layer and the real files stay untouched.

## Frontend notes

- `getScanTargets()` returns every selected item and ignores sizes. `startScan()` uses it.
- `getActiveItems()` returns selected items that have something to clean. Cleaning uses it.
- An empty selection scans nothing.
- Category totals count selected items only.
- Settings live in `localStorage` under `hansCleaner.settings.v16`; history lives under
  `hansCleaner.history.v1`. Items marked `danger`, the manual items and the privacy items in
  `OPT_IN_ITEMS` (browser history, cookies, sessions, forms, passwords, shell and activity
  history) are off by default.
- A scan only scans selected items. Items of a scanned category that were not scanned show "—";
  ticking one scans that category again.
- Icons are inline SVG; there are no external resources. The app works fully offline.

## Window layout

The window is 368 × 731 px (`tauri.conf.json`) with a transparent 16 px margin for the shadow.
When the screen work area is smaller, `lib.rs` lowers the webview zoom, down to 0.6.

## Translations

`src/i18n.js` holds 44 languages. Keys are the English source strings.

- `t(key, vars)` replaces `{placeholders}`. Plural forms are objects keyed by
  `Intl.PluralRules` category and are selected with `vars.count`.
- Static HTML uses `data-i18n`, `data-i18n-tip` and `data-i18n-tip-right`.
- `showToast` and `pushNotification` translate their arguments automatically.
- A key that is missing in a language falls back to English. Product and brand names are not
  translated.

When you add a string, add it to every language in `i18n.js`.

## Open items

- No orphan package support for Zypper yet.
- Only the root file system is shown in the disk bar, even when `/home` is a separate partition.
