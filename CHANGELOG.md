# Changelog

All notable changes to Hans Cleaner are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project
uses [Semantic Versioning](https://semver.org/).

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

[1.0.3]: https://www.sheolware.com
