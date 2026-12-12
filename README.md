# Hans Cleaner

A safe disk cleaner and system manager for Linux. Hans Cleaner finds caches, temporary files, old
logs, leftover packages and other junk, shows you exactly what it found, and removes only what you
approve. It also shows how your system is doing and lets you manage processes, startup apps,
services, packages, repositories and the hosts file.

Built with Tauri 2: a Rust backend does all file work, and a plain HTML/CSS/JS frontend shows it.
It has no telemetry and keeps no account. It works offline; the only network request is the update
check, which can be turned off in Settings.

Hans Cleaner is free and open source software, developed by **Sheolware** and released under the
[GNU General Public License v3.0 or later](LICENSE).

- Website: https://www.sheolware.com/hans/
- Email: sheolmustafa@gmail.com
- Developer documentation: [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)
- Contributing: [CONTRIBUTING.md](CONTRIBUTING.md)
- Security reports: [SECURITY.md](SECURITY.md)

<p align="center">
  <img src="docs/screenshots/hans-temizlik.webp" alt="Hans Cleaner: choose what to clean, with the size found in each area">
</p>

## Screenshots

| | |
|---|---|
| ![System overview](docs/screenshots/hans-sistem.webp) | ![Installed packages](docs/screenshots/hans-paketler.webp) |
| System overview: processor, memory, drives and network | Installed packages, with size and source |
| ![Tools](docs/screenshots/hans-araclar.webp) | ![Processes](docs/screenshots/hans-surecler.webp) |
| Tools: TRIM, duplicates, large files, secure delete and more | Running processes |
| ![Startup apps](docs/screenshots/hans-baslangic.webp) | ![Settings](docs/screenshots/hans-ayarlar.webp) |
| Startup apps and services | Settings |

---

## Features

### Cleaning areas

The main screen has two tabs. During a scan the list follows the area that is being scanned.
After the scan each tab shows how much can be freed there.

**Basic**

| Category | What it cleans |
|----------|----------------|
| System Cache | `/tmp` and `/var/tmp` files unused for 3 or 7 days, `~/.cache`, font cache, thumbnails |
| Package Manager | APT / DNF / dnf5 / Pacman / Zypper download cache, partial downloads, orphan packages, residual configs, PackageKit and fwupd caches, unused languages |
| System Logs | systemd journal (newest 100 MB kept), rotated logs (`.gz .xz .zst .bz2 .1 .old`), crash reports |
| Developer Caches | npm / Yarn, pnpm / Bun / Yarn Berry / Deno stores, pip, Conda package archives, Cargo / Go build cache, Go modules and Cargo sources, Gradle / Maven, Android / Flutter, NuGet / Ivy / Ruby / Terraform |
| Privacy & Traces | Trash, Trash on mounted drives, recent documents, clipboard history, broken `.desktop` launchers, shell history (Bash, Zsh, Fish, Python, MySQL …), desktop session logs, KDE and Zeitgeist activity history, deep scan for leftover `Thumbs.db` / `.DS_Store` / `desktop.ini` and for old `file~`, `*.bak`, `*.tmp` files |
| Web Browsers | cache, browsing history, cookies, open tabs and sessions, form history, saved passwords and database optimization for Firefox, LibreWolf, Waterfox, Floorp, Zen, Chrome, Chromium, Brave, Vivaldi, Edge and Opera, including Snap and Flatpak installs |
| Applications | Discord, Slack, Telegram, Electron apps (Signal, Element, Teams, Obsidian, Notion …), VS Code, JetBrains, Steam shader cache, Steam and Minecraft logs, Wine temp, Flash and Java plugin leftovers, and built-in definitions for Thunderbird, LibreOffice, VLC, GIMP, FileZilla, HexChat, Pidgin, Okular, Gwenview, Kate / KWrite, Kodi, Zoom, Transmission, Wireshark, OBS Studio and Visual Studio Code (shown only when the app is installed) |
| Custom Cleaners | your own apps, defined in XML files (see below); shown only when you have added some |

**Advanced**

| Category | What it cleans |
|----------|----------------|
| Flatpak / Snap / Docker | unused Flatpak runtimes, disabled Snap revisions, Flatpak app caches, stopped containers, dangling images and build cache (volumes are never touched) |
| VM & Containers | libvirt and VirtualBox / VMware leftovers (manual only, see below) |
| Diagnostics | ABRT / Apport reports, systemd core dumps |
| Build Traces | data of uninstalled Flatpak / Snap apps, ccache |
| Network Traces | pending CUPS print jobs, Samba (manual only) |
| Desktop & Audio | PipeWire / PulseAudio cache, Plasma caches, icon cache |
| Kernel / Boot | old kernels (the running kernel and the newest one are always kept), kdump dumps, kdump files of uninstalled kernels, GRUB and snapshots (manual only) |

