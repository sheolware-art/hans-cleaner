const DESIGN_WIDTH = 992;
const DESIGN_HEIGHT = 612;
function fitViewport() {
    const z = Math.min(window.innerWidth / DESIGN_WIDTH, window.innerHeight / DESIGN_HEIGHT);
    document.documentElement.style.zoom = z > 0 && z < 0.995 ? String(Math.max(0.5, z)) : '';
}
fitViewport();
window.addEventListener('resize', fitViewport);
const CATEGORIES = [
    {
        id: 'system-temp', title: 'System Cache & Temporary Files', shortTitle: 'System Cache',
        icon: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><ellipse cx="12" cy="6" rx="8" ry="3"/><path d="M4 6v12c0 1.7 3.6 3 8 3s8-1.3 8-3V6"/><path d="M4 12c0 1.7 3.6 3 8 3s8-1.3 8-3"/></svg>',
        items: [
            { id: 'tmp', title: 'Temporary Files', subtitle: 'Unused for 3+ days', size: '245 MB', sizeBytes: 256901120, files: 128, path: '/tmp (3 days), /var/tmp (7 days)' },
            { id: 'user-cache', risk: 'warn', title: 'App Caches', subtitle: '~/.cache/*', size: '412 MB', sizeBytes: 432013312, files: 1543, path: '~/.cache/*',
              warning: 'Every app cache in ~/.cache is cleared. Apps rebuild them, which can take time and bandwidth, for example for downloaded AI models or game data.' },
            { id: 'font-cache', title: 'Font Cache', subtitle: 'fc-cache leftovers', size: '18 MB', sizeBytes: 18874368, files: 42, path: '~/.cache/fontconfig' },
            { id: 'thumbnails', title: 'Thumbnail Cache', subtitle: 'Image / video thumbnails', size: '96 MB', sizeBytes: 100663296, files: 514, path: '~/.cache/thumbnails, ~/.thumbnails' }
        ]
    },
{
    id: 'pkg-mgr', title: 'Package Manager & Repository Cleanup', shortTitle: 'Package Manager',
    icon: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M21 8l-9-5-9 5 9 5 9-5z"/><path d="M3 8v8l9 5 9-5V8"/><path d="M12 13v8"/></svg>',
    items: [
        { id: 'apt-cache', title: 'APT / Pacman / DNF Cache', subtitle: 'Package download cache', size: '1.2 GB', sizeBytes: 1288490188, files: 234, path: '/var/cache/apt, pacman, dnf' },
        { id: 'orphans', risk: 'warn', title: 'Orphan Packages', subtitle: 'Unused dependencies', size: '340 MB', sizeBytes: 356515840, files: 24, path: 'apt / dnf autoremove, pacman -Rns',
          warning: 'Packages you installed as dependencies but still use can be removed. Run a Dry Run first and read the list.' },
        { id: 'partial-pkg', title: 'Partial Downloads', subtitle: 'Incomplete packages', size: '12 MB', sizeBytes: 12582912, files: 3, path: '/var/cache/apt/archives/partial, /var/cache/pacman/pkg/download-*' },
        { id: 'locales', risk: 'warn', title: 'Unused Languages', subtitle: 'Translations, manuals and help', size: '0 B', sizeBytes: 0, files: 0, path: '/usr/share/locale, /usr/share/man, /usr/share/help',
          warning: 'Translations, manual pages and help of every language that is not on your keep list are removed. English and the system language are always kept. Package updates can bring some files back. Set the list in Settings > Cleaning.' },
        { id: 'residual-config', risk: 'warn', title: 'Residual Configs', subtitle: 'Removed packages, leftover config', size: '34 MB', sizeBytes: 35651584, files: 214, path: 'dpkg --purge (rc packages), /etc/**/*.pacsave',
          warning: 'Your customised settings for removed packages are lost if you reinstall them later.' },
        { id: 'packagekit', title: 'PackageKit Cache', subtitle: 'Update downloads', size: '245 MB', sizeBytes: 256901120, files: 42, path: '/var/cache/PackageKit' },
        { id: 'fwupd', risk: 'warn', title: 'Firmware / fwupd', subtitle: 'Hardware updates', size: '156 MB', sizeBytes: 163577856, files: 6, path: '~/.cache/fwupd, /var/cache/fwupd',
          warning: 'Do not clean while a firmware update is pending a reboot.' }
    ]
},
{
    id: 'logs', title: 'System Logs & Journals', shortTitle: 'System Logs',
    icon: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M14 3H7a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V8z"/><path d="M14 3v5h5"/><path d="M9 13h6M9 17h4"/></svg>',
    items: [
        { id: 'journal', risk: 'warn', title: 'Systemd Journal', subtitle: 'Keeps the newest 100 MB', size: '420 MB', sizeBytes: 440401920, files: 12, path: 'journalctl --vacuum-size=100M',
          warning: 'Older system logs are deleted. You lose the history needed to investigate past boots and crashes.' },
        { id: 'archived-logs', risk: 'warn', title: 'Archived Logs', subtitle: '*.gz, *.1 files', size: '180 MB', sizeBytes: 188743680, files: 89, path: '/var/log/*.gz, *.1, *.old',
          warning: 'Rotated logs are gone for good. Keep them if you need to investigate an earlier problem.' },
        { id: 'crash-reports', risk: 'warn', title: 'Crash Reports', subtitle: 'Crash dumps', size: '32 MB', sizeBytes: 33554432, files: 5, path: '/var/crash/*.crash',
          warning: 'Crash reports that were not sent yet are lost.' }
    ]
},
{
    id: 'containers', advanced: true, title: 'Modern Package Formats', shortTitle: 'Flatpak / Snap / Docker',
    icon: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M21 16V8a2 2 0 0 0-1-1.73l-7-4a2 2 0 0 0-2 0l-7 4A2 2 0 0 0 3 8v8a2 2 0 0 0 1 1.73l7 4a2 2 0 0 0 2 0l7-4A2 2 0 0 0 21 16z"/><polyline points="3.27 6.96 12 12.01 20.73 6.96"/><line x1="12" y1="22.08" x2="12" y2="12"/></svg>',
    items: [
        { id: 'flatpak', risk: 'warn', title: 'Flatpak Unused Runtimes', subtitle: 'Unused runtimes', size: '800 MB', sizeBytes: 838860800, files: 6, path: 'flatpak uninstall --unused',
          warning: 'Runtimes are downloaded again when an app needs them.' },
        { id: 'snap', risk: 'warn', title: 'Snap Old Versions', subtitle: 'Backup versions', size: '320 MB', sizeBytes: 335544320, files: 8, path: 'snap remove --revision',
          warning: 'Without old revisions you cannot roll back a broken snap update.' },
        { id: 'flatpak-appdata', title: 'Flatpak App Caches', subtitle: 'Per-app cache dirs', size: '2.4 GB', sizeBytes: 2576980378, files: 5130, path: '~/.var/app/*/cache' },
        { id: 'docker', risk: 'danger', title: 'Docker / Podman Leftovers', subtitle: 'Containers, images', size: '1.2 GB', sizeBytes: 1288490188, files: 18, path: 'docker / podman system prune -f',
          warning: 'Stopped containers, unused networks, dangling images and build cache are deleted. Volumes are kept. Check docker ps -a first.' }
    ]
},
{
    id: 'dev-caches', title: 'Developer Caches', shortTitle: 'Developer Caches',
    icon: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><polyline points="16 18 22 12 16 6"/><polyline points="8 6 2 12 8 18"/></svg>',
    items: [
        { id: 'npm', risk: 'warn', title: 'Node.js / NPM / Yarn', subtitle: 'Package cache', size: '340 MB', sizeBytes: 356515840, files: 1245, path: '~/.npm/_cacache, ~/.cache/yarn',
          warning: 'Packages are downloaded again on the next install. Offline installs fail until then.' },
        { id: 'pip', risk: 'warn', title: 'Python / PIP', subtitle: 'Pip cache', size: '128 MB', sizeBytes: 134217728, files: 234, path: '~/.cache/pip',
          warning: 'Wheels are downloaded or rebuilt again on the next install.' },
        { id: 'cargo', risk: 'warn', title: 'Go / Cargo (Rust)', subtitle: 'Build caches', size: '890 MB', sizeBytes: 933232640, files: 3456, path: '~/.cargo/registry/cache, ~/.cache/go-build',
          warning: 'Crates are downloaded again and Go rebuilds from scratch. Offline builds fail until then.' },
        { id: 'jvm-caches', risk: 'warn', title: 'Gradle / Maven', subtitle: 'JVM build caches', size: '7.6 GB', sizeBytes: 8160437862, files: 21480, path: '~/.gradle/caches, ~/.m2/repository',
          warning: '~/.m2 also holds artifacts you built with mvn install. Those cannot be downloaded again.' },
        { id: 'js-stores', risk: 'warn', title: 'pnpm / Bun / Yarn Stores', subtitle: 'JavaScript package stores', size: '0 B', sizeBytes: 0, files: 0, path: '~/.local/share/pnpm/store, ~/.bun/install/cache, ~/.yarn/berry/cache',
          warning: 'Packages are downloaded again on the next install. Offline installs fail until then.' },
        { id: 'go-cargo-src', risk: 'warn', title: 'Go Modules / Cargo Sources', subtitle: 'Downloaded module sources', size: '0 B', sizeBytes: 0, files: 0, path: '~/go/pkg/mod, ~/.cargo/git, ~/.cargo/registry/src',
          warning: 'Go modules and Cargo sources are downloaded again on the next build. Offline builds fail until then.' },
        { id: 'conda-pkgs', title: 'Conda Package Archives', subtitle: 'Downloaded .conda and .tar.bz2 files', size: '0 B', sizeBytes: 0, files: 0, path: '~/miniconda3/pkgs, ~/anaconda3/pkgs, ~/.conda/pkgs' },
        { id: 'mobile-dev', risk: 'warn', title: 'Android / Flutter / Gradle', subtitle: 'SDK caches and wrapper downloads', size: '0 B', sizeBytes: 0, files: 0, path: '~/.android/cache, ~/.pub-cache/hosted, ~/.gradle/wrapper/dists',
          warning: 'Packages and Gradle versions are downloaded again on the next build. Offline builds fail until then.' },
        { id: 'other-dev-caches', risk: 'warn', title: 'NuGet / Ivy / Ruby / Terraform', subtitle: 'Other package caches', size: '0 B', sizeBytes: 0, files: 0, path: '~/.nuget/packages, ~/.ivy2/cache, gem cache, ~/.terraform.d/plugin-cache',
          warning: 'Packages are downloaded again on the next install. Offline installs fail until then.' }
    ]
},
{
    id: 'privacy', title: 'Privacy & User Traces', shortTitle: 'Privacy & Traces',
    icon: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M3 6h18M8 6V4h8v2M6 6l1 14h10l1-14"/><path d="M10 11v5M14 11v5"/></svg>',
    items: [
        { id: 'trash', risk: 'warn', title: 'Trash Bin', subtitle: 'Deleted files', size: '340 MB', sizeBytes: 356515840, files: 87, path: '~/.local/share/Trash',
          warning: 'Everything in the Trash is deleted permanently.' },
        { id: 'external-trash', risk: 'warn', title: 'External Drive Trash', subtitle: 'Mounted disks & partitions', size: '1.2 GB', sizeBytes: 1288490188, files: 214, path: '/media/*/*/.Trash-<uid>',
          warning: 'Trash folders on mounted drives are deleted permanently.' },
        { id: 'recent', title: 'Recent Documents', subtitle: 'recently-used.xbel', size: '2 MB', sizeBytes: 2097152, files: 1, path: '~/.local/share/recently-used.xbel' },
        { id: 'clipboard', risk: 'warn', title: 'Clipboard History', subtitle: 'Klipper, GPaste, cliphist, Clipman', size: '4 MB', sizeBytes: 4194304, files: 1, path: 'clipboard manager history files',
          warning: 'Copied passwords and text are gone. The clipboard manager may still hold items in memory until it restarts.' },
        { id: 'desktop-shortcuts', title: 'Broken .desktop Links', subtitle: 'Non-working entries', size: '1 MB', sizeBytes: 1048576, files: 12, path: '~/.local/share/applications' },
        { id: 'shell-history', risk: 'warn', title: 'Shell & Console History', subtitle: 'Bash, Zsh, Fish, Python, MySQL', size: '0 B', sizeBytes: 0, files: 0, path: '~/.bash_history, ~/.zsh_history, ~/.python_history',
          warning: 'Commands you typed in terminals are forgotten. Open terminals write their history again when they close, so close them first.' },
        { id: 'session-logs', title: 'Desktop Session Logs', subtitle: '.xsession-errors, Xorg logs', size: '0 B', sizeBytes: 0, files: 0, path: '~/.xsession-errors, ~/.local/share/xorg/*.log' },
        { id: 'activity-history', risk: 'warn', title: 'Activity History', subtitle: 'KDE recent documents, Zeitgeist', size: '0 B', sizeBytes: 0, files: 0, path: '~/.local/share/RecentDocuments, ~/.local/share/zeitgeist',
          warning: 'Recently used files and apps disappear from launchers and file pickers. Log out and back in afterwards.' },
        { id: 'deep-junk', title: 'Leftover System Files', subtitle: 'Thumbs.db, .DS_Store, desktop.ini', size: '0 B', sizeBytes: 0, files: 0, path: '~ (deep scan, hidden folders skipped)' },
        { id: 'deep-backup', risk: 'warn', title: 'Old Backup & Temp Files', subtitle: 'file~, *.bak, *.tmp unused for 7 days', size: '0 B', sizeBytes: 0, files: 0, path: '~ (deep scan, hidden folders skipped)',
          warning: 'Searches your whole home folder for backup copies (file~, .bak) and temporary files (.tmp) that were not used for 7 days. Check the list with a Dry Run first: a .bak file can be the only copy of something you need.' }
    ]
},
{
    id: 'browsers', title: 'Web Browsers', shortTitle: 'Web Browsers',
    icon: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="9"/><path d="M3 12h18M12 3a15 15 0 0 1 0 18M12 3a15 15 0 0 0 0 18"/></svg>',
    items: [
        { id: 'browser-cache', title: 'Browser Cache', subtitle: 'Cached pages & images only', size: '780 MB', sizeBytes: 817889280, files: 3245, path: 'Firefox, Chrome, Chromium, Brave, Vivaldi, Edge, Opera, GNOME Web, Falkon, Konqueror' },
        { id: 'browser-history', risk: 'warn', title: 'Browsing History', subtitle: 'Visited pages and downloads list', size: '0 B', sizeBytes: 0, files: 0, path: 'Firefox, Chrome, Chromium, Brave, Vivaldi, Edge, Opera, GNOME Web, Falkon, Konqueror',
          warning: 'Visited pages and the downloads list are deleted. Bookmarks are kept. Browsers that are open are skipped, so close them first.' },
        { id: 'browser-cookies', risk: 'warn', title: 'Cookies', subtitle: 'Website logins and preferences', size: '0 B', sizeBytes: 0, files: 0, path: 'Firefox, Chrome, Chromium, Brave, Vivaldi, Edge, Opera, GNOME Web, Falkon, Konqueror',
          warning: 'You are signed out of every website and their settings are forgotten. Browsers that are open are skipped, so close them first.' },
        { id: 'browser-session', risk: 'warn', title: 'Open Tabs & Sessions', subtitle: 'Restored windows and tabs', size: '0 B', sizeBytes: 0, files: 0, path: 'Firefox, Chrome, Chromium, Brave, Vivaldi, Edge, Opera, GNOME Web, Falkon',
          warning: 'Tabs and windows from your last session can no longer be restored. Browsers that are open are skipped, so close them first.' },
        { id: 'browser-forms', risk: 'warn', title: 'Form History', subtitle: 'Text typed into web forms', size: '0 B', sizeBytes: 0, files: 0, path: 'Firefox, Chrome, Chromium, Brave, Vivaldi, Edge, Opera',
          warning: 'Suggestions for text you typed into web forms are deleted. Saved addresses and cards are kept. Browsers that are open are skipped.' },
        { id: 'browser-passwords', risk: 'danger', title: 'Saved Passwords', subtitle: 'Logins stored in the browser', size: '0 B', sizeBytes: 0, files: 0, path: 'Firefox, Chrome, Chromium, Brave, Vivaldi, Edge, Opera',
          warning: 'Every password saved in these browsers is deleted for good. Export them or make sure they are synced before you continue.' },
        { id: 'browser-sitedata', risk: 'warn', title: 'Site Data', subtitle: 'Local storage and databases of websites', size: '0 B', sizeBytes: 0, files: 0, path: 'Firefox, Chrome, Chromium, Brave, Vivaldi, Edge, Opera, GNOME Web, Falkon, Konqueror',
          warning: 'Websites forget what they stored on this computer: offline data, some logins and settings. Extension data is kept. Browsers that are open are skipped.' },
        { id: 'browser-vacuum', title: 'Optimize Browser Databases', subtitle: 'Compact SQLite files, nothing is deleted', size: '0 B', sizeBytes: 0, files: 0, path: 'places.sqlite, History, Cookies, Web Data' }
    ]
},
{
    id: 'apps', title: 'Applications', shortTitle: 'Applications',
    icon: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="3" width="7" height="7" rx="1.5"/><rect x="14" y="3" width="7" height="7" rx="1.5"/><rect x="3" y="14" width="7" height="7" rx="1.5"/><rect x="14" y="14" width="7" height="7" rx="1.5"/></svg>',
    items: [
        { id: 'chat-apps', risk: 'warn', title: 'Chat Applications', subtitle: 'Discord, Telegram, Slack', size: '850 MB', sizeBytes: 891289600, files: 1287, path: 'Discord, Slack, Telegram caches',
          warning: 'Close these apps first. Cached media has to be downloaded again.' },
        { id: 'electron-apps', risk: 'warn', title: 'Electron App Caches', subtitle: 'Signal, Element, Teams, Obsidian, Notion and more', size: '0 B', sizeBytes: 0, files: 0, path: '~/.config/*/Cache, Code Cache, GPUCache',
          warning: 'Close these apps first. They rebuild their caches on the next start.' },
        { id: 'ide-cache', title: 'IDE / Editor Cache', subtitle: 'VS Code, JetBrains', size: '420 MB', sizeBytes: 440401920, files: 4521, path: '~/.config/Code/Cache, ~/.cache/JetBrains' },
        { id: 'steam-shader', risk: 'warn', title: 'Steam / Proton Shaders', subtitle: 'Shader cache only', size: '11.4 GB', sizeBytes: 12240635494, files: 8342, path: '~/.steam/.../shadercache',
          warning: 'Close Steam first. Games stutter until their shaders are rebuilt.' },
        { id: 'game-logs', title: 'Game Launcher Logs', subtitle: 'Steam web cache, logs, Minecraft logs', size: '0 B', sizeBytes: 0, files: 0, path: '~/.local/share/Steam/logs, ~/.minecraft/logs' },
        { id: 'wine', risk: 'warn', title: 'Wine Temp Files', subtitle: 'Temp folders in ~/.wine', size: '1.8 GB', sizeBytes: 1932735283, files: 2764, path: '~/.wine/drive_c/.../Temp',
          warning: 'Close all Wine programs first. A running installer may break.' },
        { id: 'legacy-plugins', title: 'Flash & Java Plugin Caches', subtitle: 'Leftovers of old browser plugins', size: '0 B', sizeBytes: 0, files: 0, path: '~/.adobe, ~/.macromedia, ~/.java/deployment/cache' }
    ]
},
{
    id: 'custom', title: 'Custom Cleaners', shortTitle: 'Custom Cleaners', custom: true,
    icon: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M14 3v4a1 1 0 0 0 1 1h4"/><path d="M17 21H7a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h7l5 5v11a2 2 0 0 1-2 2z"/><path d="M10 13l-2 2 2 2M14 13l2 2-2 2"/></svg>',
    items: []
},
{
    id: 'vm-containers', advanced: true, title: 'Virtual Machines & Containers', shortTitle: 'VM & Containers',
    icon: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect x="2" y="3" width="20" height="14" rx="2"/><line x1="8" y1="21" x2="16" y2="21"/><line x1="12" y1="17" x2="12" y2="21"/></svg>',
    items: [
        { id: 'libvirt-images', risk: 'danger', title: 'QEMU / KVM / libvirt', subtitle: 'Disk images, snapshots', size: '2.4 GB', sizeBytes: 2576980377, files: 8, path: '/var/lib/libvirt/images',
          warning: 'These are whole virtual machines. Delete them from virt-manager.' },
        { id: 'virtualbox', risk: 'danger', title: 'VirtualBox / VMware', subtitle: 'Unused disk remnants', size: '680 MB', sizeBytes: 713031680, files: 24, path: '~/.config/VirtualBox',
          warning: 'Virtual disks hold whole machines. Remove them from the VirtualBox or VMware manager.' }
    ]
},
{
    id: 'diagnostics', advanced: true, title: 'Diagnostics & Error Reports', shortTitle: 'Diagnostics',
    icon: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M10.29 3.86L1.82 18a2 2 0 0 0 1.71 3h16.94a2 2 0 0 0 1.71-3L13.71 3.86a2 2 0 0 0-3.42 0z"/><line x1="12" y1="9" x2="12" y2="13"/><line x1="12" y1="17" x2="12.01" y2="17"/></svg>',
    items: [
        { id: 'abrt-apport', title: 'ABRT / Apport Reports', subtitle: 'System crash reports', size: '420 MB', sizeBytes: 440401920, files: 34, path: '/var/spool/apport' },
        { id: 'core-dumps', title: 'Core Dumps', subtitle: 'Memory dump files', size: '890 MB', sizeBytes: 933232640, files: 12, path: '/var/lib/systemd/coredump' }
    ]
},
{
    id: 'build-traces', advanced: true, title: 'Build & Software Traces', shortTitle: 'Build Traces',
    icon: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z"/><polyline points="14 2 14 8 20 8"/><line x1="9" y1="15" x2="15" y2="15"/></svg>',
    items: [
        { id: 'flatpak-orphans', risk: 'danger', title: 'Flatpak / Snap Leftovers', subtitle: 'Removed app data', size: '420 MB', sizeBytes: 440401920, files: 18, path: '~/.var/app, ~/snap',
          warning: 'Deletes the settings and saved data of apps that are no longer installed. Reinstalled apps start from scratch.' },
        { id: 'ccache', risk: 'warn', title: 'CCache / Build Caches', subtitle: 'Build caches', size: '1.1 GB', sizeBytes: 1181116006, files: 2456, path: '~/.cache/ccache, ~/.ccache',
          warning: 'The next C/C++ builds are slower until the cache fills again.' }
    ]
},
{
    id: 'network-traces', advanced: true, title: 'Network & Security Traces', shortTitle: 'Network Traces',
    icon: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M4 15s1-1 4-1 5 2 8 2 4-1 4-1V3s-1 1-4 1-5-2-8-2-4 1-4 1z"/><line x1="4" y1="22" x2="4" y2="15"/></svg>',
    items: [
        { id: 'cups-spool', risk: 'warn', title: 'Printer Queue (CUPS)', subtitle: 'Pending print jobs', size: '48 MB', sizeBytes: 50331648, files: 12, path: 'cancel -a -x',
          warning: 'All pending print jobs are cancelled.' },
        { id: 'dns-cache', title: 'DNS Cache', subtitle: 'Remembered website addresses', size: '0 B', sizeBytes: 0, files: 0, path: 'resolvectl flush-caches' },
        { id: 'samba-cache', risk: 'warn', title: 'Samba / Network', subtitle: 'Network file traces', size: '64 MB', sizeBytes: 67108864, files: 24, path: '/var/cache/samba',
          warning: 'Samba keeps state databases here. Deleting them can break shares.' }
    ]
},
{
    id: 'desktop-caches', advanced: true, title: 'Desktop, Audio & Environment', shortTitle: 'Desktop & Audio',
    icon: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect x="2" y="4" width="20" height="14" rx="2"/><line x1="8" y1="20" x2="16" y2="20"/><line x1="12" y1="18" x2="12" y2="20"/></svg>',
    items: [
        { id: 'pipewire', title: 'PipeWire / PulseAudio', subtitle: 'Audio server caches', size: '32 MB', sizeBytes: 33554432, files: 8, path: '~/.cache/pipewire' },
        { id: 'plasmashell', risk: 'warn', title: 'Plasma / Desktop', subtitle: 'Desktop UI cache', size: '124 MB', sizeBytes: 130023424, files: 87, path: '~/.cache/plasmashell*',
          warning: 'The desktop may look wrong until you log out and back in.' },
        { id: 'icon-cache', title: 'Icon Cache', subtitle: 'Icon cache files', size: '56 MB', sizeBytes: 58720256, files: 234, path: '~/.cache/icon-cache.kcache' }
    ]
},
{
    id: 'kernel', advanced: true, title: 'Kernel & Boot Cleanup', shortTitle: 'Kernel / Boot',
    icon: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect x="4" y="4" width="16" height="16" rx="2"/><rect x="9" y="9" width="6" height="6"/><path d="M9 1v3M15 1v3M9 20v3M15 20v3M20 9h3M20 14h3M1 9h3M1 14h3"/></svg>',
    items: [
        { id: 'old-kernels', risk: 'danger', title: 'Old Kernel Images', subtitle: 'Keeps running + newest', size: '540 MB', sizeBytes: 566231040, files: 4, path: 'apt purge / dnf remove / /usr/lib/modules',
          warning: 'Only the running kernel and the newest one are kept. If the newest kernel does not boot, you have no older one to fall back to.' },
        { id: 'grub-leftovers', risk: 'danger', title: 'GRUB / Boot Leftovers', subtitle: 'Bootloader files', size: '8 MB', sizeBytes: 8388608, files: 12, path: '/boot/grub',
          warning: 'Deleting bootloader files can make the system unbootable.' },
        { id: 'snapshots', risk: 'danger', title: 'System Snapshots', subtitle: 'Timeshift / Snapper / BTRFS', size: '6.2 GB', sizeBytes: 6657199308, files: 38, path: '/timeshift, /.snapshots',
          warning: 'Snapshots are your way back after a failed update. Delete them only from Timeshift or Snapper.' },
        { id: 'kdump', risk: 'warn', title: 'Kdump & Dumps', subtitle: 'Old kernel memory dumps', size: '640 MB', sizeBytes: 671088640, files: 8, path: '/var/crash/<timestamp>',
          warning: 'Kernel dumps are needed to debug kernel panics.' },
        { id: 'kdump-config', risk: 'warn', title: 'Kdump Configurations', subtitle: 'Old kdump versions', size: '12 MB', sizeBytes: 12582912, files: 4, path: '/var/lib/kdump',
          warning: 'kdump stops working if the files for the running kernel are removed.' }
    ]
}
];

const TOOLS = [
    { id: 'trim', title: 'SSD TRIM Optimization', subtitle: 'fstrim maintenance', action: 'RUN', root: true, labels: ['Status', 'Trimmed'],
        icon: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M13 2L3 14h9l-1 8 10-12h-9l1-8z"/></svg>',
        result: { title: 'TRIM Complete', sub: 'Unused blocks were reported to your SSDs.' } },
{ id: 'duplicates', title: 'Duplicate Files', subtitle: 'Find duplicate copies in your home folder', action: 'SCAN', cancellable: true, labels: ['Wasted', 'Copies'],
    icon: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect x="9" y="9" width="13" height="13" rx="2"/><path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1"/></svg>',
    result: { title: 'Duplicate Scan Complete', sub: 'Report only. Nothing was deleted.' } },
{ id: 'big-files', title: 'Large File Analyzer', subtitle: 'Files over 50 MB in your home folder', action: 'SCAN', cancellable: true, labels: ['Total', 'Files'],
    icon: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M21 21H3V3"/><path d="M7 14l3-3 4 4 5-6"/></svg>',
    result: { title: 'Large File Report', sub: 'Report only. Nothing was deleted.' } },
{ id: 'file-search', title: 'File Search', subtitle: 'Find files by name, type, size and date', action: 'OPEN', opens: 'search', labels: ['Found', 'Files'],
    icon: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><circle cx="11" cy="11" r="7"/><path d="M21 21l-4.35-4.35"/></svg>',
    result: { title: 'File Search', sub: '' } },
{ id: 'leftovers', title: 'Leftover App Folders', subtitle: 'Folders left behind by removed programs', action: 'SCAN', cancellable: true, labels: ['Total', 'Folders'],
    icon: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/><circle cx="11.5" cy="13.5" r="2.5"/><path d="M13.3 15.3L16 18"/></svg>',
    result: { title: 'Leftover Folder Report', sub: 'Report only. Nothing was deleted.' } },
{ id: 'snapd-purge', title: 'Remove Snapd', subtitle: 'Purge snapd from the system', action: 'PURGE', danger: true, root: true, labels: ['Status', 'Removed'],
    warning: 'Every installed snap is removed first, together with its data in ~/snap, then snapd itself is purged and blocked from reinstalling. On Ubuntu this also removes Firefox and Thunderbird, since they ship as snaps. Export bookmarks and passwords first and reinstall them from apt or a PPA afterwards. Only apt-based systems are supported.',
    icon: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M3 6h18"/><path d="M8 6V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2"/><path d="M19 6l-1 14a2 2 0 0 1-2 2H8a2 2 0 0 1-2-2L5 6"/><path d="M10 11v6M14 11v6"/></svg>',
    result: { title: 'Snapd Removed', sub: 'snapd purged and pinned against reinstall.' } },
{ id: 'shred', title: 'Secure Delete', subtitle: 'Shred / Wipe — unrecoverable', action: 'RUN', danger: true, pickFiles: true, cancellable: true, labels: ['Status', 'Shredded'],
    warning: 'Files are overwritten in place and cannot be recovered by any tool. There is no undo. On SSDs and copy-on-write filesystems (Btrfs, ZFS) older copies of the data may survive anyway, so encrypt sensitive data instead of relying on this.',
    icon: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M12 2v6M12 22v-6"/><circle cx="12" cy="12" r="4"/><path d="M4.9 4.9l4.2 4.2M14.9 14.9l4.2 4.2M19.1 4.9l-4.2 4.2M9.1 14.9l-4.2 4.2"/></svg>',
    result: { title: 'Secure Delete Complete', sub: 'Selected files were overwritten and deleted.' } },
{ id: 'shred-folder', title: 'Shred Folder', subtitle: 'Wipe a whole folder — unrecoverable', action: 'RUN', danger: true, pickFolder: true, cancellable: true, labels: ['Status', 'Shredded'],
    warning: 'Every file in the folder you pick is overwritten and deleted, then the folder is removed. Nothing can be recovered. On SSDs and copy-on-write filesystems (Btrfs, ZFS) older copies of the data may survive anyway.',
    icon: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/><path d="M9 12l6 6M15 12l-6 6"/></svg>',
    result: { title: 'Secure Delete Complete', sub: 'The folder was overwritten and deleted.' } },
{ id: 'wipe-free', title: 'Wipe Free Space', subtitle: 'Make deleted files unrecoverable', action: 'RUN', danger: true, pickFolder: true, cancellable: true, labels: ['Wiped', 'Status'],
    warning: 'The free space of every drive you tick is filled with random data and then released, so files deleted earlier cannot be recovered. This can take a long time and each drive is full while it runs, so close other programs first. On SSDs use TRIM instead: wiping wears the drive and cannot reach every block.',
    icon: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><ellipse cx="12" cy="5" rx="8" ry="3"/><path d="M4 5v14c0 1.7 3.6 3 8 3s8-1.3 8-3V5"/><path d="M8 13l3 3 5-6"/></svg>',
    result: { title: 'Free Space Wiped', sub: 'Files deleted earlier on this drive can no longer be recovered.' } }
];

CATEGORIES.forEach(function(c) { c.allItems = c.items.slice(); });

function getAllItems() { return CATEGORIES.flatMap(c => c.items); }
function getKnownItems() { return CATEGORIES.flatMap(c => c.allItems); }
function visibleCategories() { return CATEGORIES.filter(function(c) { return c.items.length > 0; }); }
function listCategories() { return CATEGORIES.filter(function(c) { return c.allItems.length > 0; }); }
function isTarget(item) { return (settings.targets || []).indexOf(item.id) !== -1; }
function categoryTotal(cat) { return cat.items.reduce((s, i) => s + (i.error || !isTarget(i) ? 0 : i.sizeBytes), 0); }
function categoryFiles(cat) { return cat.items.reduce((s, i) => s + (i.error || !isTarget(i) ? 0 : (i.files || 0)), 0); }
function hasJunk(item) { return !item.error && (item.sizeBytes > 0 || item.files > 0); }
function areasLabel(n) { return t('{n} areas', { n: fmt(n), count: n }); }
function secondsLabel(sec) { return t('{n}s', { n: numberFormat(1).format(Number(sec)) }); }
function itemsLabel(n) { return t('{n} items', { n: fmt(n), count: n }); }
function itemSizeLabel(item) {
    if (item.sizeBytes > 0) return humanSize(item.sizeBytes);
    if (item.files > 0) return itemsLabel(item.files);
    return t('clean');
}
function humanSize(bytes) {
    if (!bytes || bytes === 0) return '0 B';
    const units = ['B', 'KiB', 'MiB', 'GiB', 'TiB'];
    let i = 0, v = bytes;
    while (v >= 1024 && i < units.length - 1) { v /= 1024; i++; }
    const digits = v >= 10 ? 0 : 1;
    return numberFormat(digits).format(v) + ' ' + units[i];
}
function escapeHtml(value) {
    return String(value == null ? '' : value).replace(/[&<>"']/g, function(c) {
        return { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c];
    });
}
function errorMessage(e) {
    return (e && e.message) ? e.message : String(e);
}
const ERROR_TEXT = {
    'invalid': 'That request is not valid',
    'protected': 'This is protected so the system keeps working',
    'missing': 'It is no longer there',
    'not-elevated': 'Root access is needed for this',
    'unsupported': 'Not supported on this system',
    'changed': 'It changed in the meantime. Refresh and try again',
    'exists': 'It already exists',
    'denied': 'Permission denied',
    'appopen': 'Close the app first, then try again',
    'helper-lost': 'Root access ended. Unlock again to continue',
    'offline': 'No internet connection',
    'bad-reply': 'The root helper did not answer. Try again',
    'empty': 'The root helper did not answer. Try again',
    'failed': 'It did not work',
    'stopped': 'Stopped',
    'cancelled': 'Stopped',
    'unsafe-location': 'That location is not safe to use',
    'bad-name': 'That name is not valid',
    'system': 'System entries can only be switched off'
};
function friendlyError(msg) {
    msg = String(msg || '');
    if (Object.prototype.hasOwnProperty.call(ERROR_TEXT, msg)) return t(ERROR_TEXT[msg]);
    if (msg.indexOf('protected:') === 0) return t('{name} is protected so the system keeps working', { name: msg.slice(10) });
    const tool = /^(\S+) not found$/.exec(msg);
    if (tool) return t('{name} is not installed', { name: tool[1] });
    return msg;
}
const NUMBER_FORMATS = new Map();
function numberFormat(digits) {
    const key = localeTag() + '|' + (digits === undefined ? '' : digits);
    let nf = NUMBER_FORMATS.get(key);
    if (!nf) {
        const opts = digits === undefined ? undefined : { minimumFractionDigits: digits, maximumFractionDigits: digits };
        try { nf = new Intl.NumberFormat(localeTag(), opts); } catch (e) { nf = new Intl.NumberFormat('en', opts); }
        NUMBER_FORMATS.set(key, nf);
    }
    return nf;
}
const fmt = n => numberFormat().format(Number(n));
const sleep = ms => new Promise(r => setTimeout(r, ms));

