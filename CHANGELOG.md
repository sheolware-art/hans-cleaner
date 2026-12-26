# Changelog

All notable changes to Hans Cleaner are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project
uses [Semantic Versioning](https://semver.org/).

## [1.1.4] - 2026-12-26

### Fixed

- On the security page, **Cookies to keep** always stays together in its own column, and its heading
  lines up with the one next to it.

## [1.1.3] - 2026-12-13

### Fixed

- Error messages are written in plain words in every language instead of internal codes such as
  `not-elevated`, `helper-lost` or `scan_items: unsupported`. A failed package removal says which
  package could not be removed, with the details on a second line.

## [1.1.2] - 2026-12-13

### Fixed

- Removing a package, starting or stopping a service, turning a repository on or off and
  restoring a backup no longer show a red "empty helper reply" error after they succeed. The
  package list now refreshes right after a removal.

## [1.1.1] - 2026-12-10

### Added

- Packages for every release: `.deb` (Debian, Ubuntu, Mint), `.rpm` (Fedora, openSUSE), an Arch
  Linux package and a `.tar.gz`, for x86_64 and ARM64. The installer script stays available.

### Fixed

- Right-to-left languages (Arabic, Persian, Urdu, Hebrew): Settings, Tools, System, Theme and
  Notifications no longer slide under the sidebar.
- Duplicate files: the original is kept and the copies are offered for removal. Before, the
  alphabetically first file was kept, so `photo-copy.jpg` could stay while `photo.jpg` was
  preselected.
- Firefox profiles in the newer `~/.config/mozilla/firefox` folder are found and cleaned.
- The command line `all-safe` set no longer includes Docker/Podman prune and orphaned Flatpak
  data. Both are marked dangerous in the app and were never selected by default there.
- The command line no longer exits with code 2 when an item is only missing, unsupported or
  needs a manual step.
- The "Disk" label under the scan button is translated.
- Installer and uninstaller error prefix is in English.

### Tested

- Install, start and uninstall on Ubuntu 22.04 and 24.04, Debian 12, Fedora 41, Arch Linux,
  openSUSE Tumbleweed and Linux Mint 22.
- Cleaning in throwaway containers with browser profiles: protected files stay byte-identical.
- Every screen in all 44 languages through WebDriver.

## [1.1.0] - 2026-12-10

### Added

- 23 more interface languages, 44 in total, including Traditional Chinese for `zh_TW` and
  `zh_HK`. Urdu and Hebrew use a right-to-left layout.
- System panel: one thin coloured line per CPU core, numbered grid lines and a CPU value
  coloured by load.
- Main button: a heartbeat line while scanning and a rotating ring while cleaning.
- New startup sound.
- The installer asks for the password first, shows desktop notifications and checks the
  permissions of the install folder.

### Changed

- Much faster scanning: a full scan drops from about 5.5 s to 0.8 s with the same results.
- pacman `core` and `extra` can no longer be disabled.
- Tauri 2.12 and rusqlite 0.43.
- Installer and uninstaller messages are in English.

### Security

- The administrator password is asked every time root access is unlocked.
- Root access is only offered when the app is installed in a folder that only root can change;
  a `--user` install cleans the home folder only.

## [1.0.3] - 2026-10-03

First public release.

### Cleaning

- Fourteen cleaning categories, split into **Basic** and **Advanced** tabs. During a scan the list
  follows the area that is being scanned, and each tab shows how much can be freed.
- System cache, temporary files, font cache and thumbnails.
- Package manager caches for APT, DNF, dnf5, Pacman and Zypper; partial downloads; orphan
  packages; residual configs.
- systemd journal (the newest 100 MB is kept), rotated logs and crash reports.
- Unused Flatpak runtimes, disabled Snap revisions, Flatpak app caches, stopped containers,
  dangling images and build cache. Container volumes are never touched.
- Developer caches: npm, Yarn, pip, Cargo, Go, Gradle and Maven.
- Trash, Trash on mounted drives, recent documents, clipboard history and broken launchers.
- Browser, chat, Electron app, IDE, Steam shader and Wine caches; Steam and Minecraft logs; Flash
  and Java plugin leftovers.
- Browser privacy for Firefox, LibreWolf, Waterfox, Floorp, Zen, Chrome, Chromium, Brave, Vivaldi,
  Edge and Opera: browsing history (bookmarks are kept), cookies, open tabs and sessions, form
  history (saved addresses and cards are kept), saved passwords and SQLite database optimization.
  Browsers that are open are skipped.
- More developer caches: pnpm, Bun, Yarn Berry and Deno stores, Go modules and Cargo sources,
  Conda package archives, Android / Flutter, NuGet, Ivy, Ruby and Terraform.
- Shell history, desktop session logs and KDE / Zeitgeist activity history.
- Unused languages: translations, manual pages and help files of languages that are not on the
  keep list. English and the system language are always kept.
- Custom cleaners: add your own apps with XML files (a subset of BleachBit's CleanerML). Besides
  deleting files they can remove keys from INI and JSON settings files.
- Built-in definitions for Thunderbird, LibreOffice, VLC, GIMP, FileZilla, HexChat, Pidgin,
  Okular, Gwenview, Kate / KWrite, Kodi, Zoom, Transmission, Wireshark, OBS Studio and VS Code.
- Deep scan for leftover `Thumbs.db`, `.DS_Store`, `desktop.ini` and for old backup and temp files
  in the home folder.
- Privacy items that remove personal data are off by default. Areas whose app is not installed
  are hidden.
- Old kernels (the running kernel and the newest one are always kept), kdump dumps and kdump
  files of uninstalled kernels.

### Tools

- SSD TRIM, Duplicate Files, Large File Analyzer, Secure Delete, Shred Folder, Wipe Free Space and
  Remove Snapd.
- Shred Folder and Wipe Free Space show their progress and can be stopped at any time.
- "Shred with Hans Cleaner" in the right-click menu of Files, Dolphin, Nemo and Caja.
- Files found by the duplicate and large file tools can be moved to the Trash.
- Restore from Backup puts files back without overwriting existing ones.

### Safety

- Every delete passes a fixed allow list. Protect System Files is on by default.
- Symbolic links are never followed, and scans never cross file systems.
- Race-safe file operations prevent symlink attacks when shared folders such as `/tmp` are
  cleaned as root.
- Dry Run, Backup Before Delete, Overwrite Before Deleting and Excluded Paths.
- Risky items show a warning and need an explicit confirmation before cleaning.
- Items that could leave a system unbootable or destroy data are never automated.

### System

- Root access through `pkexec`, asked only for system areas. **Lock** drops it again.
- Release archive (`.tar.gz`) with `install.sh`: double-click to install, right-click **Uninstall**
  to remove.
- Interface in 21 languages, following the system language automatically. Arabic and Persian use
  a right-to-left layout.
- Sound effects.

[1.1.4]: https://github.com/sheolware-art/hans-cleaner/releases/tag/v1.1.4
[1.1.3]: https://github.com/sheolware-art/hans-cleaner/releases/tag/v1.1.3
[1.1.2]: https://github.com/sheolware-art/hans-cleaner/releases/tag/v1.1.2
[1.1.1]: https://github.com/sheolware-art/hans-cleaner/releases/tag/v1.1.1
[1.1.0]: https://github.com/sheolware-art/hans-cleaner/releases/tag/v1.1.0
[1.0.3]: https://www.sheolware.com