These items are shown for information only and are **never deleted automatically**, because a
mistake could leave the system unbootable or destroy virtual machines: GRUB leftovers,
Timeshift / Snapper snapshots, VM disk images, Samba state. They are not selected by default.

**Unused languages.** Removes translations (`/usr/share/locale`), manual pages
(`/usr/share/man`) and help files (`/usr/share/help`) of every language that is not on the keep
list in Settings → Cleaning → Languages to Keep. English and the system language are always kept,
even if the list is empty. Only folders with a language name such as `de` or `pt_BR` are touched;
`man1` … `man9` and other files are never removed. The item needs root and is not selected by
default. Package updates can bring some of the files back, so run it again after large updates.

**Custom cleaners.** Put XML files into `~/.config/hans-cleaner/cleaners` and press RELOAD in
Settings → Cleaning → Custom Cleaners. OPEN FOLDER creates the folder together with
`example.xml.sample`. The format is a subset of BleachBit's CleanerML and is described in
[docs/CUSTOM_CLEANERS.md](docs/CUSTOM_CLEANERS.md). Paths must be inside your home folder;
`~/.ssh`, `~/.gnupg`, keyrings, password stores and Hans' own data are always protected, and
patterns that would empty whole folders such as `~/.config` or `~/Documents` are rejected.
A file with a problem is listed with the reason and the rest keep working. Besides deleting
files, a cleaner can remove a section or key from an INI file or a key from a JSON file, for
example a "recent files" list, without touching the rest of the settings.

**Deep scan.** Leftover System Files and Old Backup & Temp Files search the whole home folder.
Hidden folders, `node_modules`, `snap`, `VirtualBox VMs` and the folders of other areas are
skipped. Backup and temp files must not have been used for 7 days, and the item is not selected
by default.

Only areas that exist on the computer are listed. An app that is not installed does not show up.

**Browser privacy.** Bookmarks, saved addresses and cards, extensions and settings are never
touched. Firefox history is removed inside `places.sqlite` with SQL, so bookmarks and keywords
stay. A browser that is open is skipped and reported as "open", because changing its files while
it runs could corrupt them. Browsing history, cookies, sessions, form history, saved passwords,
shell history and activity history are **not selected by default**; tick them in the category
when you want them cleaned.

### Tools

| Tool | What it does |
|------|--------------|
| SSD TRIM | runs `fstrim -av` (needs root) |
| Duplicate Files | finds identical files of 1 MB or more in your home folder; extra copies are preselected, the first copy is always kept; selected files go to the Trash |
| Large File Analyzer | lists files over 50 MB in your home folder; selected files go to the Trash |
| Remove Snapd | removes every snap, purges snapd and blocks its reinstall (apt-based systems only, needs root) |
| Secure Delete | overwrites the files you pick three times with random data and once with zeros, then deletes them; links are removed but never followed |
| Shred from the file manager | Settings → General → File Manager adds "Shred with Hans Cleaner" to the right-click menu of Files (Nautilus), Dolphin, Nemo and Caja; the selection opens in Hans and is shredded after you confirm |
| Shred Folder | overwrites and deletes every file in a folder, then removes the folder; links are removed but never followed, files with other hard links are skipped, and system folders or your whole home folder are refused |
| Wipe Free Space | fills the free space of the drive that holds the folder you pick with random data and releases it again, so files deleted earlier cannot be recovered; runs as your own user so the space reserved for root stays free |
| Restore from Backup | puts the latest backup back; existing files are never overwritten |
| File Search | finds files by name, extension, type, size and date, with regex, case, empty, permission and owner filters; can search as root after you unlock |
| Leftover App Folders | lists folders in `~/.config`, `~/.local/share` and `~/.local/state` that belong to no installed program and were unused for 60 days; selected folders go to the Trash. Leftovers in system folders are listed too and need root; they are backed up before removal |

Shred Folder and Wipe Free Space show their progress and stop when you click them again. On SSDs
and copy-on-write file systems (Btrfs, ZFS) overwriting cannot reach every old copy of the data;
use SSD TRIM there.

### System

The System, Processes, Startup and Packages pages turn Hans into a small system manager.