let audioCtx = null;
let masterGain = null;
let noiseBuffer = null;
function soundVolume() {
    const v = Number(settings && settings.volume);
    return isFinite(v) ? Math.max(0, Math.min(100, v)) / 100 : 0.7;
}
function soundEnabled() {
    return settings && settings.sound !== false && soundVolume() > 0;
}
function ensureAudio() {
    if (!audioCtx) {
        try {
            audioCtx = new (window.AudioContext || window.webkitAudioContext)();
            masterGain = audioCtx.createGain();
            masterGain.gain.value = soundVolume();
            const limiter = audioCtx.createDynamicsCompressor();
            limiter.threshold.value = -10;
            limiter.knee.value = 6;
            limiter.ratio.value = 12;
            limiter.attack.value = 0.003;
            limiter.release.value = 0.2;
            masterGain.connect(limiter);
            limiter.connect(audioCtx.destination);
        } catch (e) { audioCtx = null; }
    }
    if (audioCtx && audioCtx.state === 'suspended') audioCtx.resume().catch(function() {});
    return audioCtx;
}
function applyVolume() {
    if (masterGain && audioCtx) masterGain.gain.setTargetAtTime(soundVolume(), audioCtx.currentTime, 0.02);
}
function tone(freq, at, dur, o) {
    o = o || {};
    const ctx = audioCtx;
    if (!ctx) return;
    try {
        const t0 = ctx.currentTime + (at || 0);
        const osc = ctx.createOscillator();
        const gain = ctx.createGain();
        osc.type = o.type || 'sine';
        osc.frequency.setValueAtTime(freq, t0);
        if (o.to) osc.frequency.exponentialRampToValueAtTime(o.to, t0 + (o.glide || dur));
        if (o.detune) osc.detune.value = o.detune;
        const vol = o.vol || 0.05;
        const attack = o.attack || 0.006;
        gain.gain.setValueAtTime(0.0001, t0);
        gain.gain.exponentialRampToValueAtTime(vol, t0 + attack);
        gain.gain.exponentialRampToValueAtTime(0.0001, t0 + dur);
        let node = osc;
        if (o.lowpass) {
            const f = ctx.createBiquadFilter();
            f.type = 'lowpass';
            f.frequency.value = o.lowpass;
            osc.connect(f);
            node = f;
        }
        node.connect(gain);
        gain.connect(masterGain);
        osc.start(t0);
        osc.stop(t0 + dur + 0.05);
    } catch (e) {}
}
function whoosh(at, dur, from, to, vol) {
    const ctx = audioCtx;
    if (!ctx) return;
    try {
        if (!noiseBuffer) {
            noiseBuffer = ctx.createBuffer(1, ctx.sampleRate, ctx.sampleRate);
            const data = noiseBuffer.getChannelData(0);
            for (let i = 0; i < data.length; i++) data[i] = Math.random() * 2 - 1;
        }
        const t0 = ctx.currentTime + (at || 0);
        const src = ctx.createBufferSource();
        src.buffer = noiseBuffer;
        src.loop = true;
        const f = ctx.createBiquadFilter();
        f.type = 'bandpass';
        f.Q.value = 1.4;
        f.frequency.setValueAtTime(from, t0);
        f.frequency.exponentialRampToValueAtTime(to, t0 + dur);
        const gain = ctx.createGain();
        gain.gain.setValueAtTime(0.0001, t0);
        gain.gain.exponentialRampToValueAtTime(vol || 0.04, t0 + dur * 0.4);
        gain.gain.exponentialRampToValueAtTime(0.0001, t0 + dur);
        src.connect(f);
        f.connect(gain);
        gain.connect(masterGain);
        src.start(t0);
        src.stop(t0 + dur + 0.05);
    } catch (e) {}
}
function sfx(play) {
    if (!soundEnabled() || !ensureAudio()) return;
    play();
}
function beep(freq, dur, type, vol) {
    sfx(function() { tone(freq, 0, dur || 0.08, { type: type || 'sine', vol: vol || 0.06 }); });
}
const SFX = {
    open: function() {
        sfx(function() {
            const ctx = audioCtx;
            const t0 = ctx.currentTime + 0.05;
            const hit = 0.42;
            const bell = function(freq, at, dur, pan, vol) {
                const start = t0 + at;
                const car = ctx.createOscillator();
                const mod = ctx.createOscillator();
                const depth = ctx.createGain();
                const amp = ctx.createGain();
                car.type = 'sine';
                mod.type = 'sine';
                car.frequency.value = freq;
                mod.frequency.value = freq * 3.53;
                depth.gain.setValueAtTime(freq * 2.2, start);
                depth.gain.exponentialRampToValueAtTime(freq * 0.04, start + dur * 0.6);
                amp.gain.setValueAtTime(0.0001, start);
                amp.gain.exponentialRampToValueAtTime(vol, start + 0.008);
                amp.gain.exponentialRampToValueAtTime(vol * 0.35, start + 0.25);
                amp.gain.exponentialRampToValueAtTime(0.0001, start + dur);
                mod.connect(depth);
                depth.connect(car.frequency);
                car.connect(amp);
                let out = amp;
                if (ctx.createStereoPanner) {
                    const p = ctx.createStereoPanner();
                    p.pan.value = pan;
                    amp.connect(p);
                    out = p;
                }
                out.connect(masterGain);
                car.start(start);
                mod.start(start);
                car.stop(start + dur + 0.05);
                mod.stop(start + dur + 0.05);
            };
            whoosh(0, hit + 0.12, 260, 5200, 0.1);
            tone(92, hit, 0.55, { type: 'sine', to: 46, glide: 0.4, vol: 0.5, attack: 0.004 });
            [[293.66, -0.35], [440, 0.3], [659.25, -0.15], [830.61, 0.4], [1108.73, -0.05]].forEach(function(n, i) {
                bell(n[0], hit + i * 0.055, 1.9 - i * 0.15, n[1], 0.13 - i * 0.016);
            });
            tone(1661.2, hit + 0.3, 1.3, { type: 'sine', vol: 0.028, attack: 0.25 });
            tone(1664.9, hit + 0.3, 1.3, { type: 'sine', vol: 0.028, attack: 0.25 });
            whoosh(hit + 0.05, 0.9, 6000, 2400, 0.03);
        });
    },
    scanStart: function() {
        sfx(function() {
            whoosh(0, 0.45, 500, 3000, 0.035);
            tone(440, 0, 0.22, { type: 'triangle', to: 880, glide: 0.18, vol: 0.05 });
            tone(1320, 0.16, 0.25, { type: 'sine', vol: 0.035 });
        });
    },
    scanTick: function() {
        sfx(function() { tone(1480, 0, 0.07, { type: 'sine', vol: 0.022 }); tone(2220, 0.03, 0.06, { type: 'sine', vol: 0.012 }); });
    },
    scanEnd: function(found) {
        sfx(function() {
            const notes = found ? [659.25, 830.61, 987.77, 1318.5] : [783.99, 1046.5, 1567.98];
            notes.forEach(function(f, i) { tone(f, i * 0.09, 0.55, { type: 'triangle', vol: 0.05, lowpass: 3500 }); });
            tone(notes[notes.length - 1] * 2, notes.length * 0.09, 0.6, { type: 'sine', vol: 0.018 });
        });
    },
    cleanStart: function() {
        sfx(function() {
            tone(150, 0, 0.35, { type: 'sine', to: 55, glide: 0.3, vol: 0.14 });
            whoosh(0, 0.5, 2600, 400, 0.04);
            tone(587.33, 0.05, 0.2, { type: 'triangle', vol: 0.035 });
        });
    },
    cleanTick: function() {
        sfx(function() { whoosh(0, 0.18, 1800, 600, 0.025); tone(880, 0, 0.08, { type: 'triangle', vol: 0.025 }); });
    },
    cleanEnd: function() {
        sfx(function() {
            [523.25, 659.25, 783.99].forEach(function(f, i) { tone(f, i * 0.08, 0.3, { type: 'triangle', vol: 0.045, lowpass: 3200 }); });
            [523.25, 659.25, 783.99, 1046.5].forEach(function(f) { tone(f, 0.28, 1.2, { type: 'triangle', vol: 0.032, lowpass: 2800, attack: 0.02 }); });
            tone(2093, 0.3, 0.9, { type: 'sine', vol: 0.016 });
            whoosh(0.25, 0.7, 1200, 5000, 0.02);
        });
    },
    stop: function() {
        sfx(function() {
            tone(523.25, 0, 0.16, { type: 'square', vol: 0.03, lowpass: 1600 });
            tone(349.23, 0.11, 0.26, { type: 'square', vol: 0.03, lowpass: 1400, to: 261.63, glide: 0.22 });
        });
    },
    click: function() {
        sfx(function() { tone(1900, 0, 0.035, { type: 'sine', vol: 0.02 }); tone(950, 0, 0.03, { type: 'triangle', vol: 0.012 }); });
    },
    toggle: function(on) {
        sfx(function() {
            tone(on ? 880 : 1320, 0, 0.06, { type: 'sine', vol: 0.03 });
            tone(on ? 1320 : 880, 0.05, 0.08, { type: 'sine', vol: 0.03 });
        });
    },
    panel: function() {
        sfx(function() { whoosh(0, 0.22, 700, 2200, 0.018); });
    },
    toolStart: function() {
        sfx(function() { tone(660, 0, 0.12, { type: 'triangle', vol: 0.04 }); tone(990, 0.07, 0.14, { type: 'triangle', vol: 0.035 }); });
    },
    toolDone: function() {
        sfx(function() { [783.99, 1174.66].forEach(function(f, i) { tone(f, i * 0.1, 0.45, { type: 'triangle', vol: 0.045, lowpass: 3400 }); }); });
    },
    notify: function() {
        sfx(function() { tone(1318.5, 0, 0.25, { type: 'sine', vol: 0.03 }); tone(1760, 0.08, 0.35, { type: 'sine', vol: 0.025 }); });
    },
    error: function() {
        sfx(function() {
            tone(233.08, 0, 0.14, { type: 'sawtooth', vol: 0.03, lowpass: 900 });
            tone(196, 0.15, 0.22, { type: 'sawtooth', vol: 0.03, lowpass: 800 });
        });
    }
};
function playScanStart()  { SFX.scanStart(); }
function playScanEnd(found) { SFX.scanEnd(found !== false); }
function playCleanStart() { SFX.cleanStart(); }
function playCleanEnd()   { SFX.cleanEnd(); }
function playStop()       { SFX.stop(); }

const root = document.documentElement;
const BLUE_GLOW = [88, 156, 246];
const RED_GLOW = [255, 59, 76];
const BLUE_COUNTER = [217, 233, 255];
const RED_COUNTER = [255, 226, 229];
const GREEN_GLOW = [95, 211, 154];
const GREEN_COUNTER = [159, 240, 195];
const lerp = function(a, b, t) { return a + (b - a) * t; };
const lerpColor = function(c1, c2, t) {
    return [
        Math.round(lerp(c1[0], c2[0], t)),
        Math.round(lerp(c1[1], c2[1], t)),
        Math.round(lerp(c1[2], c2[2], t))
    ];
};
function setAccent(t) {
    t = Math.max(0, Math.min(1, t));
    const g = lerpColor(BLUE_GLOW, RED_GLOW, t);
    const c = lerpColor(BLUE_COUNTER, RED_COUNTER, t);
    root.style.setProperty('--glow-rgb', g.join(', '));
    root.style.setProperty('--counter-color', 'rgb(' + c.join(', ') + ')');
}
function setAccentGreen() {
    root.style.setProperty('--glow-rgb', GREEN_GLOW.join(', '));
    root.style.setProperty('--counter-color', 'rgb(' + GREEN_COUNTER.join(', ') + ')');
}
function setAccentAmber() {
    root.style.setProperty('--glow-rgb', '240, 180, 90');
    root.style.setProperty('--counter-color', 'rgb(255, 230, 180)');
}
function resetAccent() {
    root.style.setProperty('--glow-rgb', BLUE_GLOW.join(', '));
    root.style.setProperty('--counter-color', 'rgb(' + BLUE_COUNTER.join(', ') + ')');
}

const app             = document.getElementById('app');
const splash          = document.getElementById('splash');
const scanBtn         = document.getElementById('scanBtn');
const counter         = document.getElementById('counter');
const statusEl        = document.getElementById('status');
const hintEl          = document.getElementById('hint');
const actionsList     = document.getElementById('actionsList');
const settingsBody    = document.getElementById('settingsBody');
const toolsList       = document.getElementById('toolsList');
const settingsBtn     = document.getElementById('settingsBtn');
const toolsBtn        = document.getElementById('toolsBtn');
const closeSettingsBtn = document.getElementById('closeSettings');
const closeToolsBtn   = document.getElementById('closeTools');
const saveIndicator   = document.getElementById('saveIndicator');
const toastStack      = document.getElementById('toastStack');
const exitBtn         = document.getElementById('exitBtn');
const bellBtn         = document.getElementById('bellBtn');
const bellBadge       = document.getElementById('bellBadge');
const notifBackdrop   = document.getElementById('notifBackdrop');
const notifList       = document.getElementById('notifList');
const notifCount      = document.getElementById('notifCount');
const notifClear      = document.getElementById('notifClear');
const confirmModal    = document.getElementById('confirmModal');
const confirmListEl   = document.getElementById('confirmList');
const cancelCleanBtn  = document.getElementById('cancelClean');
const confirmCleanBtn = document.getElementById('confirmClean');
const resultModal     = document.getElementById('resultModal');
const resultIcon      = document.getElementById('resultIcon');
const resultTitle     = document.getElementById('resultTitle');
const resultSub       = document.getElementById('resultSub');
const statFreed       = document.getElementById('statFreed');
const statFiles       = document.getElementById('statFiles');
const statTime        = document.getElementById('statTime');
const statFreedLabel  = document.getElementById('statFreedLabel');
const statFilesLabel  = document.getElementById('statFilesLabel');
const closeResultBtn  = document.getElementById('closeResult');
const detailModal     = document.getElementById('detailModal');
const detailIconEl    = document.getElementById('detailIcon');
const detailTitleEl   = document.getElementById('detailTitle');
const detailSubEl     = document.getElementById('detailSub');
const detailSubListEl = document.getElementById('detailSubList');
const closeDetailBtn  = document.getElementById('closeDetail');
const cleanThisBtn    = document.getElementById('cleanThis');
const diskFreeEl      = document.getElementById('diskFree');
const diskTotalEl     = document.getElementById('diskTotal');
const diskFillEl      = document.getElementById('diskFill');
const toolConfirmModal = document.getElementById('toolConfirmModal');
const toolConfirmTitle = document.getElementById('toolConfirmTitle');
const toolConfirmText  = document.getElementById('toolConfirmText');
const cancelToolBtn    = document.getElementById('cancelTool');
const confirmToolBtn   = document.getElementById('confirmTool');
const resultOutput     = document.getElementById('resultOutput');
const resultIssues     = document.getElementById('resultIssues');
const confirmTextEl    = document.getElementById('confirmText');
const confirmWarningsEl = document.getElementById('confirmWarnings');
const confirmAckRow    = document.getElementById('confirmAckRow');
const confirmAck       = document.getElementById('confirmAck');
const rootChip         = document.getElementById('rootChip');
const listTabs         = document.getElementById('listTabs');
const resultFilesEl    = document.getElementById('resultFiles');
const resultActionBtn  = document.getElementById('resultAction');
const segBar           = document.getElementById('segBar');
const heroPct          = document.getElementById('heroPct');
const heroSize         = document.getElementById('heroSize');
const heroTime         = document.getElementById('heroTime');
const safetyRow        = document.getElementById('safetyRow');
const mainAction       = document.getElementById('mainAction');
const stepsEl          = document.getElementById('steps');
const navHome          = document.getElementById('navHome');

let counterShown = 0;
let counterTarget = 0;
let counterRaf = 0;
let counterLast = 0;
function paintCounter(s) {
    if (counter.textContent === s) return;
    counter.textContent = s;
    counter.className = s.length >= 11 ? 'counter xxlong' : s.length >= 8 ? 'counter xlong' : s.length >= 7 ? 'counter long' : 'counter';
}
function counterTick(now) {
    const dt = counterLast ? Math.min(.1, (now - counterLast) / 1000) : .016;
    counterLast = now;
    const k = 1 - Math.exp(-dt / .28);
    counterShown += (counterTarget - counterShown) * k;
    if (Math.abs(counterTarget - counterShown) < .5) counterShown = counterTarget;
    paintCounter(fmt(Math.round(counterShown)));
    if (counterShown !== counterTarget) counterRaf = requestAnimationFrame(counterTick);
    else { counterRaf = 0; counterLast = 0; }
}
function setCounter(text) {
    const s = String(text);
    const numeric = /^[\d.,\s\u00a0\u202f']+$/.test(s);
    const value = numeric ? Number(s.replace(/[^\d]/g, '')) : NaN;
    if (numeric && !isNaN(value) && heroReady && !reduceMotion) {
        counterTarget = value;
        if (!counterRaf) counterRaf = requestAnimationFrame(counterTick);
    } else {
        if (counterRaf) { cancelAnimationFrame(counterRaf); counterRaf = 0; counterLast = 0; }
        counterShown = counterTarget = numeric && !isNaN(value) ? value : 0;
        paintCounter(s);
    }
    renderHero();
}

const THEMES = [
    ['blue', '#5b8dff'], ['cyan', '#5ccfff'], ['violet', '#a78bfa'], ['pink', '#ff3d95'], ['red', '#f0364a'],
    ['amber', '#d97757'], ['gold', '#ffc24d'], ['green', '#4ade80']
];
function applyTheme() {
    const name = settings && THEMES.some(function(th) { return th[0] === settings.theme; }) ? settings.theme : 'blue';
    root.dataset.theme = name;
    document.querySelectorAll('.theme-card').forEach(function(d) { d.classList.toggle('on', d.dataset.theme === name); });
}
let themeFadeTimer = null;
function setTheme(name) {
    settings.theme = name;
    if (!reduceMotion) {
        root.classList.add('theme-fade');
        clearTimeout(themeFadeTimer);
        themeFadeTimer = setTimeout(function() { root.classList.remove('theme-fade'); }, 500);
    }
    applyTheme();
    if (!persistSettings()) showToast('Could not save', true);
}
const THEME_NAMES = { blue: 'Blue', cyan: 'Cyan', violet: 'Violet', pink: 'Pink', red: 'Red', amber: 'Amber', gold: 'Gold', green: 'Green' };
function renderThemeGrid() {
    const grid = document.getElementById('themeGrid');
    const current = (settings && settings.theme) || 'blue';
    grid.innerHTML = THEMES.map(function(th, i) {
        return '<button type="button" class="theme-card theme-dot-host' + (current === th[0] ? ' on' : '') + '" data-theme="' + th[0] + '" style="--i:' + i + ';--sw:' + th[1] + '">' +
            '<span class="tc-swatch"></span><span class="tc-name">' + escapeHtml(t(THEME_NAMES[th[0]])) + '</span></button>';
    }).join('');
}

let activeCatId = null;
let heroReady = false;
let heroTick = null;
let heroElapsed = 0;
let segKey = '';
function heroCategories() {
    const cats = getScanCategories();
    return cats.length > 0 ? cats : listCategories().filter(function(c) { return c.items.length > 0; });
}
function heroStart() {
    return state === 'cleaning' ? cleanStartTime : scanStartTime;
}
function updateHeroTime() {
    if (isBusy()) heroElapsed = (Date.now() - heroStart()) / 1000;
    heroTime.textContent = heroElapsed > 0 ? secondsLabel(heroElapsed) : '—';
}
const sideStats = document.getElementById('sideStats');
function renderSideStats() {
    const h = loadHistory();
    const html = '<div class="ss-row"><span>' + escapeHtml(t('Last clean')) + '</span><b>' +
        escapeHtml(h.cleans > 0 ? formatTime(new Date(h.last)) + ' · ' + humanSize(h.lastBytes) : t('Never')) + '</b></div>' +
        '<div class="ss-row"><span>' + escapeHtml(t('Total freed')) + '</span><b class="ss-total">' + escapeHtml(humanSize(h.totalBytes)) + '</b></div>';
    if (sideStats.innerHTML !== html) {
        const first = !sideStats.innerHTML;
        sideStats.innerHTML = html;
        if (!first) sideStats.querySelectorAll('b').forEach(function(b) { restartAnim(b, 'flash'); });
    }
}
function renderSafety() {
    renderSideStats();
    const chips = [];
    chips.push(settings.protect
        ? ['ok', t('Protected'), t('Protect System Files')]
        : ['danger', t('Unprotected'), t('Protect System Files')]);
    if (settings.dryRun) chips.push(['info', t('Dry Run'), t('Dry Run') + ': ' + t('Report what would be removed, delete nothing')]);
    else if (settings.backup) chips.push(['info', t('Backup'), t('Backup Before Delete') + ': ' + t('Move files to a backup folder instead of deleting')]);
    const html = chips.map(function(c) {
        return '<button type="button" class="safe-chip ' + c[0] + '" data-tip="' + escapeHtml(c[2]) + '"><span class="dot"></span>' + escapeHtml(c[1]) + '</button>';
    }).join('');
    if (safetyRow.innerHTML !== html) safetyRow.innerHTML = html;
}
const reduceMotion = !!(window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches);
const segState = {};
let segOrder = [];
let segRaf = 0;
let segLast = 0;
let activeSince = 0;
let heroMax = 0;
let heroPrevState = 'idle';
let cleaningCats = null;
let pctTarget = 0;
let pctShown = 0;
function segEstimate(now) {
    const t = Math.max(0, now - activeSince) / 1000;
    return 1 - Math.exp(-t / 1.4);
}
function segTick(now) {
    const dt = segLast ? Math.min(.1, (now - segLast) / 1000) : .016;
    segLast = now;
    const busy = isBusy();
    const est = segEstimate(now);
    let moving = busy;
    segOrder.forEach(function(id) {
        const st = segState[id];
        if (!st || !st.el) return;
        let tgt = st.tgt;
        if (st.live === 'scan') tgt = .06 + .86 * est;
        else if (st.live === 'clean') tgt = st.from * (1 - .92 * est);
        if (st.startAt && now < st.startAt) { moving = true; return; }
        const k = 1 - Math.exp(-dt / (st.live ? .22 : .32));
        const next = reduceMotion ? tgt : st.cur + (tgt - st.cur) * k;
        st.cur = Math.abs(tgt - next) < .0015 ? tgt : next;
        if (st.cur !== tgt) moving = true;
        st.fill.style.transform = 'scaleY(' + st.cur.toFixed(4) + ')';
        st.el.style.setProperty('--v', st.cur.toFixed(4));
    });
    let pt = pctTarget;
    if (busy && pctLive) pt = Math.min(99, (pctLive.index + (pctLive.est ? est : 0)) / pctLive.count * 100);
    const pk = 1 - Math.exp(-dt / .25);
    pctShown = reduceMotion ? pt : pctShown + (pt - pctShown) * pk;
    if (Math.abs(pt - pctShown) < .2) pctShown = pt; else moving = true;
    const label = Math.round(pctShown) + '%';
    if (heroPct.textContent !== label) heroPct.textContent = label;
    segRaf = moving ? requestAnimationFrame(segTick) : 0;
    if (!segRaf) segLast = 0;
}
function sizeSegments() {
    const n = segOrder.length;
    if (!n) return;
    const cs = getComputedStyle(segBar);
    const inner = segBar.clientWidth - parseFloat(cs.paddingLeft) - parseFloat(cs.paddingRight);
    if (inner <= 0) return;
    const gap = n > 18 ? 2 : n > 12 ? 3 : 4;
    const w = Math.max(3, Math.floor((inner - gap * (n - 1)) / n));
    segBar.style.columnGap = gap + 'px';
    segBar.style.gridTemplateColumns = 'repeat(' + n + ', ' + w + 'px)';
}
if (typeof ResizeObserver === 'function') new ResizeObserver(sizeSegments).observe(segBar);
function ensureSegLoop() {
    if (!segRaf) segRaf = requestAnimationFrame(segTick);
}
let pctLive = null;
function renderHero() {
    if (!heroReady) return;
    const cats = heroCategories();
    const key = cats.map(function(c) { return c.id; }).join(',') + '|' + currentLang;
    if (key !== segKey) {
        segKey = key;
        segBar.innerHTML = cats.map(function(c, i) {
            return '<div class="seg" data-cat="' + c.id + '" style="--i:' + i + '" data-tip="' + escapeHtml(t(c.shortTitle)) + '"><div class="seg-fill"></div></div>';
        }).join('');
        segOrder = cats.map(function(c) { return c.id; });
        sizeSegments();
        segBar.querySelectorAll('.seg').forEach(function(el) {
            const old = segState[el.dataset.cat];
            const st = { el: el, fill: el.firstChild, cur: old ? old.cur : 0, tgt: 0, live: null, from: 0, startAt: 0 };
            st.fill.style.transform = 'scaleY(' + st.cur + ')';
            el.style.setProperty('--v', st.cur);
            segState[el.dataset.cat] = st;
        });
    }
    const busy = isBusy();
    const now = performance.now();
    const activeIndex = cats.findIndex(function(c) { return c.id === activeCatId; });
    const liveMax = cats.reduce(function(m, c) { return Math.max(m, categoryTotal(c)); }, 0);
    if (state !== 'cleaning' || heroMax === 0) heroMax = liveMax;
    const enteringDone = state === 'done' && heroPrevState !== 'done';
    if ((state === 'scanning' || state === 'cleaning') && heroPrevState !== state) pctShown = 0;
    cats.forEach(function(c, i) {
        const st = segState[c.id];
        if (!st) return;
        const el = st.el;
        const bytes = categoryTotal(c);
        const junk = c.scanned && !c.error && (bytes > 0 || categoryFiles(c) > 0);
        const risky = junk && c.items.some(function(it) { return it.risk === 'danger' && isTarget(it) && hasJunk(it); });
        const height = junk ? (heroMax > 0 ? Math.max(.16, Math.min(1, bytes / heroMax)) : .5) : (c.scanned && !c.error ? .1 : 0);
        let live = null;
        let tgt = 0;
        if (state === 'scanning') {
            if (i === activeIndex) live = 'scan';
            else tgt = c.scanned ? 1 : 0;
        } else if (state === 'cleaning') {
            if (i === activeIndex) live = 'clean';
            else tgt = height;
        } else if (state === 'done') {
            tgt = 1;
        } else {
            tgt = height;
        }
        if (live && st.live !== live) st.from = Math.max(st.cur, .1);
        st.live = live;
        st.tgt = tgt;
        st.startAt = enteringDone ? now + i * 55 : (state === 'done' ? st.startAt : 0);
        el.classList.toggle('active', !!live);
        el.classList.toggle('junk', state !== 'scanning' && state !== 'done' && junk && !risky);
        el.classList.toggle('risky', state !== 'scanning' && state !== 'done' && risky);
        el.classList.toggle('clean', state !== 'scanning' && state !== 'done' && c.scanned && !junk && !c.error);
    });
    heroPrevState = state;
    segBar.classList.toggle('running', busy);
    segBar.classList.toggle('cleaning', state === 'cleaning');
    segBar.classList.toggle('done', state === 'done');
    pctLive = null;
    if (state === 'scanning' && cats.length > 0) {
        pctLive = { index: Math.max(0, activeIndex < 0 ? cats.filter(function(c) { return c.scanned; }).length : activeIndex), count: cats.length, est: activeIndex >= 0 };
    } else if (state === 'cleaning' && cleaningCats && cleaningCats.length > 0) {
        const ci = cleaningCats.indexOf(activeCatId);
        pctLive = { index: Math.max(0, ci), count: cleaningCats.length, est: ci >= 0 };
    }
    pctTarget = (state === 'found' || state === 'done') ? 100 : 0;
    ensureSegLoop();
    const scanned = cats.some(function(c) { return c.scanned; });
    const total = getActiveItems().reduce(function(sum, i) { return sum + (i.sizeBytes || 0); }, 0);
    heroSize.textContent = scanned ? humanSize(total) : '—';
    if (busy && !heroTick) heroTick = setInterval(updateHeroTime, 200);
    if (!busy && heroTick) { clearInterval(heroTick); heroTick = null; }
    if (state === 'idle' && !scanned) heroElapsed = 0;
    updateHeroTime();
    renderSafety();
    renderSteps();
    renderMainAction();
}
function renderSteps() {
    const stage = state === 'done' ? 4 : (state === 'cleaning' || state === 'backing-up') ? 3 : state === 'found' ? 2 : 1;
    stepsEl.querySelectorAll('.step').forEach(function(el) {
        const n = Number(el.dataset.step);
        el.classList.toggle('done', n < stage);
        el.classList.toggle('current', n === stage);
    });
    stepsEl.querySelectorAll('.step-line').forEach(function(el, i) {
        el.classList.toggle('done', i + 2 <= stage);
    });
}
function renderMainAction() {
    let key = 'Start scan';
    let tone = '';
    if (isBusy()) { key = 'Stop'; tone = 'stop'; }
    else if (state === 'found') { key = settings.dryRun ? 'Review and check' : 'Review and clean'; tone = 'clean'; }
    else if (state === 'done') { key = 'Scan again'; tone = 'done'; }
    const label = t(key);
    const changed = mainAction.textContent !== label;
    if (changed) mainAction.textContent = label;
    ['stop', 'clean', 'done'].forEach(function(c) { mainAction.classList.toggle(c, c === tone); });
    if (changed && heroReady) restartAnim(mainAction, 'swap');
}

const BUILD = 'B19';
const SETTINGS_KEY = 'hansCleaner.settings.v16';
const LEGACY_SETTINGS_KEY = 'hansCleaner.settings.v15';
const HISTORY_KEY = 'hansCleaner.history.v1';
let customLoaded = false;
let customInfo = { folder: '', files: 0, items: [], issues: [] };
const MANUAL_ITEMS = ['grub-leftovers', 'snapshots', 'libvirt-images', 'virtualbox', 'samba-cache'];
const OPT_IN_ITEMS = ['locales', 'deep-backup', 'browser-history', 'browser-cookies', 'browser-session', 'browser-forms', 'browser-passwords', 'browser-sitedata', 'shell-history', 'activity-history',
    'app:neovim.swap', 'app:recoll.index', 'app:spotify.cache', 'app:lutris.cache', 'app:darktable.thumbnails'];
function selectedByDefault(item) {
    return item.risk !== 'danger' && MANUAL_ITEMS.indexOf(item.id) === -1 && OPT_IN_ITEMS.indexOf(item.id) === -1
        && String(item.id).indexOf('custom:bb-') !== 0;
}
function defaultTargets() {
    return getKnownItems().filter(selectedByDefault).map(function(i) { return i.id; });
}
function makeDefaultSettings() {
    return {
        targets: defaultTargets(),
        knownItems: getKnownItems().map(function(i) { return i.id; }),
        dryRun: false,
        backup: false,
        protect: true,
        sound: true,
        volume: 70,
        startPage: 'cleaning',
        diskMount: '/',
        alerts: true,
        alertCpu: 90,
        alertMem: 90,
        alertDisk: 90,
        cacheWarn: true,
        cacheWarnGB: 5,
        updateCheck: true,
        keepCookies: [],
        lastUpdateCheck: 0,
        language: 'auto',
        exclude: []
    };
}
let settings = makeDefaultSettings();
let isRoot = false;
let sysInfo = null;

function itemAvailable(item) {
    if (!sysInfo) return true;
    if ((sysInfo.absent || []).indexOf(item.id) !== -1) return false;
    const pm = sysInfo.package_manager;
    switch (item.id) {
        case 'apt-cache': return !!pm;
        case 'partial-pkg':
        case 'residual-config': return pm === 'apt' || pm === 'pacman';
        case 'orphans': return pm === 'apt' || pm === 'dnf' || pm === 'pacman';
        case 'old-kernels': return pm === 'apt' || pm === 'dnf' || pm === 'pacman' || pm === 'zypper';
        case 'snap': return !!sysInfo.has_snap;
        case 'flatpak': return !!sysInfo.has_flatpak;
        case 'docker': return !!sysInfo.has_containers;
        default: return true;
    }
}
function toolAvailable(tool) {
    if (!sysInfo) return true;
    if (tool.id === 'snapd-purge') return !!sysInfo.has_snap && sysInfo.package_manager === 'apt';
    return true;
}
function applyAvailability() {
    CATEGORIES.forEach(function(c) {
        c.items = c.allItems.filter(itemAvailable);
    });
}

function setRootState(value) {
    const was = isRoot;
    isRoot = !!value;
    rootChip.style.display = isRoot ? 'inline-flex' : 'none';
    if (isRoot && !was) {
        const stale = CATEGORIES.filter(function(cat) {
            return cat.error === 'denied' || cat.items.some(function(item) { return item.error === 'denied'; });
        });
        stale.forEach(function(cat) {
            cat.scanned = false;
            cat.error = null;
            cat.items.forEach(function(item) {
                if (item.error === 'denied') item.error = null;
            });
        });
        refreshCategoryButtons();
        if (stale.length > 0 && !isBusy()) rescanCategories(stale);
    }
    renderTools();
}
async function rescanCategories(cats) {
    if (!hasBridge()) return;
    for (let i = 0; i < cats.length; i++) {
        if (isBusy()) return;
        const cat = cats[i];
        markScanActive(cat.id);
        try {
            const results = await window.__TAURI__.core.invoke('scan_items', {
                ids: cat.items.map(function(it) { return it.id; }), exclude: settings.exclude || [], keepLocales: keepLocaleList(), keepCookies: settings.keepCookies || []
            });
            if (isBusy()) return;
            applyScanResults(cat, results);
        } catch (e) {
            cat.scanned = true;
            cat.error = 'unsupported';
        }
        updateCategoryButton(cat);
    }
    markScanActive(null);
    if (currentCategory && detailModal.classList.contains('show')) openDetail(currentCategory.id);
    if (state === 'idle' && getActiveItems().length > 0) enterFoundState();
}
function applyStaticI18n() {
    document.documentElement.lang = currentLang;
    document.querySelectorAll('[data-i18n]').forEach(function(el) { el.textContent = t(el.dataset.i18n); });
    document.querySelectorAll('[data-i18n-tip]').forEach(function(el) { el.setAttribute('data-tip', t(el.dataset.i18nTip)); });
    if (typeof sysState !== 'undefined' && app.classList.contains('sys-open') && typeof renderSysHeader === 'function') { renderSysHeader(); renderSys(); }
    document.querySelectorAll('[data-i18n-tip-right]').forEach(function(el) { el.setAttribute('data-tip-right', t(el.dataset.i18nTipRight)); });
}
function applyLanguage() {
    setLanguage(resolveLanguage(settings.language || 'auto', sysInfo && sysInfo.locale));
    applyStaticI18n();
    statusEl.textContent = t(statusKey);
    hintEl.textContent = t(hintKey, hintVars);
    renderCategories();
    renderSettings();
    renderTools();
    renderNotifications();
    updateDiskBar();
    if (currentCategory && detailModal.classList.contains('show')) openDetail(currentCategory.id);
}
async function loadSystemInfo() {
    if (!hasBridge()) return;
    try {
        sysInfo = await window.__TAURI__.core.invoke('get_system_info');
    } catch (e) {
        sysInfo = null;
        return;
    }
    if (resolveLanguage(settings.language || 'auto', sysInfo.locale) !== currentLang) {
        setLanguage(resolveLanguage(settings.language || 'auto', sysInfo.locale));
        applyStaticI18n();
        statusEl.textContent = t(statusKey);
        hintEl.textContent = t(hintKey, hintVars);
        renderNotifications();
        updateDiskBar();
    }
    const brandVersion = document.getElementById('brandVersion');
    if (brandVersion && sysInfo.version) brandVersion.textContent = 'Hans v' + sysInfo.version;
    applyCustom(sysInfo.custom);
    applyAvailability();
    reconcileTargets();
    renderCategories();
    renderSettings();
    setRootState(sysInfo.elevated);
    renderTools();
    loadFileManagerStatus();
    try {
        handleShredRequest(await window.__TAURI__.core.invoke('take_pending_shred'));
    } catch (e) {}
}
let fileManagerStatus = null;
async function loadFileManagerStatus() {
    if (!hasBridge()) return;
    try {
        fileManagerStatus = await window.__TAURI__.core.invoke('file_manager_status');
    } catch (e) {
        fileManagerStatus = null;
    }
    renderFileManagerRow();
}
const FILE_MANAGER_NAMES = { nautilus: 'Files', dolphin: 'Dolphin', nemo: 'Nemo', caja: 'Caja' };
function renderFileManagerRow() {
    const box = settingsBody.querySelector('#fileManagerRow');
    if (!box) return;
    const st = fileManagerStatus;
    const names = function(list) { return (list || []).map(function(m) { return FILE_MANAGER_NAMES[m] || m; }).join(', '); };
    const sub = !st ? t('Not available')
        : st.installed ? t('Added to: {list}', { list: names(st.managers) })
        : (st.available || []).length > 0 ? t('Found: {list}', { list: names(st.available) })
        : t('No supported file manager found');
    box.querySelector('small').textContent = sub;
    const btn = box.querySelector('.tool-tag');
    btn.textContent = t(st && st.installed ? 'REMOVE' : 'ADD');
    box.classList.toggle('disabled', !st || (!st.installed && (st.available || []).length === 0));
}
async function toggleFileManager() {
    if (!hasBridge() || !fileManagerStatus) return;
    const enable = !fileManagerStatus.installed;
    try {
        fileManagerStatus = await window.__TAURI__.core.invoke('set_file_manager_integration', { enable: enable, label: t('Shred with Hans Cleaner') });
        showToast(enable ? 'Added to the file manager menu' : 'Removed from the file manager menu', 'ok');
    } catch (e) {
        showToast(errorMessage(e), true);
    }
    renderFileManagerRow();
}

async function runRestore(btnEl) {
    if (btnEl.classList.contains('running')) return;
    btnEl.classList.add('running');
    const tag = btnEl.querySelector('.tool-tag');
    if (tag) tag.textContent = t('WORKING');
    try {
        const core = window.__TAURI__ && window.__TAURI__.core;
        if (!core || !core.invoke) throw new Error('bridge-missing');
        const list = await core.invoke('list_backups');
        if (!list || list.length === 0) {
            showToast('No backups found', 'warn');
            pushNotification('warn', 'No Backups', 'Nothing has been backed up yet.');
        } else {
            const latest = list[0];
            const parts = list.filter(function(b) { return b.name === latest.name; });
            let restored = 0;
            let failure = null;
            for (let i = 0; i < parts.length; i++) {
                try {
                    restored += await core.invoke('restore_backup', { name: parts[i].name, scope: parts[i].scope || 'user' });
                } catch (e) {
                    if (failure === null) failure = e;
                }
            }
            if (restored === 0 && failure !== null) throw failure;
            showToast(t('Restored {n} files', { n: fmt(restored), count: restored }));
            pushNotification('success', 'Restore Complete', t(parts.every(function(b) { return b.scope === 'system'; })
                ? '{n} system files restored from {name}. Existing files were not overwritten.'
                : '{n} files restored from {name}. Existing files were not overwritten.', { n: fmt(restored), count: restored, name: latest.name }));
            if (state === 'idle' || state === 'found') resetScan();
        }
    } catch (e) {
        const reason = errorMessage(e);
        showToast(reason, true);
        pushNotification('error', 'Restore Failed', reason);
    }
    btnEl.classList.remove('running');
    if (tag) tag.textContent = t('RESTORE');
}

async function requestRoot() {
    const btn = document.getElementById('rootBtn');
    if (btn && btn.classList.contains('running')) return;
    if (btn) {
        btn.classList.add('running');
        const tag = btn.querySelector('.tool-tag');
        if (tag) tag.textContent = t('WAITING');
    }
    try {
        const core = window.__TAURI__ && window.__TAURI__.core;
        if (!core || !core.invoke) throw new Error('bridge-missing');
        const granted = await core.invoke('request_privileges');
        setRootState(granted);
        if (granted) {
            showToast('Root access granted');
            pushNotification('success', 'Privileges Elevated', 'System areas are now included. Affected categories are being scanned again.');
        } else {
            showToast('Request denied', 'warn');
            pushNotification('warn', 'Request Denied', 'Root access was not granted. Some categories stay restricted.');
        }
    } catch (e) {
        setRootState(false);
        const reason = errorMessage(e);
        const messages = {
            'cancelled': ['Authentication cancelled', 'The password prompt was closed. Nothing changed.'],
            'not-authorized': ['Not authorized', 'Your account is not allowed to run administrative tasks.'],
            'no-agent': ['No password prompt available', 'No polkit authentication agent is running. Start Hans Cleaner with sudo, or log in to a full desktop session.'],
            'unsafe-location': ['Elevation failed', 'Root access needs a system-wide install. Reinstall Hans Cleaner without --user to clean system areas.'],
            'pkexec-missing': ['pkexec not found', 'Install polkit (pkexec), or start Hans Cleaner with sudo to clean system areas.'],
            'bridge-missing': ['Backend not available', 'The Rust bridge is not loaded.']
        };
        const m = messages[reason] || ['Elevation failed', reason];
        showToast(m[0], reason === 'cancelled' ? 'warn' : 'err', m[1]);
        pushNotification(reason === 'cancelled' ? 'warn' : 'error', m[0], m[1]);
    }
}

async function dropRoot() {
    const btn = document.getElementById('dropRootBtn');
    if (btn && btn.classList.contains('running')) return;
    if (isBusy()) {
        showToast('Wait for the current operation', 'warn');
        return;
    }
    if (btn) {
        btn.classList.add('running');
        const tag = btn.querySelector('.tool-tag');
        if (tag) tag.textContent = t('WORKING');
    }
    try {
        const core = window.__TAURI__ && window.__TAURI__.core;
        if (!core || !core.invoke) throw new Error('bridge-missing');
        await core.invoke('drop_privileges');
        if (sysInfo) sysInfo.elevated = false;
        setRootState(false);
        if (state === 'idle' || state === 'found' || state === 'done') resetScan();
        renderTools();
        showToast('Root access dropped', 'info');
        pushNotification('info', 'Root Access Dropped', 'System areas are locked again. Scan again to refresh the results.');
    } catch (e) {
        if (btn) {
            btn.classList.remove('running');
            const tag = btn.querySelector('.tool-tag');
            if (tag) tag.textContent = t('LOCK');
        }
        const reason = errorMessage(e);
        showToast(reason === 'running-as-root' ? 'Hans Cleaner was started as root. Restart it as your user to drop root access.' : reason, true);
    }
}

let presetTimer = null;
function savePreset() {
    clearTimeout(presetTimer);
    presetTimer = setTimeout(function() {
        if (!hasBridge()) return;
        window.__TAURI__.core.invoke('save_preset', { preset: {
            targets: settings.targets || [], exclude: settings.exclude || [], keepLocales: keepLocaleList(),
            keepCookies: settings.keepCookies || [], overwrite: !!settings.overwrite, backup: !!settings.backup
        } }).catch(function() {});
    }, 600);
}
function persistSettings() {
    try { localStorage.setItem(SETTINGS_KEY, JSON.stringify(settings)); savePreset(); return true; } catch (e) { return false; }
}
function loadSettings() {
    let saved = null;
    let migrated = false;
    try {
        const raw = localStorage.getItem(SETTINGS_KEY);
        if (raw) {
            saved = JSON.parse(raw);
        } else {
            const legacy = localStorage.getItem(LEGACY_SETTINGS_KEY);
            if (legacy) {
                saved = JSON.parse(legacy);
                const danger = new Set(getKnownItems().filter(function(i) { return i.risk === 'danger'; }).map(function(i) { return i.id; }));
                saved.targets = (saved.targets || []).filter(function(id) { return !danger.has(id); });
                migrated = true;
            }
        }
    } catch (e) {
        saved = null;
    }
    if (saved && typeof saved === 'object') {
        if (!Array.isArray(saved.knownItems)) saved.knownItems = [];
        if (!Array.isArray(saved.targets)) saved.targets = [];
        if (!Array.isArray(saved.exclude)) saved.exclude = [];
        if (!saved.langChosen) saved.language = 'auto';
        for (const k in saved) settings[k] = saved[k];
    }
    reconcileTargets();
    if (migrated) persistSettings();
}

function isCustomId(id) { return String(id).indexOf('custom:') === 0 || String(id).indexOf('app:') === 0; }
function reconcileTargets() {
    const known = getKnownItems();
    const allSet = new Set(known.map(function(i) { return i.id; }));
    const seen = new Set(settings.knownItems || []);
    const targets = new Set(settings.targets || []);
    known.forEach(function(item) {
        if (!seen.has(item.id) && selectedByDefault(item)) targets.add(item.id);
    });
    const keepCustom = !customLoaded;
    settings.targets = Array.from(targets).filter(function(id) { return allSet.has(id) || (keepCustom && isCustomId(id)); });
    settings.knownItems = known.map(function(i) { return i.id; }).concat(
        keepCustom ? (settings.knownItems || []).filter(isCustomId) : []);
}
function applyCustom(info) {
    if (!info) return;
    customInfo = info;
    customLoaded = true;
    [['custom', false], ['apps', true]].forEach(function(pair) {
        const cat = CATEGORIES.find(function(c) { return c.id === pair[0]; });
        if (!cat) return;
        if (!cat.staticItems) cat.staticItems = cat.allItems.filter(function(i) { return !isCustomId(i.id); });
        const old = {};
        cat.allItems.forEach(function(i) { old[i.id] = i; });
        const dynamic = (info.items || []).filter(function(i) { return !!i.builtin === pair[1]; }).map(function(i) {
            const prev = old[i.id];
            return {
                id: i.id, title: i.builtin ? i.cleaner + ' · ' + t(i.option) : i.title,
                subtitle: i.builtin ? t(i.subtitle || '') : (i.subtitle || i.cleaner), path: i.path,
                warning: i.warning ? (i.builtin ? t(i.warning) : i.warning) : undefined, risk: i.warning ? 'warn' : undefined,
                size: prev ? prev.size : '0 B', sizeBytes: prev ? prev.sizeBytes : 0, files: prev ? prev.files : 0,
                scanned: prev ? prev.scanned : undefined, error: prev ? prev.error : undefined
            };
        });
        cat.allItems = cat.staticItems.concat(dynamic);
        if (cat.allItems.length === 0) cat.scanned = false;
    });
}
function keepLocaleList() {
    const list = Array.isArray(settings.keepLocales) ? settings.keepLocales.slice() : [];
    const sys = detectSystemLanguage(sysInfo && sysInfo.locale);
    [sys, 'en'].forEach(function(code) {
        const base = String(code || '').split(/[-_.@]/)[0].toLowerCase();
        if (base && list.indexOf(base) === -1) list.push(base);
    });
    return list;
}

function loadHistory() {
    try {
        const h = JSON.parse(localStorage.getItem(HISTORY_KEY) || 'null');
        if (h && typeof h === 'object') return { last: h.last || 0, totalBytes: h.totalBytes || 0, cleans: h.cleans || 0, lastBytes: h.lastBytes || 0 };
    } catch (e) {}
    return { last: 0, totalBytes: 0, cleans: 0, lastBytes: 0 };
}
function recordHistory(bytes) {
    const h = loadHistory();
    h.last = Date.now();
    h.lastBytes = bytes;
    h.totalBytes += bytes;
    h.cleans += 1;
    try { localStorage.setItem(HISTORY_KEY, JSON.stringify(h)); } catch (e) {}
    if (typeof renderSideStats === 'function' && heroReady) renderSideStats();
}

let notifications = [];
let unreadCount = 0;
const NOTIF_ICONS = {
    info:    '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><line x1="12" y1="16" x2="12" y2="12"/><line x1="12" y1="8" x2="12.01" y2="8"/></svg>',
    success: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"><polyline points="20 6 9 17 4 12"/></svg>',
    warn:    '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M10.29 3.86L1.82 18a2 2 0 0 0 1.71 3h16.94a2 2 0 0 0 1.71-3L13.71 3.86a2 2 0 0 0-3.42 0z"/><line x1="12" y1="9" x2="12" y2="13"/><line x1="12" y1="17" x2="12.01" y2="17"/></svg>',
    error:   '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><line x1="15" y1="9" x2="9" y2="15"/><line x1="9" y1="9" x2="15" y2="15"/></svg>'
};
function formatTime(date) {
    const now = new Date();
    const diff = Math.floor((now - date) / 1000);
    if (diff < 5) return t('just now');
    let rtf = null;
    try { rtf = new Intl.RelativeTimeFormat(localeTag(), { numeric: 'always', style: 'short' }); } catch (e) {}
    const rel = function(value, unit, suffix) {
        return rtf ? rtf.format(-value, unit) : value + suffix + ' ago';
    };
    if (diff < 60) return rel(diff, 'second', 's');
    if (diff < 3600) return rel(Math.floor(diff / 60), 'minute', 'm');
    if (diff < 86400) return rel(Math.floor(diff / 3600), 'hour', 'h');
    return date.toLocaleDateString(localeTag());
}
function pushNotification(type, title, message, action) {
    notifications.unshift({ id: Date.now() + Math.random(), type: type, title: t(title), message: t(message), time: new Date(), read: false, action: action || null });
    if (notifications.length > 10) notifications = notifications.slice(0, 10);
    if (!app.classList.contains('notif-open')) unreadCount++;
    updateBellBadge();
    renderNotifications();
}
let lastUnread = 0;
function updateBellBadge() {
    if (unreadCount > 0) {
        bellBadge.textContent = unreadCount > 9 ? '9+' : unreadCount;
        bellBadge.classList.add('show');
        if (unreadCount > lastUnread) { restartAnim(bellBadge, 'pop'); restartAnim(bellBtn, 'ring'); }
    } else {
        bellBadge.classList.remove('show');
    }
    notifCount.textContent = notifications.length + (safetyNoteVisible ? 1 : 0);
    lastUnread = unreadCount;
}
const SAFETY_TITLE = 'Please read before you clean';
const SAFETY_LINES = [
    'Hans Cleaner deletes files for real. Most of what it removes is cache and leftovers that programs rebuild on their own, but some areas hold data you may still want.',
    'Read the list on the Review step before you press Clean. Items with a warning mark can sign you out of websites, empty your browser history, remove old kernels or delete program data.',
    'When you are not sure, turn on Backup Before Delete in Security. Backed up files can be restored later from Tools.',
    'Try Dry Run first: it shows what would be removed and deletes nothing.',
    'Close browsers and other programs before cleaning them. Programs that are open are skipped.',
    'Removing packages, stopping services, changing repositories and editing the hosts file change how your system works. Do them only when you know what they do.',
    'Shredded and overwritten files can never be recovered. Keep your own backups of important files.'
];
let safetyNoteVisible = false;
function safetyNoteHtml() {
    return '<div class="notif-item warn notice">' +
        '<div class="notif-item-icon">' + NOTIF_ICONS.warn + '</div>' +
        '<div class="notif-item-body">' +
        '<div class="notif-item-title">' + escapeHtml(t(SAFETY_TITLE)) + '</div>' +
        '<p class="notice-lead">' + escapeHtml(t(SAFETY_LINES[0])) + '</p>' +
        '<ul class="notice-list">' + SAFETY_LINES.slice(1).map(function(l) { return '<li>' + escapeHtml(t(l)) + '</li>'; }).join('') + '</ul>' +
        '</div></div>';
}
function renderNotifications() {
    if (notifications.length === 0 && !safetyNoteVisible) {
        notifList.innerHTML = '<div class="notif-empty">' +
        '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M18 8A6 6 0 0 0 6 8c0 7-3 9-3 9h18s-3-2-3-9"/><path d="M13.73 21a2 2 0 0 1-3.46 0"/></svg>' +
        '<p>' + t('No notifications yet') + '</p></div>';
        return;
    }
    notifList.innerHTML = (safetyNoteVisible ? safetyNoteHtml() : '') + notifications.map(function(n) {
        return '<div class="notif-item ' + n.type + '">' +
        '<div class="notif-item-icon">' + (NOTIF_ICONS[n.type] || NOTIF_ICONS.info) + '</div>' +
        '<div class="notif-item-body">' +
        '<div class="notif-item-title">' + escapeHtml(n.title) + '</div>' +
        '<div class="notif-item-msg">' + escapeHtml(n.message) + '</div>' +
        (n.action ? '<button type="button" class="mini-btn accent" style="margin-top:6px;align-self:flex-start" data-notif-action="' + escapeHtml(n.action) + '">' + escapeHtml(t('Scan now')) + '</button>' : '') +
        '<div class="notif-item-time">' + formatTime(n.time) + '</div>' +
        '</div></div>';
    }).join('');
}
function openNotifications() {
    renderNotifications();
    app.classList.add('notif-open');
    notifBackdrop.classList.add('show');
    unreadCount = 0;
    updateBellBadge();
}
function closeNotifications() {
    app.classList.remove('notif-open');
    notifBackdrop.classList.remove('show');
}
const updateState = { info: null, error: null, checking: false };
const cookieState = { hosts: null, loading: false, query: '', onlyKept: false };
const sysState = { proc: { mine: true, sort: 'cpu', dir: -1, rate: 2000 }, svc: { run: 'all', boot: 'all' }, mode: null, search: { q: { root: '~', name: '', ext: '', kind: 'files', size: '', age: '', hidden: false, adv: false, regex: false, caseSensitive: false, invert: false, empty: false, timeField: 'modified', readable: false, writable: false, executable: false, owner: '', group: '', asRoot: false }, running: false, result: null, sort: 'size', scanned: 0 }, tabs: { system: 'info', startup: 'apps', packages: 'list', services: 'system', pkgFilter: 'explicit' }, timer: null, data: {}, busy: {}, armed: null, hist: { cpu: [], mem: [], rx: [], tx: [], rd: [], wr: [], load: [], swap: [], cores: [] }, scale: {}, anim: 0 };
function leavePanels() {
    app.classList.remove('security-mode');
    if (app.classList.contains('settings-open')) {
        app.classList.remove('settings-open');
        saveSettings(false);
    }
    app.classList.remove('tools-open');
    app.classList.remove('theme-open');
    if (app.classList.contains('sys-open')) closeSys();
    if (app.classList.contains('notif-open')) closeNotifications();
}
function syncNav() {
    const panel = app.classList.contains('settings-open') ? (app.classList.contains('security-mode') ? securityBtn : settingsBtn)
        : app.classList.contains('tools-open') ? toolsBtn
        : app.classList.contains('theme-open') ? themeBtn
        : app.classList.contains('sys-open') ? (sysState.mode === 'search' ? toolsBtn : document.querySelector('.sys-nav[data-sys="' + sysState.mode + '"]'))
        : app.classList.contains('notif-open') ? bellBtn : navHome;
    [navHome, toolsBtn, settingsBtn, securityBtn, themeBtn, bellBtn].concat(Array.from(document.querySelectorAll('.sys-nav'))).forEach(function(b) { b.classList.toggle('on', b === panel); });
}
new MutationObserver(syncNav).observe(app, { attributes: true, attributeFilter: ['class'] });
navHome.addEventListener('click', leavePanels);
const themeBtn = document.getElementById('themeBtn');
const themeSaveIndicator = document.getElementById('themeSaveIndicator');
let themeSaveTimer = null;
function flashThemeSaved() {
    themeSaveIndicator.classList.add('show');
    clearTimeout(themeSaveTimer);
    themeSaveTimer = setTimeout(function() { themeSaveIndicator.classList.remove('show'); }, 1200);
}
themeBtn.addEventListener('click', function() {
    if (app.classList.contains('theme-open')) return;
    leavePanels();
    renderThemeGrid();
    app.classList.add('theme-open');
});
document.getElementById('themeGrid').addEventListener('click', function(e) {
    const card = e.target.closest('.theme-card');
    if (!card) return;
    setTheme(card.dataset.theme);
    flashThemeSaved();
});
bellBtn.addEventListener('click', function() {
    if (app.classList.contains('notif-open')) { closeNotifications(); return; }
    leavePanels();
    openNotifications();
});
notifBackdrop.addEventListener('click', closeNotifications);
notifClear.addEventListener('click', function() {
    notifications = [];
    safetyNoteVisible = false;
    unreadCount = 0;
    updateBellBadge();
    renderNotifications();
});

async function updateDiskBar() {
    try {
        const core = window.__TAURI__ && window.__TAURI__.core;
        if (!core || !core.invoke) throw new Error('bridge-missing');
        const d = await core.invoke('get_disk_usage', { path: settings.diskMount || '/' }).catch(function() { return core.invoke('get_disk_usage', {}); });
        const pct = d.total > 0 ? d.used / d.total : 0;
        diskFillEl.style.width = (pct * 100).toFixed(1) + '%';
        diskFillEl.className = 'disk-fill' + (pct >= 0.92 ? ' danger' : pct >= 0.8 ? ' warn' : '');
        diskFreeEl.textContent = t('{size} free', { size: humanSize(d.free) });
        diskTotalEl.textContent = humanSize(d.total);
    } catch (e) {
        diskFillEl.style.width = '0%';
        diskFreeEl.textContent = t('disk unavailable');
        diskTotalEl.textContent = '';
    }
}

function setTarget(id, on) {
    const set = new Set(settings.targets || []);
    if (on) set.add(id); else set.delete(id);
    settings.targets = Array.from(set);
    const el = settingsBody.querySelector('input[name="target"][value="' + id + '"]');
    if (el) el.checked = on;
    persistSettings();
    updateToggleStates();
    refreshCategoryButtons();
}

const ERROR_LABELS = {
    denied:    { tag: 'denied',    hint: 'needs root',        tone: 'error' },
    immutable: { tag: 'locked',    hint: 'immutable flag set', tone: 'error' },
    readonly:  { tag: 'read-only', hint: 'mounted read-only',  tone: 'error' },
    busy:      { tag: 'busy',      hint: 'in use',             tone: 'na' },
    missing:   { tag: 'n/a',       hint: 'not installed',      tone: 'na' },
    unsupported: { tag: 'n/a',     hint: 'not supported here', tone: 'na' },
    nogroup:   { tag: 'denied',    hint: 'join the docker group', tone: 'error' },
    stopped:   { tag: 'off',       hint: 'service not running', tone: 'na' },
    notimpl:   { tag: 'manual',    hint: 'not automated, use system tools', tone: 'na' },
    protected: { tag: 'blocked',   hint: 'blocked by safety guard', tone: 'na' },
    nobackup:  { tag: 'skipped',   hint: 'cannot be backed up', tone: 'na' },
    appopen:   { tag: 'open',      hint: 'close the app first', tone: 'error' }
};
function errorInfo(code) {
    const info = ERROR_LABELS[code] || { tag: 'n/a', hint: String(code), tone: 'na' };
    return { tag: t(info.tag), hint: t(info.hint), tone: info.tone };
}

function valueTone() {
    return (state === 'found' || state === 'cleaning') ? 'danger' : 'warn';
}
function updateCategoryButton(cat) {
    const btn = actionsList.querySelector('.action-btn[data-category="' + cat.id + '"]');
    if (!btn) return;
    const valueEl = btn.querySelector('.a-value');
    const before = valueEl.textContent;
    paintCategoryButton(cat, btn);
    if (before && valueEl.textContent !== before && !valueEl.classList.contains('idle')) {
        valueEl.classList.remove('pop');
        void valueEl.offsetWidth;
        valueEl.classList.add('pop');
    }
}
function paintCategoryButton(cat, btn) {
    const total = categoryTotal(cat);
    const count = categoryFiles(cat);
    const isEmpty = total === 0 && count === 0;
    const valueEl = btn.querySelector('.a-value');
    const subEl = btn.querySelector('.a-text small');
    const riskOn = cat.items.filter(function(i) { return i.risk && isTarget(i) && (i.risk === 'danger' || (cat.scanned && hasJunk(i))); });
    btn.classList.toggle('has-risk', riskOn.length > 0);
    btn.classList.toggle('has-danger', riskOn.some(function(i) { return i.risk === 'danger'; }));
    if (cat.items.length === 0) {
        const info = errorInfo('missing');
        valueEl.textContent = info.tag;
        valueEl.className = 'a-value ' + info.tone;
        subEl.textContent = areasLabel(cat.allItems.length) + ' · ' + info.hint;
        btn.classList.remove('cleaned');
        return;
    }
    if (cat.error) {
        const info = errorInfo(cat.error);
        valueEl.textContent = info.tag;
        valueEl.className = 'a-value ' + info.tone;
        subEl.textContent = areasLabel(cat.items.length) + ' · ' + info.hint;
        btn.classList.remove('cleaned');
        return;
    }
    if (!cat.scanned) {
        const selected = cat.items.some(function(i) { return (settings.targets || []).includes(i.id); });
        valueEl.textContent = '—';
        valueEl.className = 'a-value idle';
        subEl.textContent = areasLabel(cat.items.length) + ' · ' + t(selected ? 'not scanned' : 'none selected');
        btn.classList.remove('cleaned');
        return;
    }
    valueEl.textContent = isEmpty ? t('clean') : (total > 0 ? humanSize(total) : itemsLabel(count));
    valueEl.className = 'a-value ' + (isEmpty ? 'ok' : valueTone());
    subEl.textContent = areasLabel(cat.items.length) + ' · ' + t(isEmpty ? 'clean' : 'cleanable');
    btn.classList.toggle('cleaned', isEmpty);
}
function markScanActive(catId) {
    if ((catId || null) !== activeCatId) activeSince = performance.now();
    activeCatId = catId || null;
    renderHero();
    actionsList.querySelectorAll('.action-btn.scan-active').forEach(function(el) { el.classList.remove('scan-active'); });
    if (!catId) return;
    const cat = CATEGORIES.find(function(c) { return c.id === catId; });
    if (cat && !!cat.advanced !== (listGroup === 'advanced')) setListGroup(cat.advanced ? 'advanced' : 'basic');
    const btn = actionsList.querySelector('.action-btn[data-category="' + catId + '"]');
    if (!btn) return;
    btn.classList.add('scan-active');
    const top = btn.offsetTop - actionsList.offsetTop;
    if (top < actionsList.scrollTop || top + btn.offsetHeight > actionsList.scrollTop + actionsList.clientHeight) {
        actionsList.scrollTo({ top: Math.max(0, top - (actionsList.clientHeight - btn.offsetHeight) / 2), behavior: 'smooth' });
    }
}
function categoryButtonHtml(cat) {
    return '<button class="action-btn" data-category="' + cat.id + '">' +
    '<span class="a-icon">' + cat.icon + '</span>' +
    '<span class="a-text">' +
    '<strong>' + escapeHtml(t(cat.shortTitle)) + '</strong>' +
    '<small></small>' +
    '</span>' +
    '<span class="a-value"></span>' +
    '</button>';
}
function refreshCategoryButtons() {
    listCategories().forEach(updateCategoryButton);
    updateListTabs();
    renderHero();
    if (state === 'found') setCounter(fmt(getActiveItems().reduce(function(s, i) { return s + (i.files || 0); }, 0)));
}
let listGroup = 'basic';
let returnGroup = null;
function rememberGroup() {
    if (returnGroup === null) returnGroup = listGroup;
}
function restoreGroup() {
    if (returnGroup !== null) {
        const g = returnGroup;
        returnGroup = null;
        setListGroup(g);
    }
}
function groupCategories(group) {
    return listCategories().filter(function(c) { return !!c.advanced === (group === 'advanced'); });
}
function setListGroup(group) {
    if (group === listGroup) return;
    listGroup = group;
    renderCategories();
    actionsList.scrollTop = 0;
}
function updateListTabs() {
    const hasAdvanced = groupCategories('advanced').length > 0;
    listTabs.hidden = !hasAdvanced;
    if (!hasAdvanced && listGroup !== 'basic') { listGroup = 'basic'; renderCategories(); return; }
    listTabs.querySelectorAll('.list-tab').forEach(function(tab) {
        const group = tab.dataset.group;
        const cats = groupCategories(group);
        const scanned = cats.some(function(c) { return c.scanned; });
        const bytes = cats.reduce(function(sum, c) { return sum + categoryTotal(c); }, 0);
        const files = cats.reduce(function(sum, c) { return sum + categoryFiles(c); }, 0);
        const valueEl = tab.querySelector('.lt-value');
        valueEl.textContent = scanned ? (bytes > 0 ? humanSize(bytes) : files > 0 ? itemsLabel(files) : t('clean')) : fmt(cats.length);
        tab.classList.toggle('active', group === listGroup);
        tab.classList.toggle('has-junk', scanned && (bytes > 0 || files > 0));
        tab.setAttribute('aria-selected', group === listGroup ? 'true' : 'false');
    });
}
function renderCategories() {
    actionsList.innerHTML = groupCategories(listGroup).map(categoryButtonHtml).join('');
    actionsList.querySelectorAll('.action-btn').forEach(function(btn, i) {
        btn.style.setProperty('--i', i);
        btn.addEventListener('click', function() { openDetail(btn.dataset.category); });
    });
    listTabs.querySelectorAll('.lt-name').forEach(function(el) {
        el.textContent = t(el.parentNode.dataset.group === 'advanced' ? 'Advanced' : 'Basic');
    });
    refreshCategoryButtons();
}

function renderCategoryGroup(cat) {
    const allChecked = cat.items.every(function(i) { return settings.targets.includes(i.id); });
    return '<section class="setting-group" data-cat="' + cat.id + '">' +
    '<div class="group-head">' +
    '<h3>' + escapeHtml(t(cat.shortTitle)) + '</h3>' +
    '<button class="toggle-all ' + (allChecked ? 'all-on' : '') + '" type="button" data-cat="' + cat.id + '">' +
    t(allChecked ? 'DESELECT ALL' : 'SELECT ALL') +
    '</button>' +
    '</div>' +
    '<div class="btn-stack">' +
    cat.items.map(function(item) {
        return '<label class="option-row checkbox' + (item.risk ? ' risk-' + item.risk : '') + '">' +
        '<input type="checkbox" name="target" value="' + item.id + '">' +
        '<span class="indicator"></span>' +
        '<span class="opt-text">' +
        '<strong>' + escapeHtml(t(item.title)) + '</strong>' +
        '<small>' + escapeHtml(t(item.subtitle)) + '</small>' +
        '</span>' +
        '</label>';
    }).join('') +
    '</div>' +
    '</section>';
}
function renderExcludeList() {
    const list = settingsBody.querySelector('#excludeList');
    if (!list) return;
    const paths = settings.exclude || [];
    list.innerHTML = paths.length === 0
        ? '<div class="exclude-empty">' + t('Nothing excluded') + '</div>'
        : paths.map(function(p, i) {
            return '<div class="exclude-row"><span data-tip="' + escapeHtml(p) + '">' + escapeHtml(p) + '</span>' +
            '<button type="button" class="exclude-remove" data-index="' + i + '" aria-label="' + t('Remove') + '">&times;</button></div>';
        }).join('');
    list.querySelectorAll('.exclude-remove').forEach(function(btn) {
        btn.addEventListener('click', function() {
            const idx = Number(btn.dataset.index);
            settings.exclude = (settings.exclude || []).filter(function(_, i) { return i !== idx; });
            persistSettings();
            showSaveIndicator();
            renderExcludeList();
        });
    });
}
function normalizeExclude(raw) {
    let p = String(raw || '').trim();
    if (!p) return null;
    if (p !== '/' && p.endsWith('/')) p = p.replace(/\/+$/, '');
    if (!(p.startsWith('/') || p === '~' || p.startsWith('~/'))) return null;
    if (p === '/' || p === '~') return null;
    return p;
}
function addExclude(raw) {
    const p = normalizeExclude(raw);
    if (!p) {
        showToast('Use an absolute path or ~/...', true);
        return false;
    }
    const list = settings.exclude || [];
    if (list.indexOf(p) === -1) list.push(p);
    settings.exclude = list;
    persistSettings();
    showSaveIndicator();
    renderExcludeList();
    return true;
}
async function browseExclude() {
    const tauri = window.__TAURI__;
    if (!tauri || !tauri.dialog || !tauri.dialog.open) { showToast('Folder picker is not available', true); return; }
    try {
        const picked = await tauri.dialog.open({ directory: true, multiple: false, title: t('Choose a folder to exclude') });
        const p = Array.isArray(picked) ? picked[0] : picked;
        if (p) addExclude(typeof p === 'string' ? p : p.path);
    } catch (e) {
        showToast(errorMessage(e), true);
    }
}
function languageLabel(code) {
    try {
        const name = new Intl.DisplayNames([localeTag()], { type: 'language' }).of(code);
        if (name && name.toLowerCase() !== code.toLowerCase()) return name.charAt(0).toLocaleUpperCase(localeTag()) + name.slice(1);
    } catch (e) {}
    return code;
}
function renderKeepLocales() {
    const list = settingsBody.querySelector('#keepLocaleList');
    if (!list) return;
    const fixed = keepLocaleList().filter(function(c) { return (settings.keepLocales || []).indexOf(c) === -1; });
    const own = settings.keepLocales || [];
    list.innerHTML = fixed.map(function(c) {
        return '<div class="exclude-row locked"><span>' + escapeHtml(languageLabel(c)) + ' <em>' + escapeHtml(c) + '</em></span>' +
        '<small class="keep-lock">' + t('always') + '</small></div>';
    }).join('') + own.map(function(c, i) {
        return '<div class="exclude-row"><span>' + escapeHtml(languageLabel(c)) + ' <em>' + escapeHtml(c) + '</em></span>' +
        '<button type="button" class="exclude-remove" data-index="' + i + '" aria-label="' + t('Remove') + '">&times;</button></div>';
    }).join('');
    list.querySelectorAll('.exclude-remove').forEach(function(btn) {
        btn.addEventListener('click', function() {
            const idx = Number(btn.dataset.index);
            settings.keepLocales = (settings.keepLocales || []).filter(function(_, i) { return i !== idx; });
            persistSettings();
            showSaveIndicator();
            renderKeepLocales();
        });
    });
}
function addKeepLocale(raw) {
    const added = String(raw || '').split(/[\s,;]+/).filter(Boolean);
    if (added.length === 0) return false;
    const list = (settings.keepLocales || []).slice();
    for (let i = 0; i < added.length; i++) {
        const m = /^([A-Za-z]{2,3})([-_][A-Za-z0-9]{2,4})?$/.exec(added[i]);
        if (!m) {
            showToast('Use a language code such as de or pt_BR', true);
            return false;
        }
        const base = m[1].toLowerCase();
        if (list.indexOf(base) === -1 && keepLocaleList().indexOf(base) === -1) list.push(base);
    }
    settings.keepLocales = list;
    persistSettings();
    showSaveIndicator();
    renderKeepLocales();
    return true;
}
function renderCustomInfo() {
    const list = settingsBody.querySelector('#customInfoList');
    if (!list) return;
    const info = customInfo || { items: [], issues: [] };
    const rows = [];
    rows.push('<div class="exclude-row locked"><span data-tip="' + escapeHtml(info.folder || '') + '">' + escapeHtml(info.folder || '~/.config/hans-cleaner/cleaners') + '</span></div>');
    const cleaners = {};
    (info.items || []).filter(function(i) { return !i.builtin; }).forEach(function(i) {
        const key = String(i.id).indexOf('custom:bb-') === 0 ? i.cleaner + ' · BleachBit' : i.cleaner;
        cleaners[key] = (cleaners[key] || 0) + 1;
    });
    const names = Object.keys(cleaners);
    if (names.length === 0 && (info.issues || []).length === 0) {
        rows.push('<div class="exclude-empty">' + t('No custom cleaners yet') + '</div>');
    }
    names.forEach(function(n) {
        rows.push('<div class="exclude-row custom-ok"><span>' + escapeHtml(n) + '</span><small>' +
            escapeHtml(t('{n} areas', { n: fmt(cleaners[n]), count: cleaners[n] })) + '</small></div>');
    });
    (info.issues || []).forEach(function(issue) {
        rows.push('<div class="exclude-row custom-issue"><span data-tip="' + escapeHtml(issue.message) + '">' +
            escapeHtml((issue.file ? issue.file + ': ' : '') + issue.message) + '</span></div>');
    });
    list.innerHTML = rows.join('');
}
async function openCustomFolder() {
    if (!hasBridge()) return;
    try {
        await window.__TAURI__.core.invoke('open_custom_folder');
    } catch (e) {
        const msg = errorMessage(e);
        const prefix = 'The folder could not be opened. Open it in your file manager: ';
        if (msg.indexOf(prefix) === 0) showToast('The folder could not be opened. Open it in your file manager:', true, msg.slice(prefix.length));
        else showToast(msg, true);
    }
}
async function reloadCustomCleaners() {
    if (!hasBridge()) return;
    if (isBusy()) { showToast('Wait for the current operation', 'warn'); return; }
    let info;
    try {
        info = await window.__TAURI__.core.invoke('reload_custom_cleaners');
    } catch (e) {
        showToast(errorMessage(e), true);
        return;
    }
    applyCustom(info);
    applyAvailability();
    reconcileTargets();
    persistSettings();
    renderCategories();
    renderSettings();
    const n = (info.items || []).filter(function(i) { return !i.builtin; }).length;
    const bad = (info.issues || []).length;
    showToast(bad > 0 ? 'Custom cleaners loaded with problems' : 'Custom cleaners reloaded', bad > 0 ? 'warn' : 'ok',
        t('{n} areas', { n: fmt(n), count: n }));
}
function resetSettings() {
    const keepSound = settings.sound;
    const keepLanguage = settings.language;
    const keepTheme = settings.theme;
    settings = makeDefaultSettings();
    settings.sound = keepSound;
    settings.language = keepLanguage || 'auto';
    settings.theme = keepTheme;
    persistSettings();
    renderSettings();
    showSaveIndicator();
    showToast('Settings reset to defaults', 'info');
    pushNotification('info', 'Settings Reset', 'Selection, safety options and excluded paths are back to defaults.');
}
let langPanelOpen = false;
let settingsTab = 'general';
function showSettingsTab(name, scroll) {
    if (name !== 'security') name = 'general';
    settingsTab = name;
    settingsBody.querySelectorAll('.settings-page').forEach(function(page) {
        page.classList.toggle('active', page.dataset.page === name);
    });
    document.querySelectorAll('#settingsTabs .settings-tab').forEach(function(tab) {
        const on = tab.dataset.tab === name;
        tab.classList.toggle('active', on);
        tab.setAttribute('aria-selected', on ? 'true' : 'false');
    });
    if (scroll !== false) settingsBody.scrollTop = 0;
    if (name === 'security') { requestAnimationFrame(fitCookieList); setTimeout(fitCookieList, 450); }
    updateSettingsScroll();
}
let settingsScrollFrame = 0;
function updateSettingsScroll() {
    if (settingsScrollFrame) return;
    settingsScrollFrame = requestAnimationFrame(function() {
        settingsScrollFrame = 0;
        if (!app.classList.contains('settings-open') || settingsBody.clientHeight === 0) return;
        const fits = settingsBody.scrollHeight <= settingsBody.clientHeight + 1;
        const noScroll = settingsBody.classList.contains('no-scroll');
        if (noScroll && !fits) settingsBody.classList.remove('no-scroll');
        else if (!noScroll && fits) settingsBody.classList.add('no-scroll');
    });
}
const settingsScrollWatcher = typeof ResizeObserver === 'function'
    ? new ResizeObserver(updateSettingsScroll)
    : null;
if (settingsScrollWatcher) settingsScrollWatcher.observe(settingsBody);
window.addEventListener('resize', updateSettingsScroll);
function localLanguageName(code) {
    const entry = I18N_LANGS.find(function(l) { return l[0] === code; });
    const english = entry ? entry[2] : code;
    try {
        const names = new Intl.DisplayNames([localeTag()], { type: 'language' });
        const name = names.of(code);
        if (name && name.toLowerCase() !== code.toLowerCase()) return name.charAt(0).toLocaleUpperCase(localeTag()) + name.slice(1);
    } catch (e) {}
    return english;
}
function bindLanguagePicker() {
    const picker = settingsBody.querySelector('#langPicker');
    if (!picker) return;
    const toggle = picker.querySelector('#langToggle');
    const search = picker.querySelector('#langSearch');
    const list = picker.querySelector('#langList');
    const empty = picker.querySelector('#langEmpty');
    function revealSelected() {
        const sel = list.querySelector('.lang-option.selected');
        if (!sel) return;
        const offset = sel.getBoundingClientRect().top - list.getBoundingClientRect().top + list.scrollTop;
        const view = Math.min(list.scrollHeight, parseFloat(getComputedStyle(list).maxHeight) || list.clientHeight);
        list.scrollTop = Math.max(0, offset - (view - sel.offsetHeight) / 2);
    }
    toggle.addEventListener('click', function() {
        langPanelOpen = !picker.classList.contains('open');
        picker.classList.toggle('open', langPanelOpen);
        toggle.setAttribute('aria-expanded', langPanelOpen ? 'true' : 'false');
        if (langPanelOpen) {
            search.value = '';
            filter('');
            requestAnimationFrame(revealSelected);
        }
    });
    function filter(q) {
        q = q.trim().toLowerCase();
        let shown = 0;
        list.querySelectorAll('.lang-option').forEach(function(row) {
            const hit = !q || row.dataset.search.indexOf(q) !== -1;
            row.hidden = !hit;
            if (hit) shown++;
        });
        empty.hidden = shown > 0;
    }
    search.addEventListener('input', function() { filter(search.value); });
    search.addEventListener('keydown', function(e) {
        if (e.key === 'Enter') {
            const first = list.querySelector('.lang-option:not([hidden]) input');
            if (first) { first.checked = true; first.dispatchEvent(new Event('change', { bubbles: true })); }
        }
    });
    list.addEventListener('change', function(e) {
        if (!e.target || e.target.name !== 'langChoice') return;
        settings.language = e.target.value;
        settings.langChosen = true;
        langPanelOpen = false;
        persistSettings();
        applyLanguage();
        showSaveIndicator();
    });
    if (langPanelOpen) requestAnimationFrame(revealSelected);
}
function renderSettings() {
    const cats = visibleCategories();
    const basicCats = cats.filter(function(c) { return !c.advanced; });
    const advCats = cats.filter(function(c) { return c.advanced; });

    const basicHtml = '<div class="section-header"><h2>' + t('Basic') + '</h2></div>' + basicCats.map(renderCategoryGroup).join('');
    const advancedHtml = advCats.length > 0 ? '<div class="section-header"><h2>' + t('Advanced') + '</h2></div>' + advCats.map(renderCategoryGroup).join('') : '';
    const langPref = settings.language || 'auto';
    const sysLang = detectSystemLanguage(sysInfo && sysInfo.locale);
    const langValue = langPref === 'auto' ? t('Auto') + ' · ' + languageName(sysLang) : languageName(langPref);
    const langHtml = '<section class="setting-group" data-cat="language">' +
    '<div class="lang-picker' + (langPanelOpen ? ' open' : '') + '" id="langPicker">' +
    '<button type="button" class="lang-current" id="langToggle" aria-expanded="' + (langPanelOpen ? 'true' : 'false') + '">' +
    '<span class="lang-badge">' + escapeHtml(langPref === 'auto' ? 'A' : langPref.split('-')[0].toUpperCase()) + '</span>' +
    '<span class="opt-text"><strong>' + t('Language') + '</strong><small>' + escapeHtml(langValue) + '</small></span>' +
    '<span class="lang-chevron" aria-hidden="true"></span>' +
    '</button>' +
    '<div class="lang-panel">' +
    '<input type="text" class="lang-search" id="langSearch" autocomplete="off" spellcheck="false" placeholder="' + escapeHtml(t('Search languages')) + '">' +
    '<div class="btn-stack lang-list" id="langList">' + I18N_LANGS.map(function(l) {
        const code = l[0];
        const native = code === 'auto' ? t('Auto') : l[1];
        const sub = code === 'auto' ? t('System language') + ': ' + languageName(sysLang) : localLanguageName(code);
        const search = (l[1] + ' ' + l[2] + ' ' + sub + ' ' + code).toLowerCase();
        return '<label class="option-row lang-option' + (langPref === code ? ' selected' : '') + '" data-search="' + escapeHtml(search) + '">' +
            '<input type="radio" name="langChoice" value="' + code + '"' + (langPref === code ? ' checked' : '') + '>' +
            '<span class="indicator"></span>' +
            '<span class="opt-text"><strong>' + escapeHtml(native) + '</strong><small>' + escapeHtml(sub) + '</small></span>' +
            '<span class="lang-code">' + escapeHtml(code === 'auto' ? sysLang.toUpperCase() : code.toUpperCase()) + '</span>' +
            '</label>';
    }).join('') +
    '<div class="lang-empty" id="langEmpty" hidden>' + t('No languages found') + '</div>' +
    '</div>' +
    '</div>' +
    '</div>' +
    '</section>';
    const securityHtml = '<div class="section-header"><h2>' + t('Security') + '</h2></div>' +
    '<section class="setting-group" data-cat="security">' +
    '<div class="btn-stack">' +
    '<label class="option-row checkbox">' +
    '<input type="checkbox" id="optDryRun">' +
    '<span class="indicator"></span>' +
    '<span class="opt-text">' +
    '<strong>' + t('Dry Run') + '</strong>' +
    '<small>' + escapeHtml(t('Report what would be removed, delete nothing')) + '</small>' +
    '</span>' +
    '</label>' +
    '<label class="option-row checkbox">' +
    '<input type="checkbox" id="optBackup">' +
    '<span class="indicator"></span>' +
    '<span class="opt-text">' +
    '<strong>' + t('Backup Before Delete') + '</strong>' +
    '<small>' + escapeHtml(t('Move files to a backup folder instead of deleting')) + '</small>' +
    '</span>' +
    '</label>' +
    '<label class="option-row checkbox">' +
    '<input type="checkbox" id="optProtect">' +
    '<span class="indicator"></span>' +
    '<span class="opt-text">' +
    '<strong>' + t('Protect System Files') + '</strong>' +
    '<small>' + escapeHtml(t('Never touch /etc, /boot, /usr and other system paths')) + '</small>' +
    '</span>' +
    '</label>' +
    '<label class="option-row checkbox">' +
    '<input type="checkbox" id="optOverwrite">' +
    '<span class="indicator"></span>' +
    '<span class="opt-text">' +
    '<strong>' + t('Overwrite Before Deleting') + '</strong>' +
    '<small>' + escapeHtml(t('Fill files with random data before deleting them. Much slower; has no effect on SSDs and Btrfs.')) + '</small>' +
    '</span>' +
    '</label>' +
    '</div>' +
    '</section>';

    const excludeHtml = '<div class="section-header"><h2>' + t('Excluded Paths') + '</h2></div>' +
    '<section class="setting-group" data-cat="exclude">' +
    '<div class="exclude-box">' +
    '<div class="exclude-list" id="excludeList"></div>' +
    '<div class="exclude-add">' +
    '<input type="text" id="excludeInput" placeholder="~/Projects/cache-i-need" spellcheck="false" autocomplete="off">' +
    '<button type="button" class="mini-btn" id="excludeAddBtn">' + t('ADD') + '</button>' +
    '<button type="button" class="mini-btn" id="excludeBrowseBtn">' + t('BROWSE') + '</button>' +
    '</div>' +
    '<small class="exclude-note">' + t('Files inside these folders are never scanned or deleted.') + '</small>' +
    '</div>' +
    '</section>';
    const keepHtml = '<div class="section-header"><h2>' + t('Languages to Keep') + '</h2></div>' +
    '<section class="setting-group" data-cat="keep-locales">' +
    '<div class="exclude-box">' +
    '<div class="exclude-list" id="keepLocaleList"></div>' +
    '<div class="exclude-add">' +
    '<input type="text" id="keepLocaleInput" placeholder="de, fr, pt_BR" spellcheck="false" autocomplete="off">' +
    '<button type="button" class="mini-btn" id="keepLocaleAddBtn">' + t('ADD') + '</button>' +
    '</div>' +
    '<small class="exclude-note">' + t('Unused Languages removes translations, manual pages and help of every other language. English and the system language are always kept.') + '</small>' +
    '</div>' +
    '</section>';
    const customHtml = '<div class="section-header"><h2>' + t('Custom Cleaners') + '</h2></div>' +
    '<section class="setting-group" data-cat="custom-xml">' +
    '<div class="exclude-box">' +
    '<div class="exclude-list" id="customInfoList"></div>' +
    '<div class="exclude-add">' +
    '<button type="button" class="mini-btn" id="customOpenBtn">' + t('OPEN FOLDER') + '</button>' +
    '<button type="button" class="mini-btn" id="customReloadBtn">' + t('RELOAD') + '</button>' +
    '</div>' +
    '<small class="exclude-note">' + t('Add your own apps with XML files in this folder. Opening it creates example.xml.sample. Paths must be inside your home folder.') + '</small>' +
    '</div>' +
    '</section>';
    const fileManagerHtml = '<div class="section-header"><h2>' + t('File Manager') + '</h2></div>' +
    '<section class="setting-group" data-cat="file-manager">' +
    '<div class="btn-stack">' +
    '<button type="button" class="action-btn" id="fileManagerRow">' +
    '<span class="a-icon"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/><path d="M9 12l6 6M15 12l-6 6"/></svg></span>' +
    '<span class="a-text"><strong>' + escapeHtml(t('Shred with Hans Cleaner')) + '</strong><small></small></span>' +
    '<span class="tool-tag"></span>' +
    '</button>' +
    '</div>' +
    '</section>';
    const vol = Math.round(soundVolume() * 100);
    const soundHtml = '<div class="section-header"><h2>' + t('Sound Effects') + '</h2></div>' +
    '<section class="setting-group" data-cat="sound">' +
    '<div class="btn-stack">' +
    '<label class="option-row checkbox">' +
    '<input type="checkbox" id="optSound">' +
    '<span class="indicator"></span>' +
    '<span class="opt-text">' +
    '<strong>' + t('Sound Effects') + '</strong>' +
    '<small>' + escapeHtml(t('Sounds for opening, scanning, cleaning and buttons')) + '</small>' +
    '</span>' +
    '</label>' +
    '<div class="volume-row" id="volumeRow">' +
    '<span class="vol-label">' + escapeHtml(t('Volume')) + '</span>' +
    '<input type="range" id="optVolume" min="0" max="100" step="5" value="' + vol + '" style="--p:' + vol + '%">' +
    '<b class="vol-value" id="volValue">' + vol + '%</b>' +
    '</div>' +
    '</div>' +
    '</section>';
    const pageOpts = [['cleaning', 'Cleaning'], ['tools', 'Tools'], ['system', 'System'], ['processes', 'Processes'], ['startup', 'Startup'], ['packages', 'Packages']];
    const pct = function(id, v) { return '<input type="number" class="pct-input" id="' + id + '" min="10" max="100" step="5" value="' + Number(v || 90) + '">'; };
    const generalHtml = '<div class="section-header"><h2>' + t('Startup & Alerts') + '</h2></div>' +
    '<section class="setting-group" data-cat="general">' +
    '<div class="btn-stack">' +
    '<div class="set-row"><span>' + escapeHtml(t('Start page')) + '</span><select id="optStartPage">' + pageOpts.map(function(o) {
        return '<option value="' + o[0] + '"' + ((settings.startPage || 'cleaning') === o[0] ? ' selected' : '') + '>' + escapeHtml(t(o[1])) + '</option>';
    }).join('') + '</select></div>' +
    '<div class="set-row"><span>' + escapeHtml(t('Disk shown under the button')) + '</span><select id="optDiskMount"><option value="' + escapeHtml(settings.diskMount || '/') + '">' + escapeHtml(settings.diskMount || '/') + '</option></select></div>' +
    '<label class="option-row checkbox">' +
    '<input type="checkbox" id="optAutostart">' +
    '<span class="indicator"></span>' +
    '<span class="opt-text"><strong>' + t('Start Hans when I log in') + '</strong><small>' + escapeHtml(t('Adds Hans to your startup apps')) + '</small></span>' +
    '</label>' +
    '<label class="option-row checkbox">' +
    '<input type="checkbox" id="optAlerts"' + (settings.alerts !== false ? ' checked' : '') + '>' +
    '<span class="indicator"></span>' +
    '<span class="opt-text"><strong>' + t('Resource alerts') + '</strong><small>' + escapeHtml(t('Warn me when usage stays above these limits while Hans is open')) + '</small></span>' +
    '</label>' +
    '<div class="set-row alert-row' + (settings.alerts !== false ? '' : ' off') + '" id="alertRow"><span>' + escapeHtml(t('Processor')) + '</span>' + pct('optAlertCpu', settings.alertCpu) + '<span>' + escapeHtml(t('Memory')) + '</span>' + pct('optAlertMem', settings.alertMem) + '<span>' + escapeHtml(t('Disk')) + '</span>' + pct('optAlertDisk', settings.alertDisk) + '</div>' +
    '<label class="option-row checkbox">' +
    '<input type="checkbox" id="optCacheWarn"' + (settings.cacheWarn !== false ? ' checked' : '') + '>' +
    '<span class="indicator"></span>' +
    '<span class="opt-text"><strong>' + t('Cache warnings') + '</strong><small>' + escapeHtml(t('Tell me when a cache grows past this size')) + '</small></span>' +
    '</label>' +
    '<div class="set-row alert-row' + (settings.cacheWarn !== false ? '' : ' off') + '" id="cacheWarnRow"><span>' + escapeHtml(t('Warn above')) + '</span><input type="number" class="pct-input" id="optCacheWarnGB" data-unit="GiB" min="1" max="100" step="1" value="' + (Number(settings.cacheWarnGB) || 5) + '"></div>' +
    '</div>' +
    '</section>' +
    '<div class="section-header"><h2>' + t('Updates') + '</h2></div>' +
    '<section class="setting-group" data-cat="updates">' +
    '<div class="btn-stack">' +
    '<label class="option-row checkbox">' +
    '<input type="checkbox" id="optUpdateCheck"' + (settings.updateCheck !== false ? ' checked' : '') + '>' +
    '<span class="indicator"></span>' +
    '<span class="opt-text"><strong>' + t('Check for updates') + '</strong><small>' + escapeHtml(t('Looks for a new version once a day when Hans starts')) + '</small></span>' +
    '</label>' +
    '<div class="set-row" id="updateRow"><span id="updateStatus">' + escapeHtml(updateStatusText()) + '</span><span class="set-btns">' +
    (updateState.info && updateState.info.newer ? '<button type="button" class="mini-btn accent" id="updateDownload">' + escapeHtml(t('Download')) + '</button>' : '') +
    '<button type="button" class="mini-btn" id="updateNow">' + escapeHtml(t('Check now')) + '</button></span></div>' +
    '</div>' +
    '</section>';
    const resetHtml = '<div class="section-header"><h2>' + t('Defaults') + '</h2></div>' +
    '<section class="setting-group" data-cat="reset">' +
    '<button type="button" class="reset-btn" id="resetSettingsBtn">' + t('Reset all settings to defaults') + '</button>' +
    '</section>';

    settingsBody.innerHTML =
        '<div class="settings-page" data-page="general">' + '<div class="section-header"><h2>' + t('Language') + '</h2></div>' + langHtml + soundHtml + generalHtml + basicHtml + advancedHtml + keepHtml + customHtml + fileManagerHtml + resetHtml + '</div>' +
        '<div class="settings-page" data-page="security">' + securityHtml + excludeHtml + cookieKeepHtml() + '</div>';
    showSettingsTab(settingsTab, false);
    if (settingsScrollWatcher) {
        settingsBody.querySelectorAll('.settings-page').forEach(function(page) { settingsScrollWatcher.observe(page); });
    }
    bindLanguagePicker();
    applyTheme();
    renderExcludeList();
    renderKeepLocales();
    renderCustomInfo();
    const keepInput = settingsBody.querySelector('#keepLocaleInput');
    settingsBody.querySelector('#keepLocaleAddBtn').addEventListener('click', function() {
        if (addKeepLocale(keepInput.value)) keepInput.value = '';
    });
    keepInput.addEventListener('keydown', function(e) {
        if (e.key === 'Enter') {
            e.preventDefault();
            if (addKeepLocale(keepInput.value)) keepInput.value = '';
        }
    });
    settingsBody.querySelector('#customOpenBtn').addEventListener('click', openCustomFolder);
    settingsBody.querySelector('#fileManagerRow').addEventListener('click', toggleFileManager);
    renderFileManagerRow();
    settingsBody.querySelector('#customReloadBtn').addEventListener('click', reloadCustomCleaners);
    const excludeInput = settingsBody.querySelector('#excludeInput');
    settingsBody.querySelector('#excludeAddBtn').addEventListener('click', function() {
        if (addExclude(excludeInput.value)) excludeInput.value = '';
    });
    excludeInput.addEventListener('keydown', function(e) {
        if (e.key === 'Enter') {
            e.preventDefault();
            if (addExclude(excludeInput.value)) excludeInput.value = '';
        }
    });
    settingsBody.querySelector('#excludeBrowseBtn').addEventListener('click', browseExclude);
    let resetArmed = false;
    let resetTimer = null;
    const resetBtn = settingsBody.querySelector('#resetSettingsBtn');
    resetBtn.addEventListener('click', function() {
        if (!resetArmed) {
            resetArmed = true;
            resetBtn.classList.add('armed');
            resetBtn.textContent = t('Click again to confirm');
            clearTimeout(resetTimer);
            resetTimer = setTimeout(function() {
                resetArmed = false;
                resetBtn.classList.remove('armed');
                resetBtn.textContent = t('Reset all settings to defaults');
            }, 3000);
            return;
        }
        clearTimeout(resetTimer);
        resetSettings();
    });

    settingsBody.querySelectorAll('input[name="target"]').forEach(function(el) {
        el.addEventListener('change', function() { saveSettings(true); updateToggleStates(); });
    });
    settingsBody.querySelectorAll('#optDryRun, #optBackup, #optProtect, #optOverwrite').forEach(function(el) {
        el.addEventListener('change', function() { saveSettings(true); });
    });
    bindGeneralSettings();
    bindCookieKeep();
    const soundBox = settingsBody.querySelector('#optSound');
    const volInput = settingsBody.querySelector('#optVolume');
    const volRow = settingsBody.querySelector('#volumeRow');
    soundBox.checked = settings.sound !== false;
    volRow.classList.toggle('off', !soundBox.checked);
    soundBox.addEventListener('change', function() {
        saveSettings(true);
        volRow.classList.toggle('off', !soundBox.checked);
        if (soundBox.checked) SFX.toggle(true);
    });
    let volSaveTimer = null;
    volInput.addEventListener('input', function() {
        settings.volume = Number(volInput.value);
        volInput.style.setProperty('--p', volInput.value + '%');
        settingsBody.querySelector('#volValue').textContent = volInput.value + '%';
        applyVolume();
        clearTimeout(volSaveTimer);
        volSaveTimer = setTimeout(function() { if (persistSettings()) showSaveIndicator(); }, 300);
    });
    volInput.addEventListener('change', function() { SFX.notify(); });
    settingsBody.querySelectorAll('.toggle-all').forEach(function(btn) {
        btn.addEventListener('click', function(e) {
            e.preventDefault();
            e.stopPropagation();
            const catId = btn.dataset.cat;
            const cat = CATEGORIES.find(function(c) { return c.id === catId; });
            if (!cat) return;
            const group = settingsBody.querySelector('.setting-group[data-cat="' + catId + '"]');
            const checks = group.querySelectorAll('input[name="target"]');
            const allChecked = Array.from(checks).every(function(c) { return c.checked; });
            checks.forEach(function(c) { c.checked = !allChecked; });
            saveSettings(true);
            updateToggleStates();
        });
    });
    syncUIFromSettings();
}
function updateToggleStates() {
    CATEGORIES.forEach(function(cat) {
        const group = settingsBody.querySelector('.setting-group[data-cat="' + cat.id + '"]');
        if (!group) return;
        const checks = group.querySelectorAll('input[name="target"]');
        const allChecked = checks.length > 0 && Array.from(checks).every(function(c) { return c.checked; });
        const btn = group.querySelector('.toggle-all');
        if (btn) {
            btn.classList.toggle('all-on', allChecked);
            btn.textContent = t(allChecked ? 'DESELECT ALL' : 'SELECT ALL');
        }
    });
}
function syncUIFromSettings() {
    document.querySelectorAll('input[name="target"]').forEach(function(el) {
        el.checked = settings.targets.includes(el.value);
    });
    const dr = document.getElementById('optDryRun');
    const bk = document.getElementById('optBackup');
    const pr = document.getElementById('optProtect');
    const sd = document.getElementById('optSound');
    const ow = document.getElementById('optOverwrite');
    renderThemeGrid();
    if (ow) ow.checked = !!settings.overwrite;
    if (dr) dr.checked = !!settings.dryRun;
    if (bk) bk.checked = !!settings.backup;
    if (pr) pr.checked = !!settings.protect;
    if (sd) sd.checked = settings.sound !== false;
    updateToggleStates();
}
function collectSettingsFromUI() {
    const s = {};
    for (const k in settings) s[k] = settings[k];
    s.targets = [];
    document.querySelectorAll('input[name="target"]').forEach(function(el) {
        if (el.checked) s.targets.push(el.value);
    });
    const dr = document.getElementById('optDryRun');
    const bk = document.getElementById('optBackup');
    const pr = document.getElementById('optProtect');
    const sd = document.getElementById('optSound');
    s.sound = sd ? sd.checked : settings.sound !== false;
    s.dryRun = dr ? dr.checked : false;
    s.backup = bk ? bk.checked : false;
    s.protect = pr ? pr.checked : true;
    const ow = document.getElementById('optOverwrite');
    s.overwrite = ow ? ow.checked : false;
    return s;
}
let saveIndicatorTimer;
function showSaveIndicator() {
    saveIndicator.classList.add('show');
    clearTimeout(saveIndicatorTimer);
    saveIndicatorTimer = setTimeout(function() { saveIndicator.classList.remove('show'); }, 1200);
}
function saveSettings(showFeedback) {
    settings = collectSettingsFromUI();
    if (persistSettings()) {
        if (showFeedback) showSaveIndicator();
    } else {
        showToast('Could not save', true);
    }
    refreshCategoryButtons();
}

function renderTools() {
    const rootIcon = '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="11" width="18" height="11" rx="2"/><path d="M7 11V7a5 5 0 0 1 10 0v4"/></svg>';
    const rootOpenIcon = '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="11" width="18" height="11" rx="2"/><path d="M7 11V7a5 5 0 0 1 9.9-1"/></svg>';

    const canElevate = !sysInfo || sysInfo.can_elevate;
    const launchedAsRoot = !!(sysInfo && sysInfo.is_root);
    const statusItem = isRoot ? (launchedAsRoot ?
    '<div class="root-status-item root-ok">' +
    '<span class="a-icon">' + rootOpenIcon + '</span>' +
    '<span class="a-text">' +
    '<strong>' + t('Running as Root') + '</strong>' +
    '<small>' + t('Started as root: the home folder being cleaned belongs to root. Start normally and unlock to clean your own home folder.') + '</small>' +
    '</span>' +
    '</div>' :
    '<button class="action-btn root-status-item root-ok" id="dropRootBtn">' +
    '<span class="a-icon">' + rootOpenIcon + '</span>' +
    '<span class="a-text">' +
    '<strong>' + t('Elevated') + '</strong>' +
    '<small>' + t('System areas are included. Tap to lock them again and drop root access.') + '</small>' +
    '</span>' +
    '<span class="tool-tag">' + t('LOCK') + '</span>' +
    '</button>') :
    '<button class="action-btn root-status-item" id="rootBtn"' + (canElevate ? '' : ' disabled') + '>' +
    '<span class="a-icon">' + rootIcon + '</span>' +
    '<span class="a-text">' +
    '<strong>' + t('Limited Permissions') + '</strong>' +
    '<small>' + (canElevate
        ? t('System caches, logs and packages need an administrator password. Tap to unlock.')
        : t(sysInfo && sysInfo.unsafe_location ? 'Root access needs a system-wide install. Reinstall Hans Cleaner without --user to clean system areas.' : 'pkexec is not installed. Start Hans Cleaner with sudo to clean system areas.')) + '</small>' +
    '</span>' +
    '<span class="tool-tag">' + t(canElevate ? 'UNLOCK' : 'N/A') + '</span>' +
    '</button>';
    const history = loadHistory();
    const historyHtml = history.cleans > 0
        ? '<div class="info-row"><span>' + t('Last clean') + '</span><span>' + escapeHtml(formatTime(new Date(history.last))) + ' · ' + humanSize(history.lastBytes) + '</span></div>' +
          '<div class="info-row"><span>' + t('Total freed') + '</span><span>' + escapeHtml(t('{size} in {n} cleans', { size: humanSize(history.totalBytes), n: fmt(history.cleans), count: history.cleans })) + '</span></div>'
        : '<div class="info-row"><span>' + t('Last clean') + '</span><span>' + t('Never') + '</span></div>';
    const version = sysInfo && sysInfo.version ? sysInfo.version : '1.0.3';
    const distro = sysInfo && sysInfo.package_manager ? sysInfo.package_manager : t('unknown');
    const aboutHtml =
        '<div class="info-row"><span>' + t('Version') + '</span><span>' + escapeHtml(version) + ' (' + BUILD + ')</span></div>' +
        '<div class="info-row"><span>' + t('Package manager') + '</span><span>' + escapeHtml(distro) + '</span></div>' +
        '<div class="info-row"><span>' + t('Language') + '</span><span>' + escapeHtml(languageName(currentLang)) + '</span></div>' +
        '<div class="info-row"><span>' + t('License') + '</span><span>GPL-3.0-or-later</span></div>' +
        '<div class="info-row"><span>' + t('Made by') + '</span><span><a href="https://www.sheolware.com">Sheolware</a></span></div>';

    toolsList.innerHTML =
    '<div class="tools-col">' +
    '<div class="section-header" style="margin-top:0;"><h2>' + t('System Maintenance') + '</h2></div>' +
    '<div class="btn-stack" style="margin-bottom:14px;">' +
    TOOLS.filter(toolAvailable).map(function(tool) {
        const run = runningTools[tool.id];
        return '<button class="action-btn tool-btn' + (run ? ' running' + (run.stopping ? ' stopping' : '') : '') + '" data-tool="' + tool.id + '">' +
        '<span class="a-icon">' + tool.icon + '</span>' +
        '<span class="a-text">' +
        '<strong>' + escapeHtml(t(tool.title)) + '</strong>' +
        '<small>' + escapeHtml(t(tool.subtitle)) + '</small>' +
        '</span>' +
        '<span class="tool-tag">' + toolTagText(tool) + '</span>' +
        '</button>';
    }).join('') +
    '</div>' +
    '</div>' +
    '<div class="tools-col">' +
    '<div class="section-header" style="margin-top:0;"><h2>' + t('Privilege Status') + '</h2></div>' +
    '<div class="btn-stack" style="margin-bottom:14px;">' + statusItem + '</div>' +
    '<div class="section-header"><h2>' + t('Backup') + '</h2></div>' +
    '<div class="btn-stack" style="margin-bottom:14px;">' +
    '<button class="action-btn" id="restoreBtn">' +
    '<span class="a-icon"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M3 12a9 9 0 1 0 3-6.7L3 8"/><path d="M3 3v5h5"/></svg></span>' +
    '<span class="a-text">' +
    '<strong>' + t('Restore from Backup') + '</strong>' +
    '<small>~/.hans-cleaner/backup</small>' +
    '</span>' +
    '<span class="tool-tag">' + t('RESTORE') + '</span>' +
    '</button>' +
    '</div>' +
    '<div class="section-header"><h2>' + t('History') + '</h2></div>' +
    '<div class="info-box" style="margin-bottom:14px;">' + historyHtml + '</div>' +
    '<div class="section-header"><h2>' + t('About') + '</h2></div>' +
    '<div class="info-box">' + aboutHtml + '</div>' +
    '</div>';
    toolsList.querySelectorAll('.tool-btn').forEach(function(btn) {
        btn.addEventListener('click', function() { runTool(btn.dataset.tool); });
    });
    const rootBtn = document.getElementById('rootBtn');
    if (rootBtn && !rootBtn.disabled) rootBtn.addEventListener('click', requestRoot);
    const dropRootBtn = document.getElementById('dropRootBtn');
    if (dropRootBtn) dropRootBtn.addEventListener('click', dropRoot);
    const restoreBtn = document.getElementById('restoreBtn');
    if (restoreBtn) restoreBtn.addEventListener('click', function() { runRestore(restoreBtn); });
}
let pendingTool = null;
const runningTools = {};
function toolTagText(tool) {
    const run = runningTools[tool.id];
    if (run && run.stopping) return t('STOPPING');
    if (run && run.percent !== null) return fmt(run.percent) + '%';
    if (run) return t('RUNNING');
    return t((tool.root && !isRoot) ? 'ROOT' : tool.action);
}
function toolButton(id) {
    return toolsList.querySelector('.tool-btn[data-tool="' + id + '"]');
}
function refreshToolButton(tool) {
    const btn = toolButton(tool.id);
    if (!btn) return;
    const run = runningTools[tool.id];
    btn.classList.toggle('running', !!run);
    btn.classList.toggle('stopping', !!(run && run.stopping));
    const tag = btn.querySelector('.tool-tag');
    if (tag) tag.textContent = toolTagText(tool);
}
async function pickFiles() {
    const tauri = window.__TAURI__;
    if (!tauri || !tauri.dialog || !tauri.dialog.open) throw new Error('File picker is not available');
    const picked = await tauri.dialog.open({ multiple: true, directory: false, title: t('Select files to shred') });
    if (!picked) return [];
    return (Array.isArray(picked) ? picked : [picked]).map(function(p) {
        return typeof p === 'string' ? p : (p && p.path) || '';
    }).filter(Boolean);
}
async function pickFolder(title) {
    const tauri = window.__TAURI__;
    if (!tauri || !tauri.dialog || !tauri.dialog.open) throw new Error('Folder picker is not available');
    const picked = await tauri.dialog.open({ directory: true, multiple: false, title: t(title) });
    const p = Array.isArray(picked) ? picked[0] : picked;
    if (!p) return [];
    return [typeof p === 'string' ? p : (p.path || '')].filter(Boolean);
}
let toolRunSeq = Date.now();
async function cancelTool(tool) {
    const run = runningTools[tool.id];
    if (!tool.cancellable || !run || run.stopping) return;
    run.stopping = true;
    refreshToolButton(tool);
    showToast('Stopping...', 'warn');
    try {
        await window.__TAURI__.core.invoke('cancel_tool', { run: run.run });
    } catch (e) {
        run.stopping = false;
        refreshToolButton(tool);
        showToast(errorMessage(e), true);
    }
}
function busyCancellable() {
    return TOOLS.some(function(x) { return x.cancellable && runningTools[x.id]; });
}
async function runTool(toolId) {
    const tool = TOOLS.find(function(x) { return x.id === toolId; });
    if (!tool) return;
    if (tool.opens) { openSys(tool.opens); return; }
    if (runningTools[tool.id]) { cancelTool(tool); return; }
    if (tool.cancellable && busyCancellable()) {
        showToast('Wait for the current operation', 'warn');
        return;
    }
    if (tool.root && !isRoot) {
        showToast('Root access required', 'warn');
        pushNotification('warn', 'Root Required', t('{name} needs elevated privileges. Unlock them above.', { name: t(tool.title) }));
        return;
    }
    if (tool.id === 'wipe-free') { askWipeDrives(tool); return; }
    let paths = null;
    if (tool.pickFiles || tool.pickFolder) {
        try {
            paths = tool.pickFiles ? await pickFiles()
                : await pickFolder(tool.id === 'wipe-free' ? 'Choose a folder on the drive to wipe' : 'Choose a folder to shred');
        } catch (e) {
            showToast(errorMessage(e), true);
            return;
        }
        if (paths.length === 0) return;
    }
    if (tool.danger) {
        askToolConfirm(tool, paths);
        return;
    }
    executeTool(tool, paths);
}
function askToolConfirm(tool, paths) {
    const old = document.getElementById('wipeDrives');
    if (old) old.remove();
    confirmToolBtn.disabled = false;
    pendingTool = { tool: tool, id: tool.id, paths: paths };
    toolConfirmTitle.textContent = t(tool.title);
    const base = t(tool.warning || 'This action cannot be undone.');
    toolConfirmText.textContent = paths
        ? base + ' ' + (paths.length === 1 ? t('Selected: {path}', { path: paths[0] }) : t('Selected: {n} files', { n: fmt(paths.length), count: paths.length }))
        : base;
    toolConfirmModal.classList.add('show');
}
function handleShredRequest(paths) {
    const list = (Array.isArray(paths) ? paths : []).filter(function(p) { return typeof p === 'string' && p; });
    if (list.length === 0) return;
    const tool = TOOLS.find(function(x) { return x.id === 'shred'; });
    if (!tool) return;
    if (isBusy() || busyCancellable()) {
        showToast('Wait for the current operation', 'warn');
        return;
    }
    leavePanels();
    renderTools();
    app.classList.add('tools-open');
    askToolConfirm(tool, list);
}
cancelToolBtn.addEventListener('click', function() {
    toolConfirmModal.classList.remove('show');
    pendingTool = null;
});
confirmToolBtn.addEventListener('click', function() {
    toolConfirmModal.classList.remove('show');
    if (!pendingTool) return;
    const pt = pendingTool.tool;
    const paths = pendingTool.paths;
    pendingTool = null;
    if (runningTools[pt.id] || (pt.cancellable && busyCancellable())) return;
    if (pt.id === 'wipe-free') { runWipeDrives(pt, paths); return; }
    executeTool(pt, paths);
});
async function executeTool(tool, paths) {
    toolRunSeq += 1;
    const mine = { stopping: false, percent: null, run: toolRunSeq };
    runningTools[tool.id] = mine;
    refreshToolButton(tool);
    SFX.toolStart();
    let res = null;
    let failure = null;
    try {
        if (!hasBridge()) throw new Error('Rust bridge missing');
        res = await window.__TAURI__.core.invoke('run_tool', { id: tool.id, paths: paths, run: mine.run });
    } catch (e) {
        failure = errorMessage(e);
    }
    if (runningTools[tool.id] !== mine) return;
    delete runningTools[tool.id];
    refreshToolButton(tool);
    if (failure !== null) {
        showToolResult(tool, null, failure);
        playStop();
        pushNotification('error', t('{name} Failed', { name: t(tool.title) }), t(failure.split('\n')[0]));
        return 'failed';
    }
    showToolResult(tool, res, null);
    if (res && (res.stats || []).indexOf('partial') !== -1) {
        playStop();
        pushNotification('warn', 'Finished With Issues', partialNote(tool));
        return 'partial';
    }
    if (res && (res.stats || []).indexOf('stopped') !== -1) {
        playStop();
        pushNotification('warn', t('{name} Stopped', { name: t(tool.title) }), t('The run was stopped before it finished. See the log below.'));
        return 'stopped';
    }
    SFX.toolDone();
    pushNotification('success', tool.result.title, tool.result.sub);
    return 'ok';
}
function showCleanResult(r) {
    setResultFiles([], false);
    const failed = r.failures.length;
    const warn = failed > 0;
    resultIcon.className = 'modal-icon ' + (warn ? 'warn' : 'success');
    resultIcon.innerHTML = warn ? NOTIF_ICONS.warn : NOTIF_ICONS.success;
    resultTitle.textContent = t(r.dry ? 'Dry Run Complete'
        : warn ? 'Finished With Issues' : 'Cleaning Complete');
    resultSub.textContent = r.dry
        ? t('Nothing was deleted. This is what would be removed.')
        : warn ? t('{failed} of {total} areas could not be fully cleaned.', { failed: fmt(failed), total: fmt(r.total), count: r.total })
        : r.backup ? t('Files were moved to ~/.hans-cleaner/backup. Delete that folder to actually free the space.')
        : t('Your system is now cleaner and faster.');
    statFreedLabel.textContent = t(r.dry ? 'Would free' : 'Freed');
    statFilesLabel.textContent = t(r.dry ? 'Would remove' : 'Files');
    countUp(statFreed, r.freed, 800);
    countUp(statFiles, fmt(r.files), 800);
    countUp(statTime, secondsLabel(r.seconds), 800);

    if (failed > 0) {
        resultIssues.innerHTML = r.failures.map(function(f) {
            return '<div class="ri-row"><span>' + escapeHtml(f.title) + '</span><span>' + escapeHtml(f.reason) + '</span></div>';
        }).join('');
        resultIssues.style.display = 'flex';
    } else {
        resultIssues.innerHTML = '';
        resultIssues.style.display = 'none';
    }

    if (r.dry) {
        resultOutput.textContent = r.paths.join('\n');
        resultOutput.style.display = 'block';
    } else {
        resultOutput.textContent = '';
        resultOutput.style.display = 'none';
    }

    if (r.dry) {
        pushNotification('info', 'Dry Run Complete', t('Nothing deleted. {size} would be freed.', { size: r.freed }));
    } else if (warn) {
        pushNotification('warn', 'Finished With Issues', t('{n} areas could not be fully cleaned.', { n: fmt(failed), count: failed }));
    } else {
        pushNotification('success', 'Cleaning Complete', t('{size} freed · {n} files removed.', { size: r.freed, n: fmt(r.files), count: r.files }));
    }
    resultModal.classList.add('show');
}

let resultFiles = [];
function updateResultAction() {
    const picked = resultFiles.filter(function(f) { return f.checked && !f.gone; });
    const bytes = picked.reduce(function(s, f) { return s + f.size; }, 0);
    resultActionBtn.disabled = picked.length === 0;
    resultActionBtn.style.opacity = picked.length === 0 ? '.45' : '1';
    const system = picked.some(function(f) { return f.tag === 'system'; });
    resultActionBtn.textContent = picked.length === 0 ? t('MOVE TO TRASH')
        : t(system ? 'REMOVE {n} · {size}' : 'TRASH {n} · {size}', { n: fmt(picked.length), count: picked.length, size: humanSize(bytes) });
}
const LEFTOVER_SECTIONS = {
    none: 'Programs that are no longer installed',
    unsure: 'Not sure: check before removing',
    recent: 'Used in the last 60 days',
    system: 'System folders: admin access, kept as a backup'
};
function renderResultFiles() {
    const tagged = resultFiles.some(function(f) { return f.tag; });
    resultFilesEl.innerHTML = resultFiles.map(function(f, i) {
        const groupStart = f.group !== null && (i === 0 || resultFiles[i - 1].group !== f.group);
        const section = tagged ? (f.tag || 'none') : null;
        const sectionStart = section !== null && (i === 0 || (resultFiles[i - 1].tag || 'none') !== section);
        const name = f.path.split('/').pop();
        const dir = f.path.slice(0, f.path.length - name.length);
        return (sectionStart ? '<div class="rf-section">' + escapeHtml(t(LEFTOVER_SECTIONS[section] || section)) + '</div>' : '') +
        (groupStart && i > 0 ? '<div class="rf-sep"></div>' : '') +
        '<label class="rf-row' + (f.gone ? ' gone' : '') + '">' +
        '<input type="checkbox" data-index="' + i + '"' + (f.checked ? ' checked' : '') + (f.gone ? ' disabled' : '') + '>' +
        '<span class="ds-box"></span>' +
        '<span class="rf-body"><span class="rf-name" data-tip="' + escapeHtml(f.path) + '">' + escapeHtml(name) + '</span>' +
        '<span class="rf-dir">' + escapeHtml(dir) + '</span></span>' +
        '<span class="rf-size">' + (f.gone ? t(f.tag === 'system' ? 'backed up' : 'trashed') : humanSize(f.size)) + '</span>' +
        '</label>';
    }).join('');
    resultFilesEl.querySelectorAll('input[type="checkbox"]').forEach(function(el) {
        el.addEventListener('change', function() {
            const f = resultFiles[Number(el.dataset.index)];
            if (el.checked && f.group !== null) {
                const others = resultFiles.filter(function(o) { return o.group === f.group && o !== f && !o.gone; });
                if (others.every(function(o) { return o.checked; })) {
                    el.checked = false;
                    showToast('Keep at least one copy', 'warn');
                    return;
                }
            }
            f.checked = el.checked;
            updateResultAction();
        });
    });
    updateResultAction();
}
function setResultFiles(items, preselectCopies) {
    const seen = {};
    resultFiles = (items || []).map(function(it) {
        const g = (it.group === undefined || it.group === null) ? null : it.group;
        let checked = false;
        if (preselectCopies && g !== null) {
            checked = !!seen[g];
            seen[g] = true;
        }
        return { path: it.path, size: it.size, group: g, tag: it.tag || null, checked: checked, gone: false };
    });
    const show = resultFiles.length > 0;
    resultFilesEl.style.display = show ? 'flex' : 'none';
    resultActionBtn.style.display = show ? '' : 'none';
    if (show) renderResultFiles();
}
async function removeSystemResults(list) {
    if (!isRoot) await requestRoot();
    if (!isRoot) {
        showToast('Admin access is needed for system folders', 'warn');
        return;
    }
    try {
        const res = await window.__TAURI__.core.invoke('remove_system_leftovers', { paths: list.map(function(f) { return f.path; }) });
        const moved = new Set(res.moved || []);
        resultFiles.forEach(function(f) { if (moved.has(f.path)) { f.gone = true; f.checked = false; } });
        if (moved.size > 0) {
            showToast(t('Removed {n} · {size}', { n: fmt(moved.size), count: moved.size, size: humanSize(res.bytes) }));
            pushNotification('success', 'System Folders Removed', t('{n} items, {size}. A backup was kept; restore it from Tools.', { n: fmt(moved.size), count: moved.size, size: humanSize(res.bytes) }));
        }
        if (res.errors && res.errors.length > 0) {
            showToast(t('{n} could not be moved', { n: fmt(res.errors.length), count: res.errors.length }), 'warn');
            pushNotification('warn', 'Some Files Skipped', res.errors.slice(0, 3).join(' · '));
        }
    } catch (e) {
        showToast(errorMessage(e), true);
    }
}
async function trashSelectedResults() {
    let picked = resultFiles.filter(function(f) { return f.checked && !f.gone; });
    if (picked.length === 0 || resultActionBtn.classList.contains('running')) return;
    resultActionBtn.classList.add('running');
    const system = picked.filter(function(f) { return f.tag === 'system'; });
    picked = picked.filter(function(f) { return f.tag !== 'system'; });
    if (system.length > 0) await removeSystemResults(system);
    if (picked.length === 0) {
        resultActionBtn.classList.remove('running');
        renderResultFiles();
        return;
    }
    try {
        const res = await window.__TAURI__.core.invoke('trash_files', { paths: picked.map(function(f) { return f.path; }) });
        const moved = new Set(res.moved || []);
        resultFiles.forEach(function(f) { if (moved.has(f.path)) { f.gone = true; f.checked = false; } });
        renderResultFiles();
        if (moved.size > 0) {
            showToast(t('Moved {n} to Trash · {size}', { n: fmt(moved.size), count: moved.size, size: humanSize(res.bytes) }));
            pushNotification('success', 'Moved to Trash', t('{n} files, {size}. Empty the Trash to free the space.', { n: fmt(moved.size), count: moved.size, size: humanSize(res.bytes) }));
        }
        if (res.errors && res.errors.length > 0) {
            showToast(t('{n} could not be moved', { n: fmt(res.errors.length), count: res.errors.length }), 'warn');
            pushNotification('warn', 'Some Files Skipped', res.errors.slice(0, 3).join(' · '));
        }
    } catch (e) {
        showToast(errorMessage(e), true);
    }
    resultActionBtn.classList.remove('running');
}
const LOG_LINES = [
    'No leftover folders of removed programs were found.',
    'Stopped by the user. The results below are incomplete.',
    'Stopped by the user. Files that were not shredded yet were left in place.',
    'Stopped by the user after {size}. The temporary files were removed.',
    'Overwrote {size} of free space in {path} and removed the temporary files.',
    'stopped: the command did not finish in time',
    'stopped {path}: partly overwritten and not deleted',
    'overwritten but not deleted {path}: {reason}',
    'folder not removed {path}: {reason}',
    'removed link {path}',
    'shredded {path} ({size})',
    'skipped {path}: {reason}',
    'Stopped: these snaps could not be removed: {list}',
    'snapd was left installed.',
    'apt-get purge failed. snapd is still installed.',
    'Could not write {path}: {reason}',
    'Wrote {path}',
    'exit status: {status}',
    'failed to start: {reason}',
    'fstrim failed: {status}',
    'cannot write to this folder: {reason}',
    'write failed: {reason}',
    'cannot read ({reason})',
    '{n} snaps'
];
const LOG_PATTERNS = LOG_LINES.map(function(key) {
    const names = [];
    const source = key.split(/(\{\w+\})/).map(function(part) {
        const m = /^\{(\w+)\}$/.exec(part);
        if (m) { names.push(m[1]); return m[1] === 'reason' || m[1] === 'list' ? '(.+)' : '(.+?)'; }
        return part.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
    }).join('');
    return { key: key, names: names, re: new RegExp('^' + source + '$') };
});
function translateLine(line) {
    for (let i = 0; i < LOG_PATTERNS.length; i++) {
        const p = LOG_PATTERNS[i];
        const m = p.re.exec(line);
        if (!m) continue;
        const vars = {};
        p.names.forEach(function(name, j) { vars[name] = name === 'reason' ? translateLine(m[j + 1]) : m[j + 1]; });
        return t(p.key, vars);
    }
    return t(line);
}
function translateLog(text) {
    return String(text || '').split('\n').map(function(line) {
        const lead = /^\s*/.exec(line)[0];
        const body = line.slice(lead.length);
        return body ? lead + translateLine(body) : line;
    }).join('\n');
}
function partialNote(tool) {
    return tool.id === 'shred' || tool.id === 'shred-folder'
        ? 'Some files were not shredded. See the log below.'
        : 'Some steps did not finish. See the log below.';
}
function showToolResult(tool, res, failure) {
    if (!res && (failure === null || failure === undefined)) failure = 'Nothing was changed, or the run stopped part way. See the log below.';
    const failed = failure !== null && failure !== undefined;
    const items = failed ? [] : (res.items || []);
    setResultFiles(items, tool.id === 'duplicates');
    resultOutput.textContent = failed ? translateLog(failure) : (items.length > 0 ? '' : translateLog(res.output || ''));
    resultOutput.style.display = resultOutput.textContent ? 'block' : 'none';
    resultIssues.innerHTML = '';
    resultIssues.style.display = 'none';
    const stopped = !failed && (res.stats || []).indexOf('stopped') !== -1;
    const partial = !failed && !stopped && (res.stats || []).indexOf('partial') !== -1;
    resultIcon.className = 'modal-icon ' + (failed || stopped || partial ? 'warn' : 'success');
    resultIcon.innerHTML = failed || stopped || partial ? NOTIF_ICONS.warn : NOTIF_ICONS.success;
    resultTitle.textContent = failed ? t('{name} Failed', { name: t(tool.title) })
        : stopped ? t('{name} Stopped', { name: t(tool.title) })
        : partial ? t('Finished With Issues') : t(tool.result.title);
    resultSub.textContent = t(failed ? 'Nothing was changed, or the run stopped part way. See the log below.'
        : (stopped && items.length > 0) ? 'The search was stopped. These results are incomplete.'
        : stopped ? 'The run was stopped before it finished. See the log below.'
        : partial ? partialNote(tool)
        : (items.length > 0 && tool.id === 'duplicates') ? 'Extra copies are preselected. The first copy in each group is kept.'
        : (items.length > 0 && tool.id === 'leftovers') ? 'Nothing is preselected. Check each folder and move only the ones you do not need to the Trash.'
        : (items.length > 0) ? 'Select files to move to the Trash. You can restore them from there.'
        : tool.result.sub);
    statFreedLabel.textContent = t(tool.labels[0]);
    statFilesLabel.textContent = t(tool.labels[1]);
    const stats = failed ? ['—', '—', '—'] : res.stats.map(function(v) { return v === 'stopped' ? t('Stopped') : v === 'partial' ? t('Partial') : translateLine(v); });
    countUp(statFreed, stats[0], 800);
    countUp(statFiles, stats[1], 800);
    countUp(statTime, stats[2], 800);
    resultModal.classList.add('show');
}

let currentCategory = null;
function openDetail(categoryId) {
    const cat = CATEGORIES.find(function(c) { return c.id === categoryId; });
    if (!cat) return;
    currentCategory = cat;
    detailIconEl.innerHTML = cat.icon;
    detailTitleEl.textContent = t(cat.title);
    updateDetailHeader(cat);
    const shown = cat.items.length > 0 ? cat.items : cat.allItems.map(function(i) {
        return Object.assign({}, i, { scanned: true, error: 'missing' });
    });
    detailSubListEl.innerHTML = shown.map(function(item) {
        const pending = !cat.scanned || item.scanned === false;
        const isClean = !pending && !item.error && !hasJunk(item);
        const on = (settings.targets || []).includes(item.id);
        const err = item.scanned === false ? null : item.error;
        const info = err ? errorInfo(err) : null;
        const cls = err ? 'error' : (isClean ? 'clean' : 'has-size');
        const sizeText = err ? info.tag : (pending ? '—' : itemSizeLabel(item));
        return '<label class="ds-item ' + cls + (item.risk ? ' risk-' + item.risk : '') + '">' +
        '<input type="checkbox" value="' + item.id + '"' + (on ? ' checked' : '') + (isClean || err ? ' disabled' : '') + '>' +
        '<span class="ds-box"></span>' +
        '<span class="ds-body">' +
        '<span class="ds-row1">' +
        '<span class="ds-title">' + escapeHtml(t(item.title)) + '</span>' +
        (item.risk ? '<span class="ds-risk ' + item.risk + '">' + escapeHtml(t(item.risk === 'danger' ? 'Risky' : 'Caution')) + '</span>' : '') +
        '<span class="ds-size">' + escapeHtml(sizeText) + '</span>' +
        '</span>' +
        '<span class="ds-sub">' + escapeHtml((err ? info.hint + ' · ' : (!pending && item.partial ? errorInfo(item.partial).hint + ' · ' : '')) + item.path) + '</span>' +
        (item.warning ? '<span class="ds-warn" data-tip="' + escapeHtml(t(item.warning)) + '">' + escapeHtml(t(item.warning)) + '</span>' : '') +
        '</span>' +
        '</label>';
    }).join('');
    detailSubListEl.querySelectorAll('input[type="checkbox"]').forEach(function(el) {
        el.addEventListener('change', function() {
            setTarget(el.value, el.checked);
            updateDetailHeader(cat);
            updateCleanThisState();
            const item = cat.items.find(function(i) { return i.id === el.value; });
            if (el.checked && cat.scanned && item && item.scanned === false) scanCategoryNow(cat);
        });
    });
    updateCleanThisState();
    detailModal.classList.add('show');
}
function updateDetailHeader(cat) {
    if (cat.items.length === 0) {
        detailSubEl.textContent = areasLabel(cat.allItems.length) + ' · ' + errorInfo('missing').hint;
        return;
    }
    const total = categoryTotal(cat);
    detailSubEl.textContent = areasLabel(cat.items.length) + ' · ' + (cat.scanned ? (total > 0 || categoryFiles(cat) === 0 ? humanSize(total) : itemsLabel(categoryFiles(cat))) : t('not scanned'));
}
function detailSelectedItems() {
    if (!currentCategory) return [];
    const on = new Set(settings.targets || []);
    return currentCategory.items.filter(function(i) { return hasJunk(i) && on.has(i.id); });
}
function updateCleanThisState() {
    if (currentCategory && currentCategory.items.length === 0) {
        cleanThisBtn.disabled = true;
        cleanThisBtn.style.opacity = '.45';
        cleanThisBtn.textContent = t('SCAN');
        return;
    }
    if (currentCategory && !currentCategory.scanned) {
        const busy = isBusy() || detailScanning;
        cleanThisBtn.disabled = busy;
        cleanThisBtn.style.opacity = busy ? '.45' : '1';
        cleanThisBtn.textContent = t(detailScanning ? 'SCANNING' : 'SCAN');
        return;
    }
    const n = detailSelectedItems().length;
    cleanThisBtn.disabled = n === 0;
    cleanThisBtn.style.opacity = n === 0 ? '.45' : '1';
    cleanThisBtn.textContent = n === 0 ? t('CLEAN') : t('CLEAN {n}', { n: fmt(n), count: n });
}
let detailScanning = false;
async function scanCategoryNow(cat) {
    if (detailScanning || isBusy()) return;
    detailScanning = true;
    updateCleanThisState();
    const ids = cat.items.map(function(i) { return i.id; });
    try {
        if (hasBridge()) {
            const results = await window.__TAURI__.core.invoke('scan_items', { ids: ids, exclude: settings.exclude || [], keepLocales: keepLocaleList(), keepCookies: settings.keepCookies || [] });
            applyScanResults(cat, results);
        } else {
            await sleep(260);
            cat.scanned = true;
            cat.error = null;
        }
        SFX.scanTick();
    } catch (e) {
        cat.scanned = true;
        cat.error = 'unsupported';
        const msg = errorMessage(e);
        showToast(t('{name} could not be scanned', { name: t(cat.shortTitle) }), true, friendlyError(msg));
        pushNotification('error', 'Scan Failed', t(cat.shortTitle) + ' -> ' + friendlyError(msg));
    }
    detailScanning = false;
    updateCategoryButton(cat);
    if (currentCategory === cat && detailModal.classList.contains('show')) openDetail(cat.id);
    else updateCleanThisState();
}
closeDetailBtn.addEventListener('click', function() { detailModal.classList.remove('show'); });
cleanThisBtn.addEventListener('click', function() {
    if (!currentCategory) return;
    if (!currentCategory.scanned) {
        scanCategoryNow(currentCategory);
        return;
    }
    if (isBusy()) {
        showToast('Wait for the current operation', 'warn');
        return;
    }
    const items = detailSelectedItems();
    if (items.length === 0) return;
    detailModal.classList.remove('show');
    openConfirmModal(items);
});

let state = 'idle';
let current = 0;
let scanLive = null;
const scanLogEl = document.getElementById('scanLog');
function shortPath(p) {
    const max = Math.max(24, Math.floor(((scanLogEl.clientWidth || 300) - 8) / 6.7));
    if (p.length <= max) return p;
    const head = Math.min(14, Math.floor(max / 3));
    return p.slice(0, head) + '…' + p.slice(p.length - (max - head - 1));
}
function setScanLog(path) {
    if (!scanLogEl) return;
    if (!path) { scanLogEl.classList.remove('on'); scanLogEl.removeAttribute('data-tip'); return; }
    scanLogEl.textContent = shortPath(path);
    scanLogEl.setAttribute('data-tip', path);
    scanLogEl.classList.add('on');
}
let lastToggle = 0;
let scanTimer = null;
let cleanProgressTimer = null;
let cleanDurationTimer = null;
let phaseTimer = null;
let cleanFinishTimer = null;
let uiResetTimer = null;
let scanStartTime = 0;
let opToken = 0;

function clearAllTimers() {
    clearTimeout(scanTimer);           scanTimer = null;
    clearInterval(cleanProgressTimer); cleanProgressTimer = null;
    clearTimeout(cleanDurationTimer);  cleanDurationTimer = null;
    clearInterval(phaseTimer);         phaseTimer = null;
    clearTimeout(cleanFinishTimer);    cleanFinishTimer = null;
    clearTimeout(uiResetTimer);        uiResetTimer = null;
}
let statusKey = 'READY';
let hintKey = 'Press the button to start';
let hintVars = null;
function setStatus(key) {
    statusKey = key;
    statusEl.textContent = t(key);
    renderHero();
}
function setHint(key, vars) {
    hintKey = key;
    hintVars = vars || null;
    const text = t(key, vars);
    if (hintEl.textContent === text) return;
    hintEl.textContent = text;
    restartAnim(hintEl, 'hint-in');
}
function restartAnim(el, cls) {
    if (reduceMotion || !el) return;
    el.classList.remove(cls);
    void el.offsetWidth;
    el.classList.add(cls);
}
function easeOut(x) { return 1 - Math.pow(1 - x, 3); }
function countUp(el, text, ms) {
    const s = String(text);
    const dec = numberFormat().format(1.5).charAt(1);
    const grp = numberFormat().format(1000).replace(/\d/g, '').charAt(0) || '';
    const m = s.match(/^([\d.,\s\u00a0\u202f']+)(.*)$/);
    if (!m || reduceMotion) { el.textContent = s; return; }
    let raw = m[1].trim();
    if (grp) raw = raw.split(grp).join('');
    const parts = raw.split(dec);
    const value = parseFloat(parts[0].replace(/[^\d]/g, '') + (parts[1] ? '.' + parts[1].replace(/[^\d]/g, '') : ''));
    if (!isFinite(value)) { el.textContent = s; return; }
    const decimals = parts[1] ? parts[1].replace(/[^\d]/g, '').length : 0;
    const nf = numberFormat(decimals);
    const rest = m[2];
    const lead = m[1].match(/\s$/) ? ' ' : '';
    const start = performance.now();
    const step = function(now) {
        const p = Math.min(1, (now - start) / (ms || 700));
        el.textContent = nf.format(value * easeOut(p)) + lead + rest;
        if (p < 1) requestAnimationFrame(step); else el.textContent = s;
    };
    requestAnimationFrame(step);
}
function isBusy() {
    return state === 'scanning' || state === 'cleaning' || state === 'backing-up';
}
function targetIds() {
    return settings.targets || [];
}
function getScanTargets() {
    const activeIds = targetIds();
    return getAllItems().filter(function(i) { return activeIds.includes(i.id); });
}
function getScanCategories() {
    const activeIds = targetIds();
    return CATEGORIES.filter(function(cat) {
        return cat.items.some(function(i) { return activeIds.includes(i.id); });
    });
}
function getActiveItems() {
    return getScanTargets().filter(hasJunk);
}
function enterFoundState() {
    state = 'found';
    app.classList.remove('is-scanning', 'is-done', 'is-cleaning', 'is-backing-up');
    app.classList.add('is-found');
    setAccent(1);
    setStatus('CLEAN');
    setHint('Press the button to clean');
    setCounter(fmt(getActiveItems().reduce(function(s, i) { return s + (i.files || 0); }, 0)));
}

function hasBridge() {
    const tauri = window.__TAURI__;
    return !!(tauri && tauri.core && tauri.core.invoke);
}

function applyScanResults(cat, results) {
    let denied = 0, missing = 0, okCount = 0;
    let otherCode = null;
    results.forEach(function(r) {
        const item = cat.items.find(function(i) { return i.id === r.id; });
        if (!item) return;
        item.scanned = true;
        if (r.error) {
            item.error = r.error;
            item.sizeBytes = 0;
            item.files = 0;
            item.size = '0 B';
            if (r.error === 'denied') denied++;
            else if (r.error === 'missing') missing++;
            else if (!otherCode) otherCode = r.error;
        } else {
            item.error = null;
            item.partial = r.failure || null;
            item.sizeBytes = r.bytes;
            item.files = r.files;
            item.size = humanSize(r.bytes);
            okCount++;
        }
    });
    cat.scanned = true;
    if (okCount > 0) cat.error = null;
    else if (denied > 0) cat.error = 'denied';
    else if (missing > 0) cat.error = 'missing';
    else if (otherCode) cat.error = otherCode;
}

async function startScan() {
    const active = getScanTargets();
    if (active.length === 0) {
        showToast('Nothing selected', 'warn');
        pushNotification('warn', 'Nothing Selected', 'No cleanup categories are selected. Open Settings and choose what to scan.');
        return;
    }
    clearAllTimers();
    rememberGroup();
    const token = ++opToken;
    const live = function() { return state === 'scanning' && token === opToken; };
    state = 'scanning';
    app.classList.remove('is-done', 'is-found', 'is-cleaning', 'is-backing-up');
    app.classList.add('is-scanning');
    setStatus('STOP');
    current = 0;
    scanStartTime = Date.now();
    setCounter('0');
    setAccent(0);
    playScanStart();
    if (!hasBridge()) {
        showToast('No Rust bridge — showing demo data', 'warn');
        pushNotification('warn', 'Demo Mode', 'window.__TAURI__ not found. Numbers are placeholders.');
    }
    pushNotification('info', 'Scan Started', t('Scanning {n} areas...', { n: fmt(active.length), count: active.length }));

    const cats = getScanCategories();
    const chosen = new Set(targetIds());
    cats.forEach(function(c) {
        c.scanned = false;
        c.error = null;
        c.items.forEach(function(it) { it.scanned = false; if (chosen.has(it.id)) it.error = null; });
    });
    refreshCategoryButtons();

    for (let i = 0; i < cats.length; i++) {
        if (!live()) return;
        const cat = cats[i];
        markScanActive(cat.id);
        setHint('{name} scanning...', { name: t(cat.shortTitle) });

        const ids = cat.items.filter(function(it) { return chosen.has(it.id); }).map(function(it) { return it.id; });
        if (ids.length === 0) { cat.scanned = true; continue; }

        if (hasBridge()) {
            try {
                const mine = { token: token, base: current, kind: 'scan' };
                scanLive = mine;
                let results;
                try {
                    results = await window.__TAURI__.core.invoke('scan_items', { ids: ids, exclude: settings.exclude || [], keepLocales: keepLocaleList(), keepCookies: settings.keepCookies || [], run: token });
                } finally {
                    if (scanLive === mine) scanLive = null;
                }
                if (!live()) return;
                applyScanResults(cat, results);
            } catch (e) {
                if (!live()) return;
                cat.scanned = true;
                cat.error = 'unsupported';
                const msg = errorMessage(e);
                showToast(t('{name} could not be scanned', { name: t(cat.shortTitle) }), true, friendlyError(msg));
                pushNotification('error', 'Scan Failed', t(cat.shortTitle) + ' -> ' + friendlyError(msg));
            }
        } else {
            await sleep(260);
            if (!live()) return;
            cat.scanned = true;
        }

        current = CATEGORIES.reduce(function(s, c) {
            return s + (c.scanned ? c.items.reduce(function(a, it) {
                return a + (chosen.has(it.id) ? (it.files || 0) : 0);
            }, 0) : 0);
        }, 0);
        setCounter(fmt(current));
        setAccent((i + 1) / cats.length);
        updateCategoryButton(cat);
        if (i < cats.length - 1) SFX.scanTick();
    }

    if (!live()) return;
    markScanActive(null);
    setAccent(1);
    setCounter(fmt(current));
    finishScan();
}
function finishScan() {
    clearInterval(phaseTimer);
    setScanLog('');
    markScanActive(null);
    restoreGroup();
    state = 'found';
    app.classList.remove('is-scanning');
    app.classList.add('is-found');
    setStatus('CLEAN');
    setHint('Press the button to clean');
    refreshCategoryButtons();
    const junk = getActiveItems();
    playScanEnd(junk.length > 0);
    const junkBytes = junk.reduce(function(s, i) { return s + i.sizeBytes; }, 0);
    pushNotification('success', 'Scan Complete', junk.length === 0
        ? 'Nothing to clean in the selected areas.'
        : t('{size} in {items} can be cleaned.', { size: humanSize(junkBytes), items: itemsLabel(current) }));
}
function resetScan() {
    clearAllTimers();
    setScanLog('');
    state = 'idle';
    app.classList.remove('is-scanning', 'is-done', 'is-found', 'is-cleaning', 'is-backing-up');
    resetAccent();
    setStatus('READY');
    setHint('Press the button to start');
    setCounter('0');
    current = 0;
    markScanActive(null);
    CATEGORIES.forEach(function(c) { c.scanned = false; c.error = null; });
    refreshCategoryButtons();
}
function stopCurrentOperation() {
    clearAllTimers();
    opToken++;
    scanLive = null;
    setScanLog('');
    if (hasBridge()) window.__TAURI__.core.invoke('cancel_operation').catch(function() {});
    restoreGroup();
    playStop();
    state = 'idle';
    app.classList.remove('is-scanning', 'is-cleaning', 'is-backing-up', 'is-found', 'is-done');
    actionsList.querySelectorAll('.action-btn.scan-active').forEach(function(el) { el.classList.remove('scan-active'); });
    refreshCategoryButtons();
    setAccentAmber();
    setCounter('—');
    setStatus('STOPPED');
    setHint('Operation cancelled');
    pushNotification('warn', 'Operation Stopped', 'Remaining areas were skipped. The area being processed may finish in the background.');
    uiResetTimer = setTimeout(function() {
        resetAccent();
        setCounter('0');
        setStatus('READY');
        setHint('Press the button to start');
    }, 1600);
}
scanBtn.addEventListener('click', function() {
    const now = Date.now();
    if (now - lastToggle < 450) return;
    lastToggle = now;
    if (isBusy()) { stopCurrentOperation(); return; }
    if (state === 'found') {
        const items = getActiveItems();
        if (items.length === 0) {
            showToast('Nothing to clean', 'warn');
            pushNotification('warn', 'Nothing to clean', 'All selected categories are already clean.');
            return;
        }
        openConfirmModal(items);
        return;
    }
    if (state === 'done') { resetScan(); startScan(); return; }
    startScan();
});
scanBtn.addEventListener('keydown', function(e) {
    if (e.key !== 'Enter' && e.key !== ' ') return;
    e.preventDefault();
    scanBtn.click();
});
segBar.addEventListener('click', function(e) {
    const seg = e.target.closest('.seg');
    if (seg) openDetail(seg.dataset.cat);
});
mainAction.addEventListener('click', function() { scanBtn.click(); });
document.getElementById('editSelBtn').addEventListener('click', function() {
    if (isBusy()) { showToast('Wait for the current operation', 'warn'); return; }
    settingsBtn.click();
    showSettingsTab('cleaning');
});
safetyRow.addEventListener('click', function(e) {
    if (!e.target.closest('.safe-chip') || isBusy()) return;
    securityBtn.click();
});

let pendingItems = [];
let cleanStartTime = 0;

let confirmWait = 0;
let confirmWaitTimer = null;
let confirmLabel = '';
function startConfirmWait(seconds) {
    clearInterval(confirmWaitTimer);
    confirmWait = seconds;
    confirmWaitTimer = seconds > 0 ? setInterval(function() {
        confirmWait--;
        if (confirmWait <= 0) { clearInterval(confirmWaitTimer); confirmWaitTimer = null; }
        updateConfirmButton();
    }, 1000) : null;
}
function updateConfirmButton() {
    const needsAck = confirmAckRow.style.display !== 'none';
    const ok = (!needsAck || confirmAck.checked) && confirmWait <= 0;
    confirmCleanBtn.disabled = !ok;
    confirmCleanBtn.style.opacity = '';
    confirmCleanBtn.textContent = confirmLabel + (confirmWait > 0 ? ' · ' + confirmWait : '');
}
function openConfirmModal(items) {
    pendingItems = items;
    const dry = !!settings.dryRun;
    const totalBytes = items.reduce(function(s, i) { return s + i.sizeBytes; }, 0);
    const totalCount = items.reduce(function(s, i) { return s + (i.files || 0); }, 0);
    const size = '<strong>' + escapeHtml(totalBytes > 0 ? humanSize(totalBytes) : itemsLabel(totalCount)) + '</strong>';
    confirmTextEl.innerHTML = escapeHtml(t(dry
        ? 'Dry Run is on. {size} would be removed, nothing will be deleted.'
        : settings.backup
        ? '{size} will be moved to a backup folder. Space is freed only after you delete the backup. Packages, logs and container data cannot be backed up and are skipped.'
        : '{size} will be permanently deleted. This cannot be undone.', { size: '\u0000' })).replace('\u0000', size);
    confirmListEl.innerHTML = items.map(function(i) {
        return '<div class="mi-row ' + (hasJunk(i) ? 'highlight' : '') + (i.risk ? ' risk-' + i.risk : '') + '">' +
        '<span>' + escapeHtml(t(i.title)) + '</span><span>' + escapeHtml(itemSizeLabel(i)) + '</span></div>';
    }).join('') +
    '<div class="mi-row total"><span>' + t('TOTAL') + '</span><span>' + escapeHtml(totalBytes > 0 ? humanSize(totalBytes) : itemsLabel(totalCount)) + '</span></div>';

    const risky = items.filter(function(i) { return i.risk && i.warning; });
    risky.sort(function(a, b) { return (a.risk === 'danger' ? 0 : 1) - (b.risk === 'danger' ? 0 : 1); });
    const hasDanger = risky.some(function(i) { return i.risk === 'danger'; });
    if (risky.length > 0) {
        confirmWarningsEl.innerHTML =
            '<div class="mw-head">' + t(hasDanger ? 'Deep clean: data loss risk' : 'Deep clean: read before continuing') + '</div>' +
            risky.map(function(i) {
                return '<div class="mw-row ' + i.risk + '"><strong>' + escapeHtml(t(i.title)) + '</strong><span>' + escapeHtml(t(i.warning)) + '</span></div>';
            }).join('');
        confirmWarningsEl.style.display = 'flex';
    } else {
        confirmWarningsEl.innerHTML = '';
        confirmWarningsEl.style.display = 'none';
    }
    confirmAck.checked = false;
    confirmAckRow.style.display = (risky.length > 0 && !dry) ? 'flex' : 'none';
    confirmLabel = t(dry ? 'CHECK' : 'CLEAN');
    confirmCleanBtn.className = (hasDanger && !dry) ? 'btn-confirm-exit' : 'btn-confirm';
    startConfirmWait(dry ? 0 : (risky.length > 0 ? 3 : 2));
    updateConfirmButton();
    confirmModal.classList.add('show');
}
confirmAck.addEventListener('change', updateConfirmButton);
cancelCleanBtn.addEventListener('click', function() { confirmModal.classList.remove('show'); pendingItems = []; });
confirmCleanBtn.addEventListener('click', function() {
    if (confirmCleanBtn.disabled) return;
    confirmModal.classList.remove('show');
    const queued = pendingItems; pendingItems = [];
    runClean(queued);
});
function runClean(items) {
    if (!items || items.length === 0) {
        showToast('Nothing to clean', 'warn');
        return;
    }
    if (isBusy()) {
        showToast('Wait for the current operation', 'warn');
        return;
    }
    doActualClean(items);
}
async function doActualClean(items) {
    if (!items || items.length === 0) {
        showToast('Nothing to clean', 'warn');
        return;
    }
    clearAllTimers();
    const token = ++opToken;
    const live = function() { return state === 'cleaning' && token === opToken; };
    rememberGroup();
    state = 'cleaning';
    app.classList.remove('is-found', 'is-scanning', 'is-done', 'is-backing-up');
    app.classList.add('is-cleaning');

    const dry = !!settings.dryRun;
    const backup = !dry && !!settings.backup;
    const backupId = backup ? String(Date.now()) : null;
    const chosen = new Set(items.map(function(i) { return i.id; }));
    const startCount = items.reduce(function(s, i) { return s + (i.files || 0); }, 0);
    const cats = CATEGORIES.filter(function(c) {
        return c.items.some(function(i) { return chosen.has(i.id); });
    });
    cleaningCats = cats.map(function(c) { return c.id; });

    setStatus('STOP');
    setCounter(fmt(startCount));
    setAccent(1);
    cleanStartTime = Date.now();
    playCleanStart();

    let freedBytes = 0;
    let freedFiles = 0;
    const failures = [];
    const allPaths = [];

    for (let c = 0; c < cats.length; c++) {
        if (!live()) return;
        const cat = cats[c];
        markScanActive(cat.id);
        setHint(dry ? '{name} checking...' : backup ? '{name} backing up...' : '{name} cleaning...', { name: t(cat.shortTitle) });

        const ids = cat.items.filter(function(i) { return chosen.has(i.id); })
                             .map(function(i) { return i.id; });
        let results;
        if (hasBridge()) {
            const mine = { token: token, base: freedFiles, start: startCount, kind: 'clean' };
            scanLive = mine;
            try {
                results = await window.__TAURI__.core.invoke('clean_items', {
                    ids: ids, dryRun: dry, protectSystem: !!settings.protect, backup: backup, exclude: settings.exclude || [],
                    keepLocales: keepLocaleList(), keepCookies: settings.keepCookies || [], overwrite: !!settings.overwrite && !backup, backupId: backupId, run: token
                });
            } catch (e) {
                const msg = errorMessage(e);
                showToast(t('{name} could not be cleaned', { name: t(cat.shortTitle) }), true, friendlyError(msg));
                pushNotification('error', 'Clean Failed', t(cat.shortTitle) + ' -> ' + friendlyError(msg));
                results = ids.map(function(id) {
                    return { id: id, bytes: 0, files: 0, error: 'unsupported', paths: [] };
                });
            } finally {
                if (scanLive === mine) scanLive = null;
            }
        } else {
            await sleep(280);
            results = ids.map(function(id) {
                const it = cat.items.find(function(x) { return x.id === id; });
                return { id: id, bytes: it.sizeBytes || 0, files: it.files || 0, error: null, paths: [] };
            });
        }
        if (!live()) return;

        results.forEach(function(r) {
            const item = cat.items.find(function(i) { return i.id === r.id; });
            if (!item) return;
            if (r.error) {
                item.error = r.error;
                failures.push({ title: t(item.title), reason: errorInfo(r.error).hint });
                return;
            }
            item.error = null;
            if (r.failed > 0) {
                failures.push({ title: t(item.title), reason: t('{n} skipped · {reason}', { n: fmt(r.failed), count: r.failed, reason: errorInfo(r.failure).hint }) });
            }
            freedBytes += r.bytes || 0;
            freedFiles += r.files || 0;
            if (r.paths) {
                r.paths.forEach(function(p) { if (allPaths.length < 500) allPaths.push(p); });
            }
            if (!dry) {
                const leftBytes = r.failed > 0 ? Math.max(0, item.sizeBytes - (r.bytes || 0)) : 0;
                item.sizeBytes = leftBytes;
                item.size = humanSize(leftBytes);
                item.files = r.failed > 0 ? r.failed : 0;
                item.partial = r.failure || null;
                if (r.failed > 0 && r.failure === 'denied') item.error = 'denied';
            }
        });

        const remaining = Math.max(0, startCount - freedFiles);
        setCounter(fmt(remaining));
        setAccent(startCount > 0 ? remaining / startCount : 0);
        cat.scanned = true;
        updateCategoryButton(cat);
        if (c < cats.length - 1) SFX.cleanTick();
    }

    if (!live()) return;

    state = 'done';
    setScanLog('');
    markScanActive(null);
    restoreGroup();
    app.classList.remove('is-cleaning');
    app.classList.add('is-done');
    setAccentGreen();
    setCounter('0');
    setStatus(dry ? 'CHECKED' : 'CLEANED');
    setHint(dry ? 'Dry run complete' : 'All clean ✓');
    playCleanEnd();

    if (currentCategory && detailModal.classList.contains('show')) openDetail(currentCategory.id);
    updateDiskBar();
    if (!dry && freedFiles > 0) recordHistory(backup ? 0 : freedBytes);

    showCleanResult({
        dry: dry,
        freed: humanSize(freedBytes),
        files: freedFiles,
        seconds: ((Date.now() - cleanStartTime) / 1000).toFixed(1),
        failures: failures,
        paths: allPaths,
        total: items.length,
        backup: backup
    });

    uiResetTimer = setTimeout(function() {
        app.classList.remove('is-done');
        const left = getActiveItems();
        if (left.length > 0) {
            enterFoundState();
        } else {
            state = 'idle';
            resetAccent();
            setStatus('READY');
            setHint('Press the button to start');
            setCounter('0');
        }
        refreshCategoryButtons();
    }, 2200);
}
closeResultBtn.addEventListener('click', function() { resultModal.classList.remove('show'); });

async function openExternal(url) {
    try {
        const tauri = window.__TAURI__;
        if (tauri && tauri.opener && tauri.opener.openUrl) { await tauri.opener.openUrl(url); return; }
        if (tauri && tauri.core && tauri.core.invoke) { await tauri.core.invoke('plugin:opener|open_url', { url: url }); return; }
        throw new Error('opener plugin missing');
    } catch (err) {
        const reason = (err && err.message) ? err.message : String(err);
        console.error('openExternal failed', url, err);
        showToast(reason, true);
    }
}
function closeModal(el) {
    el.classList.remove('show');
    if (el === confirmModal) pendingItems = [];
    if (el === toolConfirmModal) pendingTool = null;
}
function closeTopLayer() {
    const modals = [toolConfirmModal, confirmModal, resultModal, detailModal];
    for (let i = 0; i < modals.length; i++) {
        if (modals[i].classList.contains('show')) {
            closeModal(modals[i]);
            return true;
        }
    }
    if (app.classList.contains('notif-open')) { closeNotifications(); return true; }
    if (app.classList.contains('sys-open')) { closeSys(); return true; }
    if (app.classList.contains('settings-open')) { leavePanels(); return true; }
    if (app.classList.contains('tools-open')) { app.classList.remove('tools-open'); return true; }
    if (app.classList.contains('theme-open')) { app.classList.remove('theme-open'); return true; }
    return false;
}
document.addEventListener('keydown', function(e) {
    if (e.key !== 'Escape') return;
    if (closeTopLayer()) return;
    if (isBusy()) stopCurrentOperation();
});

window.addEventListener('error', function(e) {
    showToast('Something went wrong in Hans', true, e.message || '');
    pushNotification('error', 'Script Error', (e.message || '') + ' @ ' + (e.lineno || '?'));
});
window.addEventListener('unhandledrejection', function(e) {
    const msg = errorMessage(e.reason);
    showToast('A command did not finish', true, friendlyError(msg));
    pushNotification('error', 'Command Failed', friendlyError(msg));
});
[toolConfirmModal, confirmModal, detailModal, resultModal].forEach(function(el) {
    el.addEventListener('mousedown', function(e) {
        if (e.target === el) closeModal(el);
    });
});

document.addEventListener('click', function(e) {
    const link = e.target.closest('a[href^="http"]');
    if (!link) return;
    e.preventDefault();
    openExternal(link.getAttribute('href'));
});

let advancedWarned = false;
listTabs.addEventListener('click', function(e) {
    const tab = e.target.closest('.list-tab');
    if (!tab) return;
    if (tab.dataset.group === 'advanced' && !advancedWarned) {
        advancedWarned = true;
        showToast('Advanced areas can affect installed apps. Check each item before cleaning.', 'warn');
    }
    if (returnGroup !== null) returnGroup = tab.dataset.group;
    setListGroup(tab.dataset.group);
});
const securityBtn = document.getElementById('securityBtn');
const settingsTitle = document.getElementById('settingsTitle');
function openSettingsPanel(security) {
    if (isBusy()) { showToast('Wait for the current operation', 'warn'); return; }
    const open = app.classList.contains('settings-open');
    if (open && app.classList.contains('security-mode') === security) return;
    if (!open) { leavePanels(); syncUIFromSettings(); }
    app.classList.toggle('security-mode', security);
    const key = security ? 'Security' : 'Settings';
    settingsTitle.dataset.i18n = key;
    settingsTitle.textContent = t(key);
    if (security) showSettingsTab('security');
    else if (settingsTab === 'security') showSettingsTab('general');
    app.classList.add('settings-open');
    updateSettingsScroll();
}
settingsBtn.addEventListener('click', function() { openSettingsPanel(false); });
securityBtn.addEventListener('click', function() { openSettingsPanel(true); });
closeSettingsBtn.addEventListener('click', function() {
    if (!app.classList.contains('settings-open')) return;
    app.classList.remove('settings-open');
    requestAnimationFrame(function() { saveSettings(false); });
});
toolsBtn.addEventListener('click', function() {
    if (isBusy()) { showToast('Wait for the current operation', 'warn'); return; }
    leavePanels();
    renderTools();
    app.classList.add('tools-open');
});
closeToolsBtn.addEventListener('click', function() {
    app.classList.remove('tools-open');
});
exitBtn.addEventListener('click', function() {
    if (isBusy()) {
        opToken++;
        if (hasBridge()) window.__TAURI__.core.invoke('cancel_operation').catch(function() {});
    }
    setTimeout(async function() {
        try {
            if (window.__TAURI__ && window.__TAURI__.window) {
                await window.__TAURI__.window.getCurrentWindow().close();
                return;
            }
        } catch (e) {}
        try { window.close(); } catch (e) {}
        setTimeout(function() {
            if (!window.closed) {
                document.body.innerHTML = '<div style="display:grid;place-items:center;height:100vh;color:#9a9aa2;font-family:sans-serif;font-size:14px;text-align:center;padding:20px;">' +
                '<div><strong style="color:#ececf0;font-size:18px;display:block;margin-bottom:8px;">Hans Cleaner closed</strong>You can close this window.</div></div>';
            }
        }, 400);
    }, 150);
});

const CLICK_SOUND = '.list-tab, .settings-tab, .theme-card, .btn-cancel, .btn-confirm, .mini-btn, .link-btn, .toggle-all, .reset-btn, .back-btn, .lang-current, .action-btn, .exclude-remove, .notif-clear, .safe-chip, .seg';
document.addEventListener('click', function(e) {
    const nav = e.target.closest('.nav-item');
    if (nav) { if (!nav.disabled) SFX.panel(); return; }
    const el = e.target.closest(CLICK_SOUND);
    if (el && !el.disabled) SFX.click();
}, true);
document.addEventListener('change', function(e) {
    const el = e.target;
    if (el && el.type === 'checkbox' && el.id !== 'optSound') SFX.toggle(el.checked);
}, true);

const DRAG_ZONE = 34;
const NO_DRAG = 'button, a, input, select, textarea, label, [role="button"], [contenteditable], .modal-card, .seg, .safe-chip';
document.addEventListener('mousedown', function(e) {
    if (e.button !== 0 || !window.__TAURI__ || !window.__TAURI__.window) return;
    if (e.target.closest(NO_DRAG)) return;
    const box = app.getBoundingClientRect();
    const inZone = e.clientY >= box.top && e.clientY - box.top <= DRAG_ZONE && e.clientX >= box.left && e.clientX <= box.right;
    if (!inZone && !e.target.closest('[data-drag]')) return;
    e.preventDefault();
    window.__TAURI__.window.getCurrentWindow().startDragging().catch(function() {});
});

const tipEl = document.createElement('div');
tipEl.className = 'tip';
tipEl.setAttribute('role', 'tooltip');
document.body.appendChild(tipEl);
let tipTarget = null;
let tipTimer = null;
function tipText(el) {
    if (el.hasAttribute('title')) {
        const v = el.getAttribute('title');
        el.removeAttribute('title');
        if (v) el.setAttribute('data-tip', v);
    }
    return el.getAttribute('data-tip') || el.getAttribute('data-tip-right') || '';
}
function hideTip() {
    clearTimeout(tipTimer);
    tipTarget = null;
    tipEl.classList.remove('show');
}
function placeTip(el) {
    const r = el.getBoundingClientRect();
    const box = app.getBoundingClientRect();
    const w = tipEl.offsetWidth, h = tipEl.offsetHeight;
    let below = r.top - h - 10 < box.top + 4;
    let top = below ? r.bottom + 9 : r.top - h - 9;
    let left = r.left + r.width / 2 - w / 2;
    left = Math.max(box.left + 6, Math.min(left, box.right - w - 6));
    tipEl.classList.toggle('below', below);
    tipEl.style.left = Math.round(left) + 'px';
    tipEl.style.top = Math.round(top) + 'px';
    tipEl.style.setProperty('--ax', Math.round(Math.max(10, Math.min(w - 10, r.left + r.width / 2 - left))) + 'px');
}
document.addEventListener('mouseover', function(e) {
    const el = e.target.closest('[title], [data-tip], [data-tip-right]');
    if (el === tipTarget) return;
    hideTip();
    if (!el) return;
    const text = tipText(el);
    if (!text) return;
    tipTarget = el;
    tipTimer = setTimeout(function() {
        if (tipTarget !== el || !el.isConnected) return;
        tipEl.textContent = text;
        placeTip(el);
        tipEl.classList.add('show');
    }, 350);
});
document.addEventListener('mousedown', hideTip, true);
document.documentElement.addEventListener('mouseleave', hideTip);
document.addEventListener('scroll', hideTip, true);
window.addEventListener('blur', hideTip);

const TOAST_STYLES = { ok: 'p12', err: 'p4', warn: 'p2', info: 'p13' };
const TOAST_LIMIT = 3;
function dismissToast(wrap) {
    if (!wrap || wrap.classList.contains('out')) return;
    clearTimeout(wrap._timer);
    wrap.classList.add('out');
    wrap.addEventListener('transitionend', function(e) {
        if (e.propertyName === 'grid-template-rows') wrap.remove();
    }, { once: true });
    setTimeout(function() { if (wrap.isConnected) wrap.remove(); }, 700);
}
function armToast(wrap, ms) {
    clearTimeout(wrap._timer);
    wrap._timer = setTimeout(function() { dismissToast(wrap); }, ms);
}
function showToast(msg, kind, sub) {
    if (kind === true) SFX.error();
    msg = kind === true ? friendlyError(t(msg)) : t(msg);
    sub = sub ? t(sub) : sub;
    const type = kind === true ? 'err' : (typeof kind === 'string' && TOAST_STYLES[kind] ? kind : 'ok');
    const live = Array.prototype.filter.call(toastStack.children, function(w) { return !w.classList.contains('out'); });
    const same = live.find(function(w) { return w._msg === msg && w._type === type && w._sub === (sub || ''); });
    if (same) { if (!same._hover) armToast(same, 3200); return; }
    while (live.length >= TOAST_LIMIT) dismissToast(live.shift());
    const wrap = document.createElement('div');
    wrap.className = 'toast-wrap';
    wrap._msg = msg;
    wrap._type = type;
    wrap._sub = sub || '';
    const card = document.createElement('div');
    card.className = 'toast-card ' + TOAST_STYLES[type] + ' ' + type;
    card.setAttribute('role', type === 'err' ? 'alert' : 'status');
    card.innerHTML = '<span class="sweep"></span>' +
        '<span class="msg">' + escapeHtml(msg) + '</span>' +
        (sub ? '<span class="sub">' + escapeHtml(sub) + '</span>' : '') +
        '<button class="x" type="button" aria-label="Close">&times;</button>';
    wrap.appendChild(card);
    toastStack.appendChild(wrap);
    card.querySelector('.x').addEventListener('click', function(e) { e.stopPropagation(); dismissToast(wrap); });
    card.addEventListener('keydown', function(e) { if (e.key === 'Escape') { e.stopPropagation(); dismissToast(wrap); } });
    card.addEventListener('mouseenter', function() { wrap._hover = true; clearTimeout(wrap._timer); });
    card.addEventListener('mouseleave', function() { wrap._hover = false; armToast(wrap, 1600); });
    armToast(wrap, type === 'err' ? 4200 : 3000);
}

if (hasBridge()) {
    getKnownItems().forEach(function(i) { i.sizeBytes = 0; i.files = 0; i.size = '0 B'; });
}
resultActionBtn.addEventListener('click', trashSelectedResults);
loadSettings();
applyTheme();
setLanguage(resolveLanguage(settings.language || 'auto', null));
applyStaticI18n();
heroReady = true;
SFX.open();
savePreset();
setStatus('READY');
setHint('Press the button to start');
renderCategories();
renderSettings();
renderTools();
renderNotifications();
updateBellBadge();
updateDiskBar();
loadSystemInfo();
if (window.__TAURI__ && window.__TAURI__.event && window.__TAURI__.event.listen) {
    window.__TAURI__.event.listen('shred-request', function(e) {
        handleShredRequest(e && e.payload);
    });
    window.__TAURI__.event.listen('tool-progress', function(e) {
        const data = e && e.payload ? e.payload : {};
        const tool = TOOLS.find(function(x) { return x.id === data.id; });
        const run = tool ? runningTools[tool.id] : null;
        if (!run || (data.run && run.run && data.run !== run.run)) return;
        run.percent = Math.max(0, Math.min(100, Math.round(Number(data.percent) || 0)));
        refreshToolButton(tool);
    });
    window.__TAURI__.event.listen('op-progress', function(e) {
        const data = e && e.payload ? e.payload : {};
        const files = Number(data.files) || 0;
        const live = scanLive;
        if (!live || live.token !== opToken || Number(data.run) !== live.token) return;
        if (data.path && (state === 'scanning' || state === 'cleaning')) setScanLog(String(data.path));
        if (live.kind === 'scan' && state === 'scanning') {
            setCounter(fmt(live.base + files));
        } else if (live.kind === 'clean' && state === 'cleaning') {
            const remaining = Math.max(0, live.start - live.base - files);
            setCounter(fmt(remaining));
            setAccent(live.start > 0 ? remaining / live.start : 0);
        }
    });
    window.__TAURI__.event.listen('privileges-lost', function() {
        if (!isRoot) return;
        isRoot = false;
        rootChip.style.display = 'none';
        renderTools();
        showToast('Root access ended', 'warn');
        pushNotification('warn', 'Root Access Ended', 'The privileged helper stopped. System areas are restricted until you unlock again.');
    });
}

setTimeout(function() {
    if (splash && splash.parentNode) splash.parentNode.removeChild(splash);
}, 4100);

setTimeout(function() {
    safetyNoteVisible = true;
    if (!app.classList.contains('notif-open')) unreadCount++;
    updateBellBadge();
    renderNotifications();
    showToast('Please read the safety note in Notifications before you clean', 'warn');
    if (!hasBridge()) pushNotification('info', 'Demo Mode', 'Demo mode: the Rust backend is not connected, numbers are placeholders.');
}, 1800);

const sysPanel = document.getElementById('sysPanel');
const sysBody = document.getElementById('sysBody');
const sysTabs = document.getElementById('sysTabs');
const sysSearch = document.getElementById('sysSearch');
const sysTitle = document.getElementById('sysTitle');
const SYS_TITLES = { system: 'System', processes: 'Processes', startup: 'Startup', packages: 'Packages', search: 'File Search' };
const SYS_TABS = {
    system: [['info', 'Overview'], ['hosts', 'Hosts']],
    startup: [['apps', 'Startup Apps'], ['services', 'Services']],
    packages: [['list', 'Installed'], ['repos', 'Repositories']]
};
function sysInvoke(cmd, args) {
    if (!hasBridge()) return Promise.reject(new Error('Rust bridge missing'));
    return window.__TAURI__.core.invoke(cmd, args || {});
}
function sysTab() { return SYS_TABS[sysState.mode] ? sysState.tabs[sysState.mode] : null; }
function sysView() { return sysState.mode + (sysTab() ? ':' + sysTab() : ''); }
function stopSysTimer() { clearInterval(sysState.timer); sysState.timer = null; }
function closeSys() {
    stopSysTimer();
    if (sysState.search.running && hasBridge()) window.__TAURI__.core.invoke('file_search_cancel').catch(function() {});
    app.classList.remove('sys-open');
}
function openSys(mode) {
    if (app.classList.contains('sys-open') && sysState.mode === mode) return;
    leavePanels();
    sysState.mode = mode;
    sysState.armed = null;
    sysSearch.value = '';
    app.classList.add('sys-open');
    syncNav();
    renderSysHeader();
    loadSys(true);
}
function renderSysHeader() {
    sysTitle.textContent = t(SYS_TITLES[sysState.mode]);
    const tabs = SYS_TABS[sysState.mode];
    sysTabs.style.display = tabs ? '' : 'none';
    sysTabs.innerHTML = tabs ? tabs.map(function(tb) {
        return '<button type="button" class="settings-tab' + (sysTab() === tb[0] ? ' active' : '') + '" data-tab="' + tb[0] + '">' + escapeHtml(t(tb[1])) + '</button>';
    }).join('') : '';
    const view = sysView();
    const searchable = view === 'processes' || view === 'startup:services' || view === 'packages:list' || view === 'startup:apps';
    sysSearch.style.display = searchable ? '' : 'none';
    sysSearch.placeholder = t('Search');
    document.getElementById('sysRefresh').style.display = view === 'system:info' || view === 'search' ? 'none' : '';
}
sysTabs.addEventListener('click', function(e) {
    const b = e.target.closest('.settings-tab');
    if (!b) return;
    sysState.tabs[sysState.mode] = b.dataset.tab;
    sysState.armed = null;
    sysSearch.value = '';
    renderSysHeader();
    loadSys(true);
});
document.querySelectorAll('.sys-nav').forEach(function(b) {
    b.addEventListener('click', function() {
        openSys(b.dataset.sys);
    });
});
document.getElementById('sysRefresh').addEventListener('click', function() { loadSys(true); });
let sysSearchTimer = null;
sysSearch.addEventListener('input', function() {
    clearTimeout(sysSearchTimer);
    sysSearchTimer = setTimeout(renderSys, 120);
});
function sysQuery() { return sysSearch.value.trim().toLowerCase(); }
function sysMatch() {
    const q = sysQuery();
    if (!q) return function() { return true; };
    return function() {
        for (let i = 0; i < arguments.length; i++) if (String(arguments[i] || '').toLowerCase().indexOf(q) !== -1) return true;
        return false;
    };
}
function sysLoading() { sysBody.innerHTML = '<div class="sys-empty"><span class="sys-spin"></span>' + escapeHtml(t('Loading...')) + '</div>'; }
function sysError(e) { sysBody.innerHTML = '<div class="sys-empty error">' + escapeHtml(t(errorMessage(e))) + '</div>'; }
async function loadSys(fresh) {
    stopSysTimer();
    const view = sysView();
    const mine = function() { return app.classList.contains('sys-open') && sysView() === view; };
    if (fresh) {
        sysLoading();
        sysBody.classList.add('fresh');
        clearTimeout(sysState.freshTimer);
        sysState.freshTimer = setTimeout(function() { sysBody.classList.remove('fresh'); }, 1500);
    }
    try {
        if (view === 'search') { renderSys(); return; }
        if (view === 'system:hosts') sysState.data.hosts = await sysInvoke('hosts_list');
        if (view === 'system:info') {
            if (!sysState.data.overview || fresh) sysState.data.overview = await sysInvoke('sys_overview');
            await sysInvoke('sys_resources');
            if (!mine()) return;
            renderSys();
            const tick = async function() {
                if (!mine()) { stopSysTimer(); return; }
                try { pushResources(await sysInvoke('sys_resources')); } catch (e) {}
            };
            sysState.timer = setInterval(tick, 1000);
            startSysAnim();
            return;
        }
        if (view === 'processes') {
            await sysInvoke('sys_processes');
            await sleep(400);
            sysState.data.processes = await sysInvoke('sys_processes');
            if (!mine()) return;
            renderSys();
            startProcTimer();
            return;
        }
        if (view === 'startup:apps') sysState.data.startup = await sysInvoke('startup_list');
        if (view === 'startup:services') sysState.data.services = await sysInvoke('services_list', { user: sysState.tabs.services === 'user' });
        if (view === 'packages:list') sysState.data.packages = await sysInvoke('packages_list');
        if (view === 'packages:repos') sysState.data.repos = await sysInvoke('repos_list');
        if (!mine()) return;
        renderSys();
    } catch (e) {
        if (mine()) sysError(e);
    }
}
function renderSys() {
    const view = sysView();
    if (view === 'system:info') return renderSystemView();
    if (view === 'system:hosts') return renderHosts();
    if (view === 'search') return renderSearch();
    if (view === 'processes') return renderProcesses();
    if (view === 'startup:apps') return renderStartup();
    if (view === 'startup:services') return renderServices();
    if (view === 'packages:list') return renderPackages();
    if (view === 'packages:repos') return renderRepos();
}
function fmtUptime(sec) {
    const d = Math.floor(sec / 86400), h = Math.floor(sec % 86400 / 3600), m = Math.floor(sec % 3600 / 60);
    return (d ? d + t('d') + ' ' : '') + (h || d ? h + t('h') + ' ' : '') + m + t('m');
}
function rate(n) { return humanSize(n) + '/s'; }
function infoRow(label, value) {
    return value ? '<div class="sys-info-row"><span>' + escapeHtml(t(label)) + '</span><b data-tip="' + escapeHtml(value) + '">' + escapeHtml(value) + '</b></div>' : '';
}
const SYS_CHARTS = {
    cpu: { label: 'Processor', series: [['cpu', 'acc']], max: 100, perCore: true },
    mem: { label: 'Memory', series: [['mem', '#ffab2e']], max: 100 },
    swap: { label: 'Swap', series: [['swap', '#ff7a9c']], max: 100 },
    net: { label: 'Network', series: [['rx', '#4ade80'], ['tx', '#5ccfff']], auto: true },
    disk: { label: 'Disk activity', series: [['rd', '#5ccfff'], ['wr', '#ffd23f']], auto: true },
    load: { label: 'Load average', series: [['load', '#a78bfa']], load: true }
};
function chartHtml(id, cls) {
    return '<div class="chart' + (cls ? ' ' + cls : '') + '" data-chart="' + id + '">' +
        '<div class="chart-head"><span class="chart-label">' + escapeHtml(t(SYS_CHARTS[id].label)) + '</span>' +
        '<span class="chart-val"><b id="chartV_' + id + '">—</b><small id="chartS_' + id + '"></small></span></div>' +
        '<div class="chart-box"><canvas id="sysG_' + id + '"></canvas></div></div>';
}
function renderSystemView() {
    const o = sysState.data.overview || {};
    const pk = (o.packages || []).map(function(p) { return fmt(p[1]) + ' ' + p[0]; }).join(', ');
    const disks = (o.disks || []).map(function(d) {
        const pct = d.total ? Math.round(d.used / d.total * 100) : 0;
        return '<div class="sys-disk"><div class="sys-disk-top"><b>' + escapeHtml(d.mount) + '</b><span>' + escapeHtml(d.fs) + ' · ' + humanSize(d.used) + ' / ' + humanSize(d.total) + '</span></div>' +
            '<div class="sys-bar"><i class="' + (pct > 90 ? 'danger' : pct > 75 ? 'warn' : '') + '" style="width:' + pct + '%"></i></div></div>';
    }).join('');
    const cores = Math.max(1, o.cpu_cores || (sysState.last && sysState.last.cores.length) || 1);
    sysBody.innerHTML =
        '<div class="sys-grid">' +
        '<div class="sys-left">' +
        '<section class="sys-card sys-info">' +
        '<div class="sys-card-title">' + escapeHtml(t('Computer')) + '</div>' +
        infoRow('Name', o.hostname) + infoRow('System', o.os) + infoRow('Kernel', (o.kernel || '') + (o.arch ? ' · ' + o.arch : '')) +
        infoRow('Desktop', [o.desktop, o.session].filter(Boolean).join(' · ')) + infoRow('Processor', (o.cpu_model || '') + (o.cpu_cores ? ' · ' + o.cpu_cores + ' ' + t('threads') : '')) +
        infoRow('Graphics', (o.gpu || []).join(', ')) + infoRow('Memory', o.mem_total ? humanSize(o.mem_total) : '') + infoRow('Swap', o.swap_total ? humanSize(o.swap_total) : '') +
        infoRow('Packages', pk) + infoRow('Shell', o.shell) +
        '<div class="sys-info-row"><span>' + escapeHtml(t('Uptime')) + '</span><b id="sysUptime">' + escapeHtml(fmtUptime(o.uptime || 0)) + '</b></div>' +
        '</section>' +
        '<section class="sys-card sys-disks"><div class="sys-card-title">' + escapeHtml(t('Drives')) + '</div>' + disks + '</section>' +
        '</div>' +
        '<section class="sys-card sys-live">' +
        chartHtml('cpu', 'big') +
        '<div class="core-grid' + (cores > 8 ? ' dense' : '') + '" id="sysCores">' + Array.from({ length: cores }, function(_, i) {
            return '<div class="core-meter"><span class="core-name" style="color:' + coreColor(i, cores) + '">' + (i + 1) + '</span><span class="core-track"><i id="core_' + i + '"></i></span><span class="core-val" id="coreV_' + i + '">0%</span></div>';
        }).join('') + '</div>' +
        '<div class="chart-row">' + chartHtml('mem') + chartHtml('swap') + '</div>' +
        '<div class="chart-row">' + chartHtml('net') + chartHtml('disk') + '</div>' +
        chartHtml('load', 'thin') +
        '</section>' +
        '</div>';
    sysState.uptimeBase = { at: Date.now(), sec: o.uptime || 0 };
    sysState.scale = {};
    renderUpdateBanner();
    if (sysState.last) updateSysValues(sysState.last);
    startSysAnim();
}
function sysGraph(id) { return chartHtml(id); }
function setChart(id, value, sub) {
    const v = document.getElementById('chartV_' + id), s = document.getElementById('chartS_' + id);
    if (v) v.textContent = value;
    if (s) s.textContent = sub || '';
}
function updateSysValues(r) {
    if (!document.getElementById('chartV_cpu')) return;
    const memPct = r.mem_total ? r.mem_used / r.mem_total * 100 : 0;
    setChart('cpu', Math.round(r.cpu) + '%', (r.cores || []).length + ' ' + t('threads'));
    const cpuV = document.getElementById('chartV_cpu');
    if (cpuV) {
        const lc = loadColor(r.cpu);
        const col = 'hsl(' + lc[0] + ',' + lc[1] + '%,' + lc[2] + '%)';
        cpuV.style.color = col;
        cpuV.style.textShadow = '0 0 14px hsla(' + lc[0] + ',' + lc[1] + '%,' + lc[2] + '%,.45)';
    }
    setChart('mem', Math.round(memPct) + '%', humanSize(r.mem_used) + ' / ' + humanSize(r.mem_total));
    setChart('swap', r.swap_total ? Math.round(r.swap_used / r.swap_total * 100) + '%' : '—', r.swap_total ? humanSize(r.swap_used) + ' / ' + humanSize(r.swap_total) : '');
    setChart('net', '↓ ' + rate(r.net_rx), '↑ ' + rate(r.net_tx));
    setChart('disk', rate(r.disk_read), t('write') + ' ' + rate(r.disk_write));
    setChart('load', r.load[0].toFixed(2), r.load[1].toFixed(2) + ' · ' + r.load[2].toFixed(2));
    (r.cores || []).forEach(function(c, i) {
        const bar = document.getElementById('core_' + i), val = document.getElementById('coreV_' + i);
        if (!bar) return;
        bar.style.width = Math.max(1, Math.round(c)) + '%';
        bar.className = c >= 85 ? 'hot' : c >= 60 ? 'warm' : '';
        val.textContent = Math.round(c) + '%';
    });
    const up = document.getElementById('sysUptime');
    if (up && sysState.uptimeBase) up.textContent = fmtUptime(sysState.uptimeBase.sec + (Date.now() - sysState.uptimeBase.at) / 1000);
}
function pushResources(r) {
    const h = sysState.hist;
    const push = function(arr, v) { arr.push(v); if (arr.length > 62) arr.shift(); };
    push(h.cpu, r.cpu); push(h.mem, r.mem_total ? r.mem_used / r.mem_total * 100 : 0);
    push(h.rx, r.net_rx); push(h.tx, r.net_tx); push(h.rd, r.disk_read); push(h.wr, r.disk_write);
    push(h.load, r.load[0]); push(h.swap, r.swap_total ? r.swap_used / r.swap_total * 100 : 0);
    (r.cores || []).forEach(function(v, i) { if (!h.cores[i]) h.cores[i] = []; push(h.cores[i], v); });
    const now = performance.now();
    sysState.interval = sysState.sampleAt ? Math.min(2000, Math.max(400, now - sysState.sampleAt)) : 1000;
    sysState.sampleAt = now;
    sysState.last = r;
    sysState.ticks = (sysState.ticks || 0) + 1;
    if (sysState.ticks % 5 === 0) checkAlerts(r);
    if (sysView() !== 'system:info') return;
    updateSysValues(r);
}
function startSysAnim() {
    if (sysState.anim) return;
    let lastDraw = 0;
    const loop = function(now) {
        if (!app.classList.contains('sys-open') || sysView() !== 'system:info' || !document.getElementById('sysG_cpu')) { sysState.anim = 0; return; }
        if (!document.hidden && now - lastDraw >= 40) {
            lastDraw = now;
            drawSysGraphs();
        }
        sysState.anim = requestAnimationFrame(loop);
    };
    sysState.anim = requestAnimationFrame(loop);
}
function chartPath(ctx, pts) {
    ctx.moveTo(pts[0][0], pts[0][1]);
    for (let i = 1; i < pts.length - 1; i++) {
        const mx = (pts[i][0] + pts[i + 1][0]) / 2, my = (pts[i][1] + pts[i + 1][1]) / 2;
        ctx.quadraticCurveTo(pts[i][0], pts[i][1], mx, my);
    }
    const last = pts[pts.length - 1];
    ctx.lineTo(last[0], last[1]);
}
function hexRgb(c) {
    if (c.indexOf('#') !== 0) return c;
    const n = parseInt(c.slice(1), 16);
    return ((n >> 16) & 255) + ',' + ((n >> 8) & 255) + ',' + (n & 255);
}
function coreColor(i, n) {
    return 'hsl(' + Math.round((i * 360 / Math.max(1, n) + 200) % 360) + ',85%,64%)';
}
function chartTick(id, v) {
    if (id === 'net' || id === 'disk') return humanSize(v) + '/s';
    if (id === 'load') return v.toFixed(v >= 10 ? 0 : 1);
    return Math.round(v) + '%';
}
function gridSteps(hh, dpr) {
    const px = hh / dpr;
    return px >= 110 ? 5 : px >= 70 ? 4 : 2;
}
function drawGrid(ctx, id, w, hh, top, bottom, max, dpr) {
    const steps = gridSteps(hh, dpr);
    ctx.save();
    for (let i = 0; i <= steps; i++) {
        const y = Math.round(bottom - (bottom - top) * i / steps) + .5;
        ctx.strokeStyle = i === 0 ? 'rgba(255,255,255,.12)' : 'rgba(255,255,255,.06)';
        ctx.lineWidth = dpr;
        ctx.setLineDash(i === 0 ? [] : [2 * dpr, 3 * dpr]);
        ctx.beginPath(); ctx.moveTo(0, y); ctx.lineTo(w, y); ctx.stroke();
    }
    ctx.restore();
}
function drawGlassLabels(ctx, id, hh, top, bottom, max, dpr) {
    const steps = gridSteps(hh, dpr);
    const labels = [];
    for (let i = 1; i <= steps; i++) labels.push([chartTick(id, max * i / steps), Math.round(bottom - (bottom - top) * i / steps) + .5]);
    ctx.save();
    ctx.font = (9 * dpr) + 'px ' + (getComputedStyle(document.body).getPropertyValue('--font-mono') || 'monospace');
    const gw = Math.ceil(labels.reduce(function(m, l) { return Math.max(m, ctx.measureText(l[0]).width); }, 0) + 10 * dpr);
    const glass = ctx.createLinearGradient(0, 0, gw, 0);
    glass.addColorStop(0, 'rgba(22,22,28,.78)');
    glass.addColorStop(1, 'rgba(30,30,38,.62)');
    ctx.fillStyle = glass;
    ctx.fillRect(0, 0, gw, hh);
    const fade = ctx.createLinearGradient(gw, 0, gw + 14 * dpr, 0);
    fade.addColorStop(0, 'rgba(22,22,28,.35)');
    fade.addColorStop(1, 'rgba(22,22,28,0)');
    ctx.fillStyle = fade;
    ctx.fillRect(gw, 0, 14 * dpr, hh);
    const shine = ctx.createLinearGradient(0, 0, 0, hh);
    shine.addColorStop(0, 'rgba(255,255,255,.07)');
    shine.addColorStop(.5, 'rgba(255,255,255,.02)');
    shine.addColorStop(1, 'rgba(255,255,255,0)');
    ctx.fillStyle = shine;
    ctx.fillRect(0, 0, gw, hh);
    ctx.fillStyle = 'rgba(255,255,255,.1)';
    ctx.fillRect(gw - dpr, 0, dpr, hh);
    ctx.fillStyle = 'rgba(255,255,255,.5)';
    ctx.textBaseline = 'top';
    ctx.textAlign = 'left';
    labels.forEach(function(l) { ctx.fillText(l[0], 4 * dpr, l[1] + 2 * dpr); });
    ctx.restore();
}
function loadColor(pct) {
    const stops = [[0, 215, 90, 66], [33, 145, 70, 56], [66, 48, 95, 58], [100, -5, 88, 60]];
    const v = Math.max(0, Math.min(100, pct));
    let i = 0;
    while (i < stops.length - 2 && v > stops[i + 1][0]) i++;
    const a = stops[i], b = stops[i + 1], k = (v - a[0]) / (b[0] - a[0]);
    const mix = function(j) { return a[j] + (b[j] - a[j]) * k; };
    return [(mix(1) + 360) % 360, mix(2), mix(3)].map(Math.round);
}
function drawLine(ctx, data, max, w, step, p, top, bottom, color, width, head, dpr) {
    if (data.length < 2) return null;
    const n = data.length;
    const pts = data.map(function(v, i) {
        return [w - (n - 1 - i + p) * step, bottom - Math.min(1, Math.max(0, v / max)) * (bottom - top)];
    }).filter(function(pt) { return pt[0] > -step * 2; });
    if (pts.length < 2) return null;
    const last = pts[pts.length - 1];
    pts.push([w, last[1]]);
    ctx.beginPath();
    chartPath(ctx, pts);
    ctx.lineJoin = 'round'; ctx.lineCap = 'round';
    ctx.strokeStyle = color;
    ctx.lineWidth = width * dpr;
    ctx.stroke();
    if (head) {
        ctx.beginPath();
        ctx.arc(w - 2 * dpr, last[1], 2 * dpr, 0, Math.PI * 2);
        ctx.fillStyle = color;
        ctx.fill();
    }
    return pts;
}
function drawSysGraphs() {
    const css = getComputedStyle(document.documentElement);
    const acc = (css.getPropertyValue('--accent-rgb') || '91,141,255').trim().replace(/\s/g, '');
    const h = sysState.hist;
    const dpr = window.devicePixelRatio || 1;
    const p = sysState.sampleAt ? Math.min(1, (performance.now() - sysState.sampleAt) / (sysState.interval || 1000)) : 1;
    Object.keys(SYS_CHARTS).forEach(function(id) {
        const def = SYS_CHARTS[id];
        const c = document.getElementById('sysG_' + id);
        if (!c) return;
        const w = Math.max(10, Math.round(c.clientWidth * dpr)), hh = Math.max(10, Math.round(c.clientHeight * dpr));
        if (c.width !== w) c.width = w;
        if (c.height !== hh) c.height = hh;
        const ctx = c.getContext('2d');
        ctx.clearRect(0, 0, w, hh);
        let max = def.max || 1;
        if (def.auto || def.load) {
            let peak = def.load ? Math.max(1, (sysState.data.overview && sysState.data.overview.cpu_cores) || 1) * .5 : 64 * 1024;
            def.series.forEach(function(s) { h[s[0]].forEach(function(v) { if (v > peak) peak = v; }); });
            const target = peak * 1.25;
            const cur = sysState.scale[id] || target;
            sysState.scale[id] = cur + (target - cur) * .08;
            max = sysState.scale[id];
        }
        const step = w / 58;
        const top = 6 * dpr, bottom = hh - 1 * dpr;
        drawGrid(ctx, id, w, hh, top, bottom, max, dpr);
        if (def.perCore && h.cores.length > 0) {
            const n = h.cores.length;
            const width = n > 16 ? .8 : n > 8 ? 1 : 1.3;
            h.cores.forEach(function(data, i) {
                drawLine(ctx, data, max, w, step, p, top, bottom, coreColor(i, n), width, n <= 16, dpr);
            });
            drawGlassLabels(ctx, id, hh, top, bottom, max, dpr);
            return;
        }
        def.series.forEach(function(s, si) {
            const rgb = s[1] === 'acc' ? acc : hexRgb(s[1]);
            const pts = drawLine(ctx, h[s[0]], max, w, step, p, top, bottom, 'rgb(' + rgb + ')', 1.4, true, dpr);
            if (!pts || si !== 0) return;
            ctx.beginPath();
            chartPath(ctx, pts);
            ctx.lineTo(w, hh); ctx.lineTo(pts[0][0], hh); ctx.closePath();
            const g = ctx.createLinearGradient(0, top, 0, hh);
            g.addColorStop(0, 'rgba(' + rgb + ',.16)');
            g.addColorStop(1, 'rgba(' + rgb + ',0)');
            ctx.fillStyle = g;
            ctx.fill();
        });
        drawGlassLabels(ctx, id, hh, top, bottom, max, dpr);
    });
}
const PROC_COLS = [['name', 'Name', ''], ['user', 'User', ''], ['cpu', 'CPU', 'r'], ['mem', 'Memory', 'r'], ['pid', 'PID', 'r']];
const PROC_RATES = [[1000, '1 s'], [2000, '2 s'], [5000, '5 s'], [0, 'Paused']];
function startProcTimer() {
    stopSysTimer();
    const rate = sysState.proc.rate;
    if (!rate) return;
    sysState.timer = setInterval(async function() {
        if (!app.classList.contains('sys-open') || sysView() !== 'processes') { stopSysTimer(); return; }
        if (document.hidden) return;
        try { sysState.data.processes = await sysInvoke('sys_processes'); if (sysView() === 'processes') renderProcesses(); } catch (e) {}
    }, rate);
}
function renderProcesses() {
    const pr = sysState.proc;
    const list = sysState.data.processes || [];
    const m = sysMatch();
    const rows = list.filter(function(p) { return (!pr.mine || p.own) && m(p.name, p.cmd, p.user, p.pid); });
    rows.sort(function(a, b) {
        const x = a[pr.sort], y = b[pr.sort];
        const c = typeof x === 'string' ? x.localeCompare(y) : x - y;
        return (c || b.cpu - a.cpu) * pr.dir;
    });
    const keepScroll = sysBody.scrollTop;
    const head = PROC_COLS.map(function(c) {
        const on = pr.sort === c[0];
        return '<button type="button" class="th-sort' + (c[2] ? ' r' : '') + (on ? ' on' : '') + '" data-psort="' + c[0] + '">' + escapeHtml(t(c[1])) +
            (on ? '<i class="' + (pr.dir < 0 ? 'down' : 'up') + '"></i>' : '') + '</button>';
    }).join('') + '<span></span>';
    sysBody.innerHTML =
        '<div class="sys-subtabs">' +
        '<button type="button" class="sys-chip' + (pr.mine ? ' on' : '') + '" data-pmine="1">' + escapeHtml(t('Mine')) + '</button>' +
        '<button type="button" class="sys-chip' + (pr.mine ? '' : ' on') + '" data-pmine="0">' + escapeHtml(t('All processes')) + '</button>' +
        '<span class="sys-sep"></span><span class="sys-dim">' + escapeHtml(t('Refresh')) + '</span>' +
        PROC_RATES.map(function(r) { return '<button type="button" class="sys-chip small' + (pr.rate === r[0] ? ' on' : '') + '" data-prate="' + r[0] + '">' + escapeHtml(t(r[1])) + '</button>'; }).join('') +
        '<span class="sys-count">' + fmt(rows.length) + '</span></div>' +
        '<div class="sys-table proc-table">' +
        '<div class="sys-th">' + head + '</div>' +
        rows.slice(0, 250).map(function(p) {
            const armed = sysState.armed === 'p' + p.pid;
            return '<div class="sys-tr' + (p.own ? '' : ' foreign') + '">' +
                '<span class="sys-name" data-tip="' + escapeHtml(p.cmd || p.name) + '"><b>' + escapeHtml(p.name) + '</b><small>' + escapeHtml(p.cmd || '') + '</small></span>' +
                '<span class="sys-dim">' + escapeHtml(p.user) + '</span>' +
                '<span class="sys-num' + (p.cpu > 50 ? ' hot' : '') + '">' + p.cpu.toFixed(1) + '%</span>' +
                '<span class="sys-num">' + humanSize(p.mem) + '</span>' +
                '<span class="sys-dim mono r">' + p.pid + '</span>' +
                '<span class="sys-act">' + (p.own || isRoot ? '<button type="button" class="mini-btn' + (armed ? ' armed' : '') + '" data-kill="' + p.pid + '">' + escapeHtml(t(armed ? 'Sure?' : 'End')) + '</button>' +
                (armed ? '<button type="button" class="mini-btn danger" data-force="' + p.pid + '">' + escapeHtml(t('Force')) + '</button>' : '') : '') + '</span>' +
                '</div>';
        }).join('') +
        (rows.length === 0 ? '<div class="sys-empty">' + escapeHtml(t('Nothing found')) + '</div>' : '') +
        '</div>';
    sysBody.scrollTop = keepScroll;
}
sysBody.addEventListener('click', function(e) {
    if (sysView() !== 'processes') return;
    const pr = sysState.proc;
    const srt = e.target.closest('[data-psort]');
    if (srt) {
        const k = srt.dataset.psort;
        if (pr.sort === k) pr.dir = -pr.dir; else { pr.sort = k; pr.dir = (k === 'name' || k === 'user' || k === 'pid') ? 1 : -1; }
        renderProcesses();
        return;
    }
    const mineBtn = e.target.closest('[data-pmine]');
    if (mineBtn) { pr.mine = mineBtn.dataset.pmine === '1'; renderProcesses(); return; }
    const rate = e.target.closest('[data-prate]');
    if (rate) { pr.rate = Number(rate.dataset.prate); startProcTimer(); renderProcesses(); }
});
async function sysAction(key, run, okMsg, failMsg) {
    if (sysState.busy[key]) return;
    sysState.busy[key] = true;
    try {
        await run();
        if (okMsg) showToast(okMsg);
        return true;
    } catch (e) {
        const msg = errorMessage(e);
        if (msg === 'not-elevated') showToast('Root access is needed for this', 'warn');
        else if (msg === 'protected' || msg.indexOf('protected:') === 0) showToast('This is protected so the system keeps working', 'warn');
        else if (failMsg) showToast(failMsg, true, friendlyError(msg));
        else showToast(msg, true);
        return false;
    } finally {
        delete sysState.busy[key];
    }
}
async function ensureRootFor() {
    if (isRoot) return true;
    await requestRoot();
    return isRoot;
}
function renderStartup() {
    const list = sysState.data.startup || [];
    const m = sysMatch();
    const rows = list.filter(function(e) { return m(e.name, e.comment, e.exec); });
    sysBody.innerHTML =
        '<form class="sys-add" id="startupAdd">' +
        '<input type="text" name="name" placeholder="' + escapeHtml(t('Name')) + '" maxlength="120">' +
        '<input type="text" name="command" placeholder="' + escapeHtml(t('Command, e.g. syncthing --no-browser')) + '" maxlength="900">' +
        '<button type="submit" class="mini-btn accent">' + escapeHtml(t('Add')) + '</button>' +
        '</form>' +
        '<div class="sys-list">' + rows.map(function(e) {
            return '<div class="sys-item' + (e.enabled ? '' : ' off') + '">' +
                '<label class="sys-switch"><input type="checkbox" data-startup="' + escapeHtml(e.id) + '"' + (e.enabled ? ' checked' : '') + '><i></i></label>' +
                '<span class="sys-name"><b>' + escapeHtml(e.name) + '</b><small data-tip="' + escapeHtml(e.exec) + '">' + escapeHtml(e.comment || e.exec) + '</small></span>' +
                '<span class="sys-badge">' + escapeHtml(t(e.system ? 'System' : 'Yours')) + '</span>' +
                (e.custom ? '<button type="button" class="mini-btn" data-startup-remove="' + escapeHtml(e.id) + '">' + escapeHtml(t('Remove')) + '</button>' : '') +
                '</div>';
        }).join('') + (rows.length === 0 ? '<div class="sys-empty">' + escapeHtml(t('Nothing found')) + '</div>' : '') + '</div>';
}
function renderServices() {
    const list = sysState.data.services || [];
    const m = sysMatch();
    const user = sysState.tabs.services === 'user';
    const f = sysState.svc;
    const isOn = function(s) { return s.state === 'enabled' || s.state === 'enabled-runtime'; };
    const rows = list.filter(function(s) {
        if (f.run === 'running' && s.active !== 'active') return false;
        if (f.run === 'stopped' && (s.active === 'active' || s.active === 'failed')) return false;
        if (f.run === 'failed' && s.active !== 'failed') return false;
        if (f.boot === 'on' && !isOn(s)) return false;
        if (f.boot === 'off' && s.state !== 'disabled') return false;
        return m(s.name, s.description);
    });
    rows.sort(function(a, b) { return (b.active === 'active') - (a.active === 'active') || a.name.localeCompare(b.name); });
    const chip = function(key, val, label) { return '<button type="button" class="sys-chip small' + (f[key] === val ? ' on' : '') + '" data-svcf="' + key + ':' + val + '">' + escapeHtml(t(label)) + '</button>'; };
    sysBody.innerHTML =
        '<div class="sys-subtabs"><button type="button" class="sys-chip' + (user ? '' : ' on') + '" data-svc-scope="system">' + escapeHtml(t('System services')) + '</button>' +
        '<button type="button" class="sys-chip' + (user ? ' on' : '') + '" data-svc-scope="user">' + escapeHtml(t('User services')) + '</button>' +
        '<span class="sys-count">' + fmt(rows.filter(function(s) { return s.active === 'active'; }).length) + ' ' + escapeHtml(t('running')) + ' · ' + fmt(rows.length) + ' ' + escapeHtml(t('total')) + '</span></div>' +
        '<div class="sys-subtabs">' + chip('run', 'all', 'All') + chip('run', 'running', 'Running') + chip('run', 'stopped', 'Stopped') + chip('run', 'failed', 'Failed') +
        '<span class="sys-sep"></span><span class="sys-dim">' + escapeHtml(t('At boot')) + '</span>' + chip('boot', 'all', 'All') + chip('boot', 'on', 'Starts') + chip('boot', 'off', 'Does not start') + '</div>' +
        '<div class="sys-list">' + rows.slice(0, 400).map(function(s) {
            const running = s.active === 'active';
            const enabled = s.state === 'enabled' || s.state === 'enabled-runtime';
            const canEnable = s.state === 'enabled' || s.state === 'disabled';
            const lock = s.protected ? '<span class="sys-lock" data-tip="' + escapeHtml(t('Protected so the system keeps working')) + '">🔒</span>' : '';
            return '<div class="sys-item">' +
                '<span class="sys-dot ' + (running ? 'on' : s.active === 'failed' ? 'fail' : '') + '"></span>' +
                '<span class="sys-name"><b>' + escapeHtml(s.name.replace(/\.service$/, '')) + lock + '</b><small>' + escapeHtml(s.description || s.name) + '</small></span>' +
                '<span class="sys-badge' + (enabled ? ' on' : '') + '">' + escapeHtml(t(s.state ? s.state : 'static')) + '</span>' +
                '<span class="sys-act">' +
                (running ? (s.protected ? '' : '<button type="button" class="mini-btn" data-svc="' + escapeHtml(s.name) + '" data-act="stop">' + escapeHtml(t('Stop')) + '</button>' +
                    '<button type="button" class="mini-btn" data-svc="' + escapeHtml(s.name) + '" data-act="restart">' + escapeHtml(t('Restart')) + '</button>')
                    : '<button type="button" class="mini-btn" data-svc="' + escapeHtml(s.name) + '" data-act="start">' + escapeHtml(t('Start')) + '</button>') +
                (canEnable && !(s.protected && enabled) ? '<button type="button" class="mini-btn" data-svc="' + escapeHtml(s.name) + '" data-act="' + (enabled ? 'disable' : 'enable') + '">' + escapeHtml(t(enabled ? 'Disable' : 'Enable')) + '</button>' : '') +
                '</span></div>';
        }).join('') + (rows.length === 0 ? '<div class="sys-empty">' + escapeHtml(t('Nothing found')) + '</div>' : '') + '</div>';
}
const PKG_FILTERS = [['explicit', 'Installed by you'], ['all', 'All'], ['flatpak', 'Flatpak'], ['snap', 'Snap']];
function renderPackages() {
    const list = sysState.data.packages || [];
    const f = sysState.tabs.pkgFilter;
    const m = sysMatch();
    const rows = list.filter(function(p) {
        if (f === 'explicit' && !p.explicit) return false;
        if ((f === 'flatpak' || f === 'snap') && p.kind !== f) return false;
        return m(p.name, p.title, p.description);
    });
    const total = rows.reduce(function(a, p) { return a + p.size; }, 0);
    sysBody.innerHTML =
        '<div class="sys-subtabs">' + PKG_FILTERS.filter(function(x) { return x[0] !== 'flatpak' && x[0] !== 'snap' || list.some(function(p) { return p.kind === x[0]; }); }).map(function(x) {
            return '<button type="button" class="sys-chip' + (f === x[0] ? ' on' : '') + '" data-pkg-filter="' + x[0] + '">' + escapeHtml(t(x[1])) + '</button>';
        }).join('') + '<span class="sys-count">' + fmt(rows.length) + ' · ' + humanSize(total) + '</span></div>' +
        '<div class="sys-list">' + rows.slice(0, 500).map(function(p) {
            const key = p.kind + ':' + p.name;
            const armed = sysState.armed === key;
            const needs = (p.needed_by || []).length;
            return '<div class="sys-item">' +
                '<span class="sys-name"><b>' + escapeHtml(p.title) + ' <em>' + escapeHtml(p.version) + '</em></b><small data-tip="' + escapeHtml(p.description || p.name) + '">' + escapeHtml(p.description || p.name) + '</small></span>' +
                '<span class="sys-badge">' + escapeHtml(p.kind) + '</span>' +
                '<span class="sys-num">' + (p.size ? humanSize(p.size) : '—') + '</span>' +
                '<span class="sys-act">' + (p.protected ? '<span class="sys-lock" data-tip="' + escapeHtml(t('Protected so the system keeps working')) + '">🔒</span>'
                    : needs ? '<span class="sys-dim" data-tip="' + escapeHtml(p.needed_by.join(', ')) + '">' + escapeHtml(t('needed by {n}', { n: needs, count: needs })) + '</span>'
                    : '<button type="button" class="mini-btn' + (armed ? ' danger' : '') + '" data-pkg="' + escapeHtml(key) + '"' + (p.user ? ' data-user="1"' : '') + '>' + escapeHtml(t(armed ? 'Sure?' : 'Remove')) + '</button>') + '</span>' +
                '</div>';
        }).join('') + (rows.length === 0 ? '<div class="sys-empty">' + escapeHtml(t('Nothing found')) + '</div>' : '') + '</div>';
}
function renderRepos() {
    const list = sysState.data.repos || [];
    sysBody.innerHTML =
        '<div class="sys-note">' + escapeHtml(t('Changing a repository needs root. A copy of the file is kept in /var/backups/hans-repos. Refresh the package database afterwards.')) + '</div>' +
        '<div class="sys-list">' + list.map(function(r) {
            const testing = /testing|unstable|-proposed|rawhide/i.test(r.name + ' ' + r.url);
            return '<div class="sys-item' + (r.enabled ? '' : ' off') + '">' +
                '<label class="sys-switch"><input type="checkbox" data-repo="' + escapeHtml(r.id) + '"' + (r.enabled ? ' checked' : '') + '><i></i></label>' +
                '<span class="sys-name"><b>' + escapeHtml(r.name) + (testing ? ' <em class="warn">' + escapeHtml(t('testing')) + '</em>' : '') + '</b><small data-tip="' + escapeHtml(r.file) + '">' + escapeHtml(r.url || r.file) + '</small></span>' +
                '<span class="sys-badge">' + escapeHtml(r.kind) + '</span></div>';
        }).join('') + (list.length === 0 ? '<div class="sys-empty">' + escapeHtml(t('Nothing found')) + '</div>' : '') + '</div>';
}
sysBody.addEventListener('click', async function(e) {
    const kill = e.target.closest('[data-kill]');
    if (kill) {
        const pid = Number(kill.dataset.kill);
        if (sysState.armed !== 'p' + pid) { sysState.armed = 'p' + pid; renderProcesses(); return; }
        sysState.armed = null;
        await sysAction('p' + pid, function() { return sysInvoke('end_process', { pid: pid, force: false }); }, 'Process ended');
        return;
    }
    const force = e.target.closest('[data-force]');
    if (force) {
        sysState.armed = null;
        await sysAction('f' + force.dataset.force, function() { return sysInvoke('end_process', { pid: Number(force.dataset.force), force: true }); }, 'Process ended');
        return;
    }
    const rm = e.target.closest('[data-startup-remove]');
    if (rm) {
        if (await sysAction('s' + rm.dataset.startupRemove, function() { return sysInvoke('startup_remove', { id: rm.dataset.startupRemove }); }, 'Removed')) loadSys(false);
        return;
    }
    const scope = e.target.closest('[data-svc-scope]');
    if (scope) { sysState.tabs.services = scope.dataset.svcScope; sysSearch.value = ''; loadSys(true); return; }
    const svc = e.target.closest('[data-svc]');
    if (svc) {
        const user = sysState.tabs.services === 'user';
        if (!user && !(await ensureRootFor())) return;
        svc.disabled = true;
        const ok = await sysAction('v' + svc.dataset.svc, function() { return sysInvoke('service_action', { name: svc.dataset.svc, action: svc.dataset.act, user: user }); }, 'Done');
        if (ok) loadSys(false); else svc.disabled = false;
        return;
    }
    const pf = e.target.closest('[data-pkg-filter]');
    if (pf) { sysState.tabs.pkgFilter = pf.dataset.pkgFilter; sysState.armed = null; renderPackages(); return; }
    const pkg = e.target.closest('[data-pkg]');
    if (pkg) {
        const key = pkg.dataset.pkg;
        const kind = key.split(':')[0], name = key.slice(kind.length + 1), user = !!pkg.dataset.user;
        if (sysState.armed !== key) {
            pkg.disabled = true;
            let plan = null;
            try { plan = await sysInvoke('package_plan', { kind: kind, name: name, user: user }); } catch (err) { showToast(errorMessage(err), true); pkg.disabled = false; return; }
            if (plan.blocked) { showToast(t('{name} is protected so the system keeps working', { name: plan.blocked }), 'warn'); pkg.disabled = false; return; }
            sysState.armed = key;
            renderPackages();
            if (plan.targets.length > 1) showToast(t('This also removes: {list}', { list: plan.targets.filter(function(x) { return x !== name; }).join(', ') }), 'warn');
            return;
        }
        sysState.armed = null;
        const p = (sysState.data.packages || []).find(function(x) { return x.kind === kind && x.name === name; });
        if (!(kind === 'flatpak' && user) && !(await ensureRootFor())) { renderPackages(); return; }
        pkg.disabled = true;
        pkg.textContent = t('Removing...');
        const ok = await sysAction(key, function() { return sysInvoke('package_remove', { kind: kind, name: name, user: user }); }, t('{name} removed', { name: p ? p.title : name }), t('{name} could not be removed', { name: p ? p.title : name }));
        loadSys(false);
    }
});
sysBody.addEventListener('change', async function(e) {
    const st = e.target.closest('[data-startup]');
    if (st) {
        const ok = await sysAction('t' + st.dataset.startup, function() { return sysInvoke('startup_set', { id: st.dataset.startup, enabled: st.checked }); });
        if (!ok) st.checked = !st.checked;
        st.closest('.sys-item').classList.toggle('off', !st.checked);
        return;
    }
    const rp = e.target.closest('[data-repo]');
    if (rp) {
        const want = rp.checked;
        if (!(await ensureRootFor())) { rp.checked = !want; return; }
        const ok = await sysAction('r' + rp.dataset.repo, function() { return sysInvoke('repo_set', { id: rp.dataset.repo, enabled: want }); }, 'Saved');
        if (!ok) rp.checked = !want;
        rp.closest('.sys-item').classList.toggle('off', !rp.checked);
    }
});
sysBody.addEventListener('submit', async function(e) {
    const form = e.target.closest('#startupAdd');
    if (!form) return;
    e.preventDefault();
    const name = form.elements.name.value.trim(), command = form.elements.command.value.trim();
    if (!name || !command) { showToast('Enter a name and a command', 'warn'); return; }
    if (await sysAction('add', function() { return sysInvoke('startup_add', { name: name, command: command, comment: '' }); }, 'Added')) loadSys(false);
});
window.addEventListener('resize', function() { if (sysView() === 'system:info') drawSysGraphs(); });

const HOSTS_ERRORS = { 'bad-ip': 'Enter a valid IP address', 'bad-name': 'Enter a valid host name', 'exists': 'This name is already in the list', 'changed': 'The file changed, the list was refreshed' };
async function hostsAction(key, run, ok) {
    if (!(await ensureRootFor())) return false;
    try {
        await run();
        if (ok) showToast(ok);
        return true;
    } catch (e) {
        const msg = errorMessage(e);
        if (HOSTS_ERRORS[msg]) showToast(HOSTS_ERRORS[msg], 'warn');
        else if (msg === 'protected') showToast('This is protected so the system keeps working', 'warn');
        else if (msg === 'not-elevated') showToast('Root access is needed for this', 'warn');
        else showToast(msg, true);
        if (msg === 'changed') loadSys(false);
        return false;
    }
}
function renderHosts() {
    const list = sysState.data.hosts || [];
    sysBody.innerHTML =
        '<form class="sys-add hosts-add" id="hostsAdd">' +
        '<input type="text" name="ip" placeholder="0.0.0.0" maxlength="45" spellcheck="false">' +
        '<input type="text" name="names" placeholder="' + escapeHtml(t('Host names, e.g. ads.example.com')) + '" maxlength="900" spellcheck="false">' +
        '<input type="text" name="comment" placeholder="' + escapeHtml(t('Note (optional)')) + '" maxlength="200">' +
        '<button type="submit" class="mini-btn accent">' + escapeHtml(t('Add')) + '</button>' +
        '</form>' +
        '<div class="sys-note">' + escapeHtml(t('0.0.0.0 blocks a site. Changes need root and a copy of /etc/hosts is kept in /var/backups/hans-hosts.')) + '</div>' +
        '<div class="sys-list">' + list.map(function(e) {
            const key = 'h' + e.line;
            const armed = sysState.armed === key;
            return '<div class="sys-item' + (e.enabled ? '' : ' off') + '">' +
                '<label class="sys-switch' + (e.locked ? ' locked' : '') + '"><input type="checkbox" data-host="' + e.line + '"' + (e.enabled ? ' checked' : '') + (e.locked ? ' disabled' : '') + '><i></i></label>' +
                '<span class="sys-ip">' + escapeHtml(e.ip) + '</span>' +
                '<span class="sys-name"><b>' + escapeHtml(e.names.join('  ')) + '</b><small>' + escapeHtml(e.comment || '') + '</small></span>' +
                '<span class="sys-act">' + (e.locked ? '<span class="sys-lock" data-tip="' + escapeHtml(t('Protected so the system keeps working')) + '">🔒</span>'
                    : '<button type="button" class="mini-btn' + (armed ? ' danger' : '') + '" data-host-remove="' + e.line + '">' + escapeHtml(t(armed ? 'Sure?' : 'Remove')) + '</button>') + '</span>' +
                '</div>';
        }).join('') + (list.length === 0 ? '<div class="sys-empty">' + escapeHtml(t('Nothing found')) + '</div>' : '') + '</div>';
}
function hostEntry(line) { return (sysState.data.hosts || []).find(function(e) { return e.line === Number(line); }); }
sysBody.addEventListener('submit', async function(e) {
    const form = e.target.closest('#hostsAdd');
    if (!form) return;
    e.preventDefault();
    const ip = form.elements.ip.value.trim() || '0.0.0.0';
    const names = form.elements.names.value.trim();
    if (!names) { showToast('Enter a valid host name', 'warn'); return; }
    if (await hostsAction('add', function() { return sysInvoke('hosts_add', { ip: ip, names: names, comment: form.elements.comment.value.trim() }); }, 'Added')) loadSys(false);
});
sysBody.addEventListener('change', async function(e) {
    const box = e.target.closest('[data-host]');
    if (!box) return;
    const entry = hostEntry(box.dataset.host);
    const want = box.checked;
    const ok = entry && await hostsAction('t' + entry.line, function() { return sysInvoke('hosts_set', { line: entry.line, expect: entry.raw, enabled: want }); }, 'Saved');
    if (ok) loadSys(false); else box.checked = !want;
});
sysBody.addEventListener('click', async function(e) {
    const rm = e.target.closest('[data-host-remove]');
    if (!rm) return;
    const entry = hostEntry(rm.dataset.hostRemove);
    if (!entry) return;
    const key = 'h' + entry.line;
    if (sysState.armed !== key) { sysState.armed = key; renderHosts(); return; }
    sysState.armed = null;
    if (await hostsAction(key, function() { return sysInvoke('hosts_remove', { line: entry.line, expect: entry.raw }); }, 'Removed')) loadSys(false);
    else renderHosts();
});

const SEARCH_SIZES = [['', 'Any size'], ['1m', 'Over 1 MB'], ['10m', 'Over 10 MB'], ['100m', 'Over 100 MB'], ['1g', 'Over 1 GB'], ['small', 'Under 1 MB']];
const SEARCH_AGES = [['', 'Any time'], ['m60', 'Last hour'], ['n1', 'Today'], ['n7', 'Last 7 days'], ['n30', 'Last 30 days'], ['n365', 'Last year'], ['o30', 'Older than 30 days'], ['o365', 'Older than a year']];
const SEARCH_KINDS = [['files', 'Files'], ['folders', 'Folders'], ['both', 'Both']];
function opts(list, value) {
    return list.map(function(o) { return '<option value="' + o[0] + '"' + (o[0] === value ? ' selected' : '') + '>' + escapeHtml(t(o[1])) + '</option>'; }).join('');
}
function fmtDate(sec) {
    if (!sec) return '—';
    try { return new Date(sec * 1000).toLocaleDateString(localeTag(), { year: 'numeric', month: 'short', day: 'numeric' }); } catch (e) { return ''; }
}
function renderSearch() {
    const st = sysState.search, q = st.q;
    sysBody.innerHTML =
        '<form class="search-form" id="searchForm">' +
        '<div class="search-row">' +
        '<input type="text" name="name" value="' + escapeHtml(q.name) + '" placeholder="' + escapeHtml(t('Name or pattern, e.g. *.iso or report')) + '" spellcheck="false">' +
        '<input type="text" name="ext" value="' + escapeHtml(q.ext) + '" placeholder="' + escapeHtml(t('Extensions, e.g. mp4, mkv')) + '" spellcheck="false">' +
        '<button type="submit" class="mini-btn ' + (st.running ? 'danger' : 'accent') + ' search-go">' + escapeHtml(t(st.running ? 'Stop' : 'Search')) + '</button>' +
        '</div>' +
        '<div class="search-row">' +
        '<div class="search-root"><input type="text" name="root" value="' + escapeHtml(q.root) + '" spellcheck="false"><button type="button" class="mini-btn" id="searchBrowse">' + escapeHtml(t('Browse')) + '</button></div>' +
        '<select name="kind">' + opts(SEARCH_KINDS, q.kind) + '</select>' +
        '<select name="size">' + opts(SEARCH_SIZES, q.size) + '</select>' +
        '<select name="age">' + opts(SEARCH_AGES, q.age) + '</select>' +
        '<label class="search-hidden"><input type="checkbox" name="hidden"' + (q.hidden ? ' checked' : '') + '><span class="ds-box"></span><span>' + escapeHtml(t('Hidden')) + '</span></label>' +
        '<button type="button" class="adv-toggle' + (q.adv ? ' open' : '') + '" id="searchAdv"><span>' + escapeHtml(t('Advanced')) + '</span><i></i></button>' +
        '</div>' +
        '<div class="search-adv' + (q.adv ? ' open' : '') + '">' +
        '<div class="search-row wrap">' +
        advCheck('regex', 'Regular expression', q.regex) + advCheck('caseSensitive', 'Match case', q.caseSensitive) +
        advCheck('invert', 'Names that do not match', q.invert) + advCheck('empty', 'Only empty files and folders', q.empty) +
        advCheck('asRoot', 'Search as root', q.asRoot) +
        '</div>' +
        '<div class="search-row wrap">' +
        '<span class="adv-label">' + escapeHtml(t('Date of')) + '</span><select name="timeField">' + opts([['modified', 'Last change'], ['accessed', 'Last opened'], ['changed', 'Status change']], q.timeField) + '</select>' +
        '<span class="adv-label">' + escapeHtml(t('Owner')) + '</span><input type="text" name="owner" class="adv-small" value="' + escapeHtml(q.owner) + '" placeholder="' + escapeHtml(t('user')) + '" spellcheck="false">' +
        '<input type="text" name="group" class="adv-small" value="' + escapeHtml(q.group) + '" placeholder="' + escapeHtml(t('group')) + '" spellcheck="false">' +
        '<span class="adv-label">' + escapeHtml(t('I can')) + '</span>' + advCheck('readable', 'read', q.readable) + advCheck('writable', 'write', q.writable) + advCheck('executable', 'run', q.executable) +
        '</div>' +
        '</div>' +
        '</form>' +
        '<div id="searchResults"></div>';
    themeControls(sysBody);
    renderSearchResults();
}
function advCheck(name, label, on) {
    return '<label class="search-hidden"><input type="checkbox" name="' + name + '"' + (on ? ' checked' : '') + '><span class="ds-box"></span><span>' + escapeHtml(t(label)) + '</span></label>';
}
function readSearchForm() {
    const f = document.getElementById('searchForm');
    if (!f) return;
    const q = sysState.search.q;
    q.name = f.elements.name.value; q.ext = f.elements.ext.value; q.root = f.elements.root.value || '~';
    q.kind = f.elements.kind.value; q.size = f.elements.size.value; q.age = f.elements.age.value; q.hidden = f.elements.hidden.checked;
    ['regex', 'caseSensitive', 'invert', 'empty', 'asRoot', 'readable', 'writable', 'executable'].forEach(function(k) { q[k] = f.elements[k].checked; });
    q.timeField = f.elements.timeField.value; q.owner = f.elements.owner.value.trim(); q.group = f.elements.group.value.trim();
}
function renderSearchResults() {
    const box = document.getElementById('searchResults');
    if (!box) return;
    const st = sysState.search;
    if (st.running) { box.innerHTML = '<div class="sys-empty"><span class="sys-spin"></span>' + escapeHtml(t('Searching... {n} items checked', { n: fmt(st.scanned) })) + '</div>'; return; }
    const r = st.result;
    if (!r) { box.innerHTML = '<div class="sys-empty">' + escapeHtml(t('Enter what you are looking for and press Search')) + '</div>'; return; }
    const hits = r.hits.slice();
    if (st.sort === 'date') hits.sort(function(a, b) { return b.modified - a.modified; });
    if (st.sort === 'name') hits.sort(function(a, b) { return a.path.split('/').pop().localeCompare(b.path.split('/').pop()); });
    const total = hits.reduce(function(a, h) { return a + h.size; }, 0);
    const note = r.stopped ? t('Stopped early.') + ' ' : r.truncated ? t('Only the first {n} results are shown.', { n: fmt(hits.length) }) + ' ' : '';
    box.innerHTML =
        '<div class="sys-subtabs">' + [['size', 'Largest'], ['date', 'Newest'], ['name', 'Name']].map(function(x) {
            return '<button type="button" class="sys-chip' + (st.sort === x[0] ? ' on' : '') + '" data-sort="' + x[0] + '">' + escapeHtml(t(x[1])) + '</button>';
        }).join('') + '<span class="sys-count">' + escapeHtml(note) + fmt(hits.length) + ' · ' + humanSize(total) + '</span></div>' +
        '<div class="sys-list">' + hits.slice(0, 600).map(function(h, i) {
            const name = h.path.split('/').pop();
            const dir = h.path.slice(0, h.path.length - name.length - 1) || '/';
            const armed = sysState.armed === 'x' + h.path;
            return '<div class="sys-item search-hit">' +
                '<span class="hit-icon">' + (h.dir ? '📁' : '📄') + '</span>' +
                '<span class="sys-name"><b data-tip="' + escapeHtml(h.path) + '">' + escapeHtml(name) + '</b><small>' + escapeHtml(dir) + '</small></span>' +
                '<span class="sys-dim">' + escapeHtml(fmtDate(h.modified)) + '</span>' +
                '<span class="sys-num">' + (h.dir ? '' : humanSize(h.size)) + '</span>' +
                '<span class="sys-act"><button type="button" class="mini-btn" data-reveal="' + i + '">' + escapeHtml(t('Show')) + '</button>' +
                (h.dir ? '' : '<button type="button" class="mini-btn' + (armed ? ' danger' : '') + '" data-trash="' + i + '">' + escapeHtml(t(armed ? 'Sure?' : 'Trash')) + '</button>') + '</span>' +
                '</div>';
        }).join('') + (hits.length === 0 ? '<div class="sys-empty">' + escapeHtml(t('Nothing found')) + '</div>' : '') + '</div>';
    box._hits = hits;
}
function searchQuery() {
    const q = sysState.search.q;
    const size = { '1m': [1048576, null], '10m': [10485760, null], '100m': [104857600, null], '1g': [1073741824, null], 'small': [null, 1048576] }[q.size] || [null, null];
    const age = q.age ? { newer: q.age[0] === 'n' ? Number(q.age.slice(1)) : null, older: q.age[0] === 'o' ? Number(q.age.slice(1)) : null } : { newer: null, older: null };
    const adv = q.adv;
    return {
        root: q.root, name: q.name, ext: q.ext, kind: q.kind, hidden: q.hidden, min_size: size[0], max_size: size[1],
        newer_days: age.newer, older_days: age.older, newer_mins: q.age[0] === 'm' ? Number(q.age.slice(1)) : null,
        time_field: adv ? q.timeField : 'modified', regex: adv && q.regex, case_sensitive: adv && q.caseSensitive, invert: adv && q.invert,
        empty: adv && q.empty, readable: adv && q.readable, writable: adv && q.writable, executable: adv && q.executable,
        owner: adv ? q.owner : '', group: adv ? q.group : '', as_root: adv && q.asRoot
    };
}
async function runFileSearch() {
    const st = sysState.search;
    if (st.running) { sysInvoke('file_search_cancel').catch(function() {}); return; }
    readSearchForm();
    st.running = true; st.scanned = 0; sysState.armed = null;
    renderSearch();
    try {
        st.result = await sysInvoke('file_search', { query: searchQuery() });
    } catch (e) {
        const msg = errorMessage(e);
        const known = { missing: 'That folder does not exist', 'bad-regex': 'The regular expression is not valid', 'bad-owner': 'That user or group does not exist', 'not-elevated': 'Root access is needed for this' };
        if (msg === 'not-elevated') requestRoot();
        showToast(known[msg] || msg, known[msg] ? 'warn' : true);
    } finally {
        st.running = false;
        if (sysView() === 'search') renderSearch();
    }
}
sysBody.addEventListener('submit', function(e) {
    if (!e.target.closest('#searchForm')) return;
    e.preventDefault();
    runFileSearch();
});
sysBody.addEventListener('click', async function(e) {
    if (sysView() !== 'search') return;
    const sort = e.target.closest('[data-sort]');
    if (sort) { sysState.search.sort = sort.dataset.sort; renderSearchResults(); return; }
    if (e.target.closest('#searchAdv')) {
        readSearchForm();
        sysState.search.q.adv = !sysState.search.q.adv;
        renderSearch();
        return;
    }
    if (e.target.closest('#searchBrowse')) {
        readSearchForm();
        try {
            const picked = await pickFolder('Choose a folder to search');
            if (picked && picked.length) { sysState.search.q.root = picked[0]; renderSearch(); }
        } catch (err) { showToast(errorMessage(err), true); }
        return;
    }
    const box = document.getElementById('searchResults');
    const hits = box && box._hits || [];
    const rv = e.target.closest('[data-reveal]');
    if (rv) {
        const h = hits[Number(rv.dataset.reveal)];
        if (h) sysInvoke('reveal_path', { path: h.path }).catch(function(err) { showToast(errorMessage(err), true); });
        return;
    }
    const tr = e.target.closest('[data-trash]');
    if (tr) {
        const h = hits[Number(tr.dataset.trash)];
        if (!h) return;
        if (sysState.armed !== 'x' + h.path) { sysState.armed = 'x' + h.path; renderSearchResults(); return; }
        sysState.armed = null;
        try {
            const res = await sysInvoke('trash_files', { paths: [h.path] });
            if (res.moved && res.moved.length) {
                sysState.search.result.hits = sysState.search.result.hits.filter(function(x) { return x.path !== h.path; });
                showToast('Moved to the Trash');
            } else {
                showToast((res.errors && res.errors[0]) || 'Could not move it to the Trash', 'warn');
            }
        } catch (err) { showToast(errorMessage(err), true); }
        renderSearchResults();
    }
});
if (window.__TAURI__ && window.__TAURI__.event && window.__TAURI__.event.listen) {
    window.__TAURI__.event.listen('search-progress', function(e) {
        if (!sysState.search.running) return;
        sysState.search.scanned = Number(e && e.payload && e.payload.scanned) || 0;
        if (sysView() === 'search') renderSearchResults();
    });
}

function updateStatusText() {
    if (updateState.checking) return t('Checking...');
    const i = updateState.info;
    if (i && i.newer) return t('Version {v} is available', { v: i.latest });
    if (i) return t('Hans {v} is up to date', { v: i.current });
    if (updateState.error) return t('Could not reach the update server');
    return sysInfo && sysInfo.version ? t('Installed version {v}', { v: sysInfo.version }) : '';
}
function refreshUpdateRow() {
    const st = settingsBody.querySelector('#updateStatus');
    if (!st) return;
    st.textContent = updateStatusText();
    const btns = settingsBody.querySelector('#updateRow .set-btns');
    const dl = settingsBody.querySelector('#updateDownload');
    if (updateState.info && updateState.info.newer && !dl) {
        btns.insertAdjacentHTML('afterbegin', '<button type="button" class="mini-btn accent" id="updateDownload">' + escapeHtml(t('Download')) + '</button>');
        settingsBody.querySelector('#updateDownload').addEventListener('click', openUpdatePage);
    }
}
function openUpdatePage() {
    const url = updateState.info && updateState.info.url;
    if (url && hasBridge()) window.__TAURI__.core.invoke('open_url', { url: url }).catch(function(e) { showToast(errorMessage(e), true); });
}
async function checkForUpdate(manual) {
    if (!hasBridge() || updateState.checking) return;
    updateState.checking = true;
    refreshUpdateRow();
    try {
        updateState.info = await window.__TAURI__.core.invoke('check_update');
        updateState.error = null;
        settings.lastUpdateCheck = Date.now();
        persistSettings();
        if (updateState.info.newer) {
            pushNotification('info', 'Update Available', t('Hans {v} is available. Open Settings to download it.', { v: updateState.info.latest }));
            showToast(t('Version {v} is available', { v: updateState.info.latest }));
            SFX.notify();
        } else if (manual) {
            showToast(t('Hans {v} is up to date', { v: updateState.info.current }));
        }
    } catch (e) {
        updateState.error = errorMessage(e);
        if (manual) showToast('Could not reach the update server', 'warn');
    } finally {
        updateState.checking = false;
        refreshUpdateRow();
        if (sysView && sysView() === 'system:info') renderUpdateBanner();
    }
}
function renderUpdateBanner() {
    const old = document.getElementById('updateBanner');
    if (old) old.remove();
    const i = updateState.info;
    if (!i || !i.newer || !document.querySelector('.sys-grid')) return;
    document.querySelector('.sys-grid').insertAdjacentHTML('beforebegin', '<div class="update-banner" id="updateBanner"><span>' +
        escapeHtml(t('Hans {v} is available. Open Settings to download it.', { v: i.latest })) + '</span><button type="button" class="mini-btn accent" id="updateBannerBtn">' + escapeHtml(t('Download')) + '</button></div>');
    document.getElementById('updateBannerBtn').addEventListener('click', openUpdatePage);
}
async function bindGeneralSettings() {
    themeControls(settingsBody);
    const page = settingsBody.querySelector('#optStartPage');
    page.addEventListener('change', function() { settings.startPage = page.value; if (persistSettings()) showSaveIndicator(); });
    const disk = settingsBody.querySelector('#optDiskMount');
    disk.addEventListener('change', function() { settings.diskMount = disk.value; if (persistSettings()) showSaveIndicator(); updateDiskBar(); });
    const alerts = settingsBody.querySelector('#optAlerts');
    alerts.addEventListener('change', function() {
        settings.alerts = alerts.checked;
        settingsBody.querySelector('#alertRow').classList.toggle('off', !alerts.checked);
        if (persistSettings()) showSaveIndicator();
    });
    [['#optAlertCpu', 'alertCpu'], ['#optAlertMem', 'alertMem'], ['#optAlertDisk', 'alertDisk']].forEach(function(x) {
        const el = settingsBody.querySelector(x[0]);
        el.addEventListener('change', function() {
            const v = Math.max(10, Math.min(100, Math.round(Number(el.value) || 90)));
            el.value = v;
            settings[x[1]] = v;
            if (persistSettings()) showSaveIndicator();
        });
    });
    const cw = settingsBody.querySelector('#optCacheWarn');
    cw.addEventListener('change', function() {
        settings.cacheWarn = cw.checked;
        settingsBody.querySelector('#cacheWarnRow').classList.toggle('off', !cw.checked);
        if (persistSettings()) showSaveIndicator();
    });
    const cwg = settingsBody.querySelector('#optCacheWarnGB');
    cwg.addEventListener('change', function() {
        const v = Math.max(1, Math.min(100, Math.round(Number(cwg.value) || 5)));
        cwg.value = v;
        settings.cacheWarnGB = v;
        if (persistSettings()) showSaveIndicator();
    });
    const upd = settingsBody.querySelector('#optUpdateCheck');
    upd.addEventListener('change', function() { settings.updateCheck = upd.checked; if (persistSettings()) showSaveIndicator(); });
    settingsBody.querySelector('#updateNow').addEventListener('click', function() { checkForUpdate(true); });
    const dl = settingsBody.querySelector('#updateDownload');
    if (dl) dl.addEventListener('click', openUpdatePage);
    const auto = settingsBody.querySelector('#optAutostart');
    auto.addEventListener('change', async function() {
        const want = auto.checked;
        try {
            auto.checked = await window.__TAURI__.core.invoke('set_self_autostart', { enabled: want });
            if (persistSettings()) showSaveIndicator();
        } catch (e) {
            auto.checked = !want;
            showToast(errorMessage(e), true);
        }
    });
    if (!hasBridge()) return;
    try { auto.checked = await window.__TAURI__.core.invoke('self_autostart'); } catch (e) {}
    try {
        const o = sysState.data.overview || (sysState.data.overview = await window.__TAURI__.core.invoke('sys_overview'));
        const mounts = (o.disks || []).map(function(d) { return d.mount; });
        const cur = settings.diskMount || '/';
        if (mounts.indexOf(cur) === -1) mounts.unshift(cur);
        disk.innerHTML = mounts.map(function(m) { return '<option value="' + escapeHtml(m) + '"' + (m === cur ? ' selected' : '') + '>' + escapeHtml(m) + '</option>'; }).join('');
        syncTsel(disk);
    } catch (e) {}
}

const alertState = { cpuHigh: 0, memHigh: 0, last: {} };
function raiseAlert(kind, title, msg) {
    const now = Date.now();
    if (alertState.last[kind] && now - alertState.last[kind] < 10 * 60 * 1000) return;
    alertState.last[kind] = now;
    pushNotification('warn', title, msg);
    showToast(title, 'warn', msg);
    SFX.notify();
}
function checkAlerts(r) {
    if (settings.alerts === false || !r) return;
    const cpuLimit = Number(settings.alertCpu) || 90, memLimit = Number(settings.alertMem) || 90;
    alertState.cpuHigh = r.cpu >= cpuLimit ? alertState.cpuHigh + 1 : 0;
    const memPct = r.mem_total ? r.mem_used / r.mem_total * 100 : 0;
    alertState.memHigh = memPct >= memLimit ? alertState.memHigh + 1 : 0;
    if (alertState.cpuHigh >= 6) raiseAlert('cpu', 'High processor usage', t('The processor has been above {n}% for a while.', { n: cpuLimit }));
    if (alertState.memHigh >= 3) raiseAlert('mem', 'Memory is running low', t('Memory use is above {n}%.', { n: memLimit }));
}
async function checkDiskAlert() {
    if (settings.alerts === false || !hasBridge()) return;
    try {
        const d = await window.__TAURI__.core.invoke('get_disk_usage', { path: settings.diskMount || '/' });
        const limit = Number(settings.alertDisk) || 90;
        if (d.total > 0 && d.used / d.total * 100 >= limit) raiseAlert('disk', 'Disk is almost full', t('{mount} is more than {n}% full.', { mount: settings.diskMount || '/', n: limit }));
    } catch (e) {}
}
setInterval(async function() {
    if (settings.alerts === false || !hasBridge()) return;
    if (app.classList.contains('sys-open') && sysView() === 'system:info') return;
    try { checkAlerts(await window.__TAURI__.core.invoke('sys_resources')); } catch (e) {}
}, 5000);
setInterval(checkDiskAlert, 60000);
const CACHE_WARN_KEY = 'hans.cacheWarned';
async function checkCacheSizes() {
    if (settings.cacheWarn === false || !hasBridge() || isBusy()) return;
    const limit = Math.max(1, Number(settings.cacheWarnGB) || 5) * 1073741824;
    let sizes;
    try { sizes = await window.__TAURI__.core.invoke('cache_sizes', { exclude: settings.exclude || [] }); } catch (e) { return; }
    let warned = {};
    try { warned = JSON.parse(localStorage.getItem(CACHE_WARN_KEY) || '{}') || {}; } catch (e) {}
    const now = Date.now();
    const known = getKnownItems();
    const over = (sizes || []).filter(function(p) {
        const prev = warned[p[0]];
        return p[1] >= limit && (!prev || now - prev > 24 * 3600 * 1000);
    }).sort(function(a, b) { return b[1] - a[1]; });
    if (over.length === 0) return;
    over.forEach(function(p) { warned[p[0]] = now; });
    try { localStorage.setItem(CACHE_WARN_KEY, JSON.stringify(warned)); } catch (e) {}
    const name = function(id) { const it = known.find(function(i) { return i.id === id; }); return it ? t(it.title) : id; };
    const limitText = humanSize(limit);
    const msg = over.length === 1
        ? t('{name} is {size}. Scan and clean it to free the space.', { name: name(over[0][0]), size: humanSize(over[0][1]) })
        : t('These caches are over {size}: {list}. Scan and clean them to free the space.', { size: limitText, list: over.map(function(p) { return name(p[0]) + ' (' + humanSize(p[1]) + ')'; }).join(', ') });
    pushNotification('warn', 'Cache is getting large', msg, 'scan');
    showToast('Cache is getting large', 'warn', msg);
    SFX.notify();
}
setTimeout(checkCacheSizes, 90000);
setInterval(checkCacheSizes, 3 * 3600 * 1000);
notifList.addEventListener('click', function(e) {
    const b = e.target.closest('[data-notif-action]');
    if (!b) return;
    if (b.dataset.notifAction === 'scan') {
        leavePanels();
        if (!isBusy()) startScan();
    }
});
setTimeout(checkDiskAlert, 8000);
setTimeout(function() {
    const pageMap = { system: 'system', processes: 'processes', startup: 'startup', packages: 'packages' };
    if (settings.startPage === 'tools') toolsBtn.click();
    else if (pageMap[settings.startPage]) openSys(pageMap[settings.startPage]);
    if (settings.updateCheck !== false && Date.now() - (Number(settings.lastUpdateCheck) || 0) > 20 * 3600 * 1000) setTimeout(function() { checkForUpdate(false); }, 4000);
}, 50);

const smoothScrolls = new WeakMap();
function wheelScroller(el) {
    while (el && el !== document.body && el !== document.documentElement) {
        if (el.clientHeight > 20 && el.scrollHeight > el.clientHeight + 1) {
            const cs = getComputedStyle(el);
            if ((cs.overflowY === 'auto' || cs.overflowY === 'scroll') && cs.visibility !== 'hidden') return el;
        }
        el = el.parentElement;
    }
    return null;
}
function smoothStep(sc, st) {
    return function(now) {
        const dt = st.last ? Math.min(0.05, (now - st.last) / 1000) : 0.016;
        st.last = now;
        st.pos += (st.target - st.pos) * (1 - Math.exp(-dt / 0.13));
        if (Math.abs(st.target - st.pos) < 0.5) st.pos = st.target;
        sc.scrollTop = st.pos;
        if (st.pos !== st.target) st.raf = requestAnimationFrame(smoothStep(sc, st));
        else { st.raf = 0; st.last = 0; }
    };
}
document.addEventListener('wheel', function(e) {
    if (reduceMotion || e.ctrlKey || Math.abs(e.deltaX) > Math.abs(e.deltaY) || e.deltaY === 0) return;
    if (e.target.closest && e.target.closest('select, textarea')) return;
    const sc = wheelScroller(e.target);
    if (!sc) return;
    let st = smoothScrolls.get(sc);
    if (!st) { st = { pos: sc.scrollTop, target: sc.scrollTop, raf: 0, last: 0 }; smoothScrolls.set(sc, st); }
    if (!st.raf || Math.abs(sc.scrollTop - st.pos) > 2) { st.pos = sc.scrollTop; st.target = sc.scrollTop; }
    const unit = e.deltaMode === 1 ? 36 : e.deltaMode === 2 ? sc.clientHeight : 1;
    const max = sc.scrollHeight - sc.clientHeight;
    const next = Math.max(0, Math.min(max, st.target + e.deltaY * unit * 1.1));
    if (next === st.target) return;
    e.preventDefault();
    st.target = next;
    if (!st.raf) st.raf = requestAnimationFrame(smoothStep(sc, st));
}, { passive: false });

let openTsel = null;
function closeTsel() {
    if (!openTsel) return;
    openTsel.btn.classList.remove('open');
    openTsel.menu.classList.remove('show');
    const m = openTsel.menu;
    setTimeout(function() { if (!m.classList.contains('show')) m.remove(); }, 180);
    openTsel = null;
}
function syncTsel(sel) {
    const t = sel._tsel;
    if (!t) return;
    const opt = sel.options[sel.selectedIndex];
    t.label.textContent = opt ? opt.textContent : '';
}
function openTselMenu(sel) {
    const t = sel._tsel;
    if (openTsel && openTsel.sel === sel) { closeTsel(); return; }
    closeTsel();
    const menu = document.createElement('div');
    menu.className = 'tsel-menu';
    menu.innerHTML = Array.prototype.map.call(sel.options, function(o, i) {
        return '<button type="button" class="tsel-opt' + (i === sel.selectedIndex ? ' on' : '') + '" data-i="' + i + '"><span>' + escapeHtml(o.textContent) + '</span><i></i></button>';
    }).join('');
    document.body.appendChild(menu);
    const r = t.btn.getBoundingClientRect();
    const h = Math.min(menu.scrollHeight, 260);
    const below = r.bottom + h + 8 < window.innerHeight;
    menu.style.minWidth = Math.round(r.width) + 'px';
    menu.style.left = Math.round(Math.min(r.left, window.innerWidth - Math.max(r.width, menu.offsetWidth) - 8)) + 'px';
    menu.style.top = Math.round(below ? r.bottom + 4 : r.top - h - 4) + 'px';
    menu.classList.toggle('up', !below);
    menu.addEventListener('click', function(e) {
        const b = e.target.closest('.tsel-opt');
        if (!b) return;
        const i = Number(b.dataset.i);
        closeTsel();
        if (i !== sel.selectedIndex) {
            sel.selectedIndex = i;
            syncTsel(sel);
            sel.dispatchEvent(new Event('change', { bubbles: true }));
        }
    });
    t.btn.classList.add('open');
    requestAnimationFrame(function() { menu.classList.add('show'); });
    openTsel = { sel: sel, btn: t.btn, menu: menu };
    const on = menu.querySelector('.tsel-opt.on');
    if (on) on.scrollIntoView({ block: 'nearest' });
}
function themeSelect(sel) {
    if (!sel || sel._tsel) { syncTsel(sel); return; }
    const btn = document.createElement('button');
    btn.type = 'button';
    btn.className = 'tsel';
    btn.innerHTML = '<span class="tsel-label"></span><span class="tsel-chev"></span>';
    sel.classList.add('tsel-native');
    sel.insertAdjacentElement('afterend', btn);
    sel._tsel = { btn: btn, label: btn.querySelector('.tsel-label') };
    btn.addEventListener('click', function(e) { e.stopPropagation(); openTselMenu(sel); });
    sel.addEventListener('change', function() { syncTsel(sel); });
    syncTsel(sel);
}
function themeNumber(input) {
    if (!input || input._tstep) return;
    input._tstep = true;
    const wrap = document.createElement('span');
    wrap.className = 'tstep';
    input.insertAdjacentElement('beforebegin', wrap);
    wrap.innerHTML = '<button type="button" class="tstep-btn" data-d="-1">−</button>';
    wrap.appendChild(input);
    wrap.insertAdjacentHTML('beforeend', '<span class="tstep-unit">' + escapeHtml(input.dataset.unit || '%') + '</span><button type="button" class="tstep-btn" data-d="1">+</button>');
    wrap.addEventListener('click', function(e) {
        const b = e.target.closest('.tstep-btn');
        if (!b) return;
        const step = Number(input.step) || 1;
        const v = Math.max(Number(input.min) || 0, Math.min(Number(input.max) || 100, (Number(input.value) || 0) + step * Number(b.dataset.d)));
        if (v === Number(input.value)) return;
        input.value = v;
        input.dispatchEvent(new Event('change', { bubbles: true }));
    });
}
function themeControls(root) {
    (root || document).querySelectorAll('select:not(.tsel-skip)').forEach(themeSelect);
    (root || document).querySelectorAll('input.pct-input').forEach(themeNumber);
}
document.addEventListener('mousedown', function(e) {
    if (openTsel && !e.target.closest('.tsel-menu') && !e.target.closest('.tsel')) closeTsel();
}, true);
document.addEventListener('keydown', function(e) { if (e.key === 'Escape' && openTsel) { e.stopPropagation(); closeTsel(); } }, true);
document.addEventListener('scroll', function(e) { if (openTsel && !(e.target.closest && e.target.closest('.tsel-menu'))) closeTsel(); }, true);
window.addEventListener('resize', closeTsel);

function cookieKeepHtml() {
    return '<div class="cookie-block"><div class="section-header"><h2>' + t('Cookies to keep') + '</h2></div>' +
        '<section class="setting-group" data-cat="cookies">' +
        '<div class="cookie-keep">' +
        '<small class="exclude-note">' + escapeHtml(t('Cookies of the sites you tick here are kept when browser cookies are cleaned, so you stay signed in. Their other site data is still cleaned.')) + '</small>' +
        '<div class="cookie-tools"><input type="text" id="cookieSearch" placeholder="' + escapeHtml(t('Search')) + '" spellcheck="false">' +
        '<button type="button" class="mini-btn" id="cookieOnlyKept">' + escapeHtml(t('Only kept')) + '</button>' +
        '<span class="cookie-count" id="cookieCount"></span></div>' +
        '<div class="cookie-list" id="cookieList"></div>' +
        '</div></section></div>';
}
function fitCookieList() {
    const box = settingsBody.querySelector('#cookieList');
    if (!box || !box.offsetParent) return;
    const body = settingsBody.getBoundingClientRect();
    const top = box.getBoundingClientRect().top + settingsBody.scrollTop;
    box.style.height = Math.max(200, Math.floor(body.bottom + settingsBody.scrollTop - top - 16)) + 'px';
}
function renderCookieList() {
    requestAnimationFrame(fitCookieList);
    const box = settingsBody.querySelector('#cookieList');
    if (!box) return;
    const kept = new Set(settings.keepCookies || []);
    settingsBody.querySelector('#cookieCount').textContent = t('{n} kept', { n: fmt(kept.size), count: kept.size });
    settingsBody.querySelector('#cookieOnlyKept').classList.toggle('accent', cookieState.onlyKept);
    if (!cookieState.hosts) {
        box.innerHTML = '<div class="cookie-empty">' + (cookieState.loading ? '<span class="sys-spin"></span>' + escapeHtml(t('Loading...')) : escapeHtml(t('Nothing found'))) + '</div>';
        return;
    }
    const q = cookieState.query.trim().toLowerCase();
    const all = cookieState.hosts.slice();
    kept.forEach(function(h) { if (!all.some(function(x) { return x[0] === h; })) all.unshift([h, 0]); });
    const rows = all.filter(function(x) { return (!q || x[0].indexOf(q) !== -1) && (!cookieState.onlyKept || kept.has(x[0])); });
    rows.sort(function(a, b) { return (kept.has(b[0]) - kept.has(a[0])) || b[1] - a[1] || a[0].localeCompare(b[0]); });
    box.innerHTML = rows.slice(0, 400).map(function(x) {
        return '<label class="option-row checkbox cookie-row"><input type="checkbox" data-cookie="' + escapeHtml(x[0]) + '"' + (kept.has(x[0]) ? ' checked' : '') + '>' +
            '<span class="indicator"></span><span class="opt-text"><strong>' + escapeHtml(x[0]) + '</strong></span>' +
            '<span class="cookie-n">' + (x[1] ? fmt(x[1]) : '') + '</span></label>';
    }).join('') || '<div class="cookie-empty">' + escapeHtml(t('Nothing found')) + '</div>';
}
async function bindCookieKeep() {
    const box = settingsBody.querySelector('#cookieList');
    if (!box) return;
    settingsBody.querySelector('#cookieSearch').addEventListener('input', function(e) { cookieState.query = e.target.value; renderCookieList(); });
    settingsBody.querySelector('#cookieOnlyKept').addEventListener('click', function() { cookieState.onlyKept = !cookieState.onlyKept; renderCookieList(); });
    box.addEventListener('change', function(e) {
        const cb = e.target.closest('[data-cookie]');
        if (!cb) return;
        const set = new Set(settings.keepCookies || []);
        if (cb.checked) set.add(cb.dataset.cookie); else set.delete(cb.dataset.cookie);
        settings.keepCookies = Array.from(set).sort();
        if (persistSettings()) showSaveIndicator();
        settingsBody.querySelector('#cookieCount').textContent = t('{n} kept', { n: fmt(set.size), count: set.size });
    });
    renderCookieList();
    if (cookieState.hosts || cookieState.loading || !hasBridge()) return;
    cookieState.loading = true;
    renderCookieList();
    try { cookieState.hosts = await window.__TAURI__.core.invoke('cookie_hosts'); } catch (e) { cookieState.hosts = []; }
    cookieState.loading = false;
    renderCookieList();
}

document.addEventListener('visibilitychange', function() {
    document.documentElement.classList.toggle('paused', document.hidden);
});

sysBody.addEventListener('click', function(e) {
    const b = e.target.closest('[data-svcf]');
    if (!b) return;
    const parts = b.dataset.svcf.split(':');
    sysState.svc[parts[0]] = parts[1];
    renderServices();
});

async function askWipeDrives(tool) {
    let disks = [];
    try { disks = (sysState.data.overview || (sysState.data.overview = await window.__TAURI__.core.invoke('sys_overview'))).disks || []; } catch (e) {}
    disks = disks.filter(function(d) { return d.fs !== 'vfat' && d.fs !== 'exfat' || d.total > 8e9; });
    if (!disks.length) { showToast('No drives found', 'warn'); return; }
    const chosen = new Set((settings.wipeDrives && settings.wipeDrives.length ? settings.wipeDrives : ['/']).filter(function(m) { return disks.some(function(d) { return d.mount === m; }); }));
    pendingTool = { tool: tool, id: tool.id, paths: Array.from(chosen) };
    toolConfirmTitle.textContent = t(tool.title);
    toolConfirmText.textContent = t(tool.warning) + ' ' + t('Tick the drives to wipe. Your choice is remembered.');
    const old = document.getElementById('wipeDrives');
    if (old) old.remove();
    toolConfirmText.insertAdjacentHTML('afterend', '<div class="wipe-drives" id="wipeDrives">' + disks.map(function(d) {
        const free = Math.max(0, d.total - d.used);
        return '<label class="ds-item wipe-drive"><input type="checkbox" value="' + escapeHtml(d.mount) + '"' + (chosen.has(d.mount) ? ' checked' : '') + '><span class="ds-box"></span>' +
            '<span class="ds-body"><strong>' + escapeHtml(d.mount) + '</strong><small>' + escapeHtml(d.fs + ' · ' + d.device) + '</small></span>' +
            '<span class="wipe-free">' + escapeHtml(t('{size} free', { size: humanSize(free) })) + '</span></label>';
    }).join('') + '</div>');
    const box = document.getElementById('wipeDrives');
    const sync = function() {
        const picked = Array.prototype.filter.call(box.querySelectorAll('input'), function(i) { return i.checked; }).map(function(i) { return i.value; });
        pendingTool.paths = picked;
        settings.wipeDrives = picked;
        persistSettings();
        confirmToolBtn.disabled = picked.length === 0;
    };
    box.addEventListener('change', sync);
    confirmToolBtn.disabled = chosen.size === 0;
    toolConfirmModal.classList.add('show');
}
async function runWipeDrives(tool, mounts) {
    for (let i = 0; i < mounts.length; i++) {
        if (mounts.length > 1) showToast(t('Wiping {mount} ({i} of {n})', { mount: mounts[i], i: i + 1, n: mounts.length }));
        const res = await executeTool(tool, [mounts[i]]);
        if (res === 'stopped') break;
    }
}

window.addEventListener('resize', function() { if (app.classList.contains('settings-open')) fitCookieList(); });