| Page | What it shows and does |
|------|------------------------|
| System → Overview | distribution, kernel, desktop, CPU, graphics, memory, swap, package count, shell and uptime; live graphs for every CPU core, memory, swap, network, disk activity and load average; drives with used and free space |
| System → Hosts | lists `/etc/hosts`; add an entry (for example to block a site), switch entries on and off or remove them. `localhost` and the computer's own name are locked. Every change keeps a copy in `/var/backups/hans-hosts` (newest 20) |
| Processes | your processes or all of them, with CPU, memory and user, sorted by any column, refreshed every 1, 2 or 5 seconds or paused. End asks first and sends SIGTERM; Force sends SIGKILL. Other users' processes need root; the init system, the display and sound servers, the session and Hans itself are protected |
| Startup → Startup Apps | the apps that start when you log in (`~/.config/autostart` and `/etc/xdg/autostart`); add your own command, switch any entry off for your user, or remove your own entries. System entries are switched off with a user override and never deleted |
| Startup → Services | systemd system and user services, filtered by running and boot state; start, stop, restart, enable or disable. System services need root; core services (systemd, D-Bus, polkit, the display manager, PipeWire, storage) cannot be stopped or disabled |
| Packages → Installed | packages from Pacman, APT, DNF or Zypper with size and description, plus Flatpak and Snap apps; filter by what you installed yourself. Remove shows every package that would go with it before you confirm. Base system packages, the package manager, the bootloader, the desktop session and Hans are protected |
| Packages → Repositories | APT, Pacman, DNF and Zypper repositories; switch them on and off. Every change keeps a copy in `/var/backups/hans-repos` (newest 20) |

### Settings and alerts

- **Cookies to keep.** Tick sites in Settings → Security; their cookies survive when browser cookies
  are cleaned, so you stay signed in. Their other site data is still cleaned.
- **Excluded Paths.** Folders that are never scanned or deleted.
- **Resource alerts.** A notification when CPU, memory or disk use stays above the limits you set
  while Hans is open.
- **Cache warnings.** A notification when a cache grows past the size you set.
- **Startup.** Start Hans when you log in, pick the start page and the disk shown under the button.
- **Look and sound.** Eight accent colours and optional sound effects.
- **Notifications.** Scan and clean results and safety notes are kept in the Notifications panel.
- **Updates.** Hans can check `https://sheolware.com/hans/latest.json` for a new version. It only
  tells you; nothing is downloaded or installed by itself.

### Command line

Everything that cleans can also run from a terminal or a script:

```
hans-cleaner --cli list [--json]
hans-cleaner --cli preview ID... [--json]
hans-cleaner --cli clean ID... [--backup] [--overwrite] [--yes] [--json]
hans-cleaner --cli shred FILE... [--yes]
hans-cleaner --cli wipe-free-space FOLDER [--yes]
hans-cleaner --cli sysinfo
```

`list` shows the item ids. `all-safe` instead of ids cleans every item that is selected by default
in the app. `--preset` uses the items, excluded paths and kept cookies chosen in the app,
`--except ID,ID` leaves items out, and `--debug-log FILE` writes a detailed log. Run it as your
own user for the home folder items and with `sudo` for the system items. The exit code is 0 when
everything went well.

### Languages

The interface is available in 44 languages and follows the system language automatically:
English, Türkçe, Deutsch, Français, Español, Català, Português, Italiano, Nederlands,
Afrikaans, Polski, Čeština, Slovenčina, Slovenščina, Hrvatski, Română, Magyar, Svenska, Dansk,
Norsk bokmål, Suomi, Lietuvių, Latviešu, Eesti, Ελληνικά, Русский, Українська, Български, Српски,
العربية, فارسی, اردو, עברית, हिन्दी, বাংলা, 简体中文, 繁體中文, 日本語, 한국어, ไทย, Tiếng Việt,
Bahasa Indonesia, Bahasa Melayu, Kiswahili.

Arabic, Persian, Urdu and Hebrew use a right-to-left layout. Settings → General → Language changes the language
without restarting.

---

## Safety

Hans Cleaner is built so that a wrong click cannot damage the system.

- **Allow list.** Every delete goes through a fixed allow list in `guard.rs`. Paths outside it are
  never touched, whatever the request says.
- **Protect System Files** (on by default) blocks `/etc`, `/boot`, `/usr`, `/bin`, `/lib`, `/opt`,
  `/var/lib` and other system paths.
- **No symlink following.** Links are removed, never followed, and scans never cross into another
  file system.
- **Symlink race protection.** Deleting, backing up and restoring open every folder from `/`
  with `O_NOFOLLOW` and work through `unlinkat` / `renameat`. When root cleans world-writable
  folders such as `/tmp`, another user cannot swap a folder for a link to `/etc` and make Hans
  delete or write system files.
- **Dry Run** lists everything that would be removed and deletes nothing.
- **Backup Before Delete** moves files to `~/.hans-cleaner/backup` (system files go to
  `/var/backups/hans-cleaner`) instead of deleting them. Old backups are pruned automatically:
  at most 5, at most 30 days, and the newest one is always kept.
- **Overwrite Before Deleting** (off by default) fills every file with random data before it is
  deleted, including browser cookies and passwords. Files with other hard links are only
  unlinked. On SSDs and copy-on-write file systems the old blocks can survive; use TRIM there.
  Browser history and form data removed with SQL always use SQLite's `secure_delete`.
- **Excluded Paths** are never scanned or deleted.
- **Warnings.** Risky items carry a warning. If any are selected, the confirm screen lists the
  warnings and the Clean button stays disabled until you tick "I understand the risks".
- **Own data is excluded.** Hans never cleans its own settings or cache.
- **Package managers** run non-interactively. If another update holds the package lock, the item
  is reported as "busy" instead of failing silently.

---

## Root access

Your home folder is always cleaned as your own user. System areas (logs, `/var` caches, packages,
kernels, journal) need root:

1. Tools → Privilege Status → **UNLOCK**. Hans asks for the administrator password once through
   `pkexec` and starts a small helper process (`hans-cleaner --elevated-helper`).
2. Only system tasks run in that helper; the results are merged with your home folder results.
3. **LOCK** on the same card stops the helper and drops root access again. Scan again afterwards.

The polkit policy (`com.sheolware.hans.policy`) is installed by `install.sh`. The password is
asked every time you unlock, and only when the app is installed in a folder that only root can
change.

Starting the whole app with `sudo` works, but then the home folder that is cleaned is root's own.
Start Hans normally and unlock instead.

---

## Install

### Packages

Every release on the [Releases](https://github.com/sheolware-art/hans-cleaner/releases/latest)
page has packages for x86_64 and ARM64 (aarch64). Your package manager installs WebKitGTK and the
other libraries by itself, and removes Hans cleanly later.

| Distribution | File | Install |
|--------------|------|---------|
| Debian, Ubuntu, Mint, Pop!_OS | `hans-cleaner_VERSION_amd64.deb` (`_arm64.deb`) | `sudo apt install ./hans-cleaner_*.deb` |
| Fedora, RHEL, openSUSE | `hans-cleaner-VERSION-1.x86_64.rpm` (`.aarch64.rpm`) | `sudo dnf install ./hans-cleaner-*.rpm` or `sudo zypper install ./hans-cleaner-*.rpm` |
| Arch, CachyOS, Manjaro, EndeavourOS | `hans-cleaner-VERSION-1-x86_64.pkg.tar.zst` | `sudo pacman -U ./hans-cleaner-*.pkg.tar.zst` |
| Any distribution | `hans-cleaner-VERSION-linux-x86_64.tar.gz` | extract, then `./install.sh` (or `./install.sh --user`) |

Remove a package with your package manager, for example `sudo apt remove hans-cleaner`.
Packages install to `/usr/bin/hans-cleaner`. If you used the installer script before, remove that
copy first (right-click the icon, **Uninstall**) so only one Hans is in the menu.

### Ready-made installer

Download `hans-cleaner-linux-x86_64-installer.sh` (or `-aarch64-` for ARM64) from the
[Releases](https://github.com/sheolware-art/hans-cleaner/releases/latest) page and run it:

```sh
bash hans-cleaner-linux-x86_64-installer.sh          # all users, asks for your password
bash hans-cleaner-linux-x86_64-installer.sh --user   # only this user, no password
```

No compiler is needed. The checksums are in `SHA256SUMS.txt`.

### From the source code

1. Install the build requirements listed under [Build from source](#build-from-source).
2. Double-click `install.sh` in the source folder (or run `./install.sh` in a terminal) and enter
   your administrator password. The script builds the app, then installs it. It opens a terminal
   by itself when it is started with a double click.
3. Start **Hans Cleaner** from the application menu or the desktop.

```sh
./install.sh             # install for all users (/opt/hans-cleaner, asks for the sudo password)
./install.sh --user      # install for this user only (~/.local, no sudo needed)
```

With `--user` only your own home folder is cleaned. Root access for system caches, logs and
packages stays off in that install for security, because the app files are not owned by root.
Run the script without `--user` for system cleaning.

The installer adds a menu entry, a desktop shortcut and the polkit policy for the root helper.
To remove Hans, right-click its icon and choose **Uninstall**, or run
`/opt/hans-cleaner/uninstall.sh`. Settings are kept.

Hans needs WebKitGTK 4.1, which most desktops already have. If it is missing, the installer
names the package to install:

| Distribution | Package |
|--------------|---------|
| Arch, CachyOS, Manjaro | `webkit2gtk-4.1` |
| Debian, Ubuntu, Mint | `libwebkit2gtk-4.1-0` |
| Fedora | `webkit2gtk4.1` |
| openSUSE | `libwebkit2gtk-4_1-0` |

---

## Build from source

Requirements:

- Rust (stable) and Node.js 20 or newer
- Arch: `webkit2gtk-4.1 gtk3 librsvg base-devel`
- Debian / Ubuntu: `libwebkit2gtk-4.1-dev libgtk-3-dev librsvg2-dev libssl-dev build-essential`
- Fedora: `webkit2gtk4.1-devel gtk3-devel librsvg2-devel openssl-devel`

```sh
./install.sh             # build and install from the source folder
./install.sh --no-build  # install the existing build without compiling again
```

---

## Troubleshooting

| Problem | Fix |
|---------|-----|
| UNLOCK says "No password prompt available" | No polkit agent is running. Log in to a full desktop session, or start a polkit agent. |
| An item shows "busy" | Another update holds the package manager lock. Wait for it to finish and clean again. |
| An item shows "denied / needs root" | Unlock root access in Tools first. |
| Docker shows "join the docker group" | `sudo usermod -aG docker $USER`, then log out and back in. |

---

## Release checklist

- Set the version in `src-tauri/Cargo.toml`. The app and the installer read it from there.
- Run `./install.sh`, then test the installed app with Dry Run first.

---

## Project layout

```
src/                         frontend: index.html, main.js, i18n.js (44 languages), styles.css, fonts
docs/ARCHITECTURE.md         design, rules and internals for contributors
src-tauri/src/commands.rs    Tauri commands, routing between local work and the root helper
src-tauri/src/core/
  guard.rs                   allow list and protected paths
  targets.rs                 what each item cleans
  scanner.rs                 size and file counting
  cleaner.rs                 deleting, backups, restore
  safefs.rs                  race-safe delete / move (O_NOFOLLOW, unlinkat, renameat)
  system.rs                  package manager, journal, snap, flatpak, docker, CUPS
  tools.rs                   TRIM, duplicates, large files, snapd removal, shred
  trash.rs                   freedesktop.org Trash
  helper.rs                  pkexec root helper (JSON lines over stdin/stdout)
src-tauri/polkit/            polkit action for the root helper
install.sh, uninstall.sh     build and install from the source, and remove
```

---

## License

Copyright © 2026 Sheolware

Hans Cleaner is free software: you can redistribute it and/or modify it under the terms of the
GNU General Public License as published by the Free Software Foundation, either version 3 of the
License, or (at your option) any later version.

Hans Cleaner is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without
even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
[GNU General Public License](LICENSE) for more details.

### Trademarks

The names "Hans Cleaner" and "Sheolware", the Sheolware logo and the Hans Cleaner logo and icon are
not covered by the code license. Modified versions must use a different name and icon and must
not look so close to the official app that users could mistake one for the other. See
[TRADEMARKS.md](TRADEMARKS.md).

Linux distributions and app stores such as Flathub, Debian, Fedora, Arch, Homebrew and winget
are welcome to package Hans Cleaner under its own name and icon; see
[TRADEMARKS.md](TRADEMARKS.md#packages-from-distributions-and-app-stores).

### Third-party components

| Component | License |
|-----------|---------|
| [Tauri](https://tauri.app) and its plugins | MIT / Apache-2.0 |
| Rust crates (serde, walkdir, glob, dirs, libc and others) | MIT / Apache-2.0 |
| [Inter](https://rsms.me/inter/) typeface (`src/fonts`) | SIL Open Font License 1.1, see `src/fonts/LICENSE.txt` |

---

**Sheolware** · https://www.sheolware.com · sheolmustafa@gmail.com
