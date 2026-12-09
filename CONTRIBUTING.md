# Contributing to Hans Cleaner

Thank you for your interest in Hans Cleaner. Bug reports, translations and code contributions are
welcome.

Hans Cleaner is developed and maintained by **Sheolware** (https://www.sheolware.com,
sheolmustafa@gmail.com).

## Before you start

- Read [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md), especially the **Deletion rules**. A disk
  cleaner can destroy data, so safety comes before features.
- For security problems, do not open a public issue. Follow [SECURITY.md](SECURITY.md).
- For larger changes, open an issue first so the approach can be agreed before you write code.

## Reporting bugs

Include:

- distribution and version (for example Ubuntu 24.04, Fedora 41, Arch)
- install method (`install.sh` system or `--user`)
- Hans Cleaner version (Tools → About)
- what you did, what you expected, and what happened
- for cleaning problems, the result of a **Dry Run** of the same selection

## Development setup

```sh
npm ci
npx tauri dev              # run the app with live reload
./install.sh               # build and install the current source
```

## Pull requests

1. Fork the repository and create a branch from `main`.
2. Keep each pull request focused on one change.
3. Make sure the following pass before you open the pull request:

   ```sh
   cd src-tauri
   cargo build --release
   cargo clippy --release      # no warnings
   node --check ../src/main.js ../src/i18n.js
   ```

4. Test cleaning changes with **Dry Run** first, then on a test user or virtual machine. Never
   test new cleaning rules on a system you care about.
5. Describe what changed and how you tested it.

## Rules for cleaning code

- Every new target must be added to the allow list in `guard.rs`. Do not widen existing entries.
- Delete, move and restore files only through `safefs.rs`.
- Never follow symlinks, and never cross file systems.
- Anything that can make a system unbootable or lose user data must either be a manual item or
  carry `risk: 'danger'` with a clear `warning`. Danger items are never selected by default.
- Commands must run non-interactively, without a shell, with arguments passed as a list.

## Translations

All strings live in `src/i18n.js`. The key is the English text. To improve a language, edit its
section. To add a language:

1. Add it to `I18N_LANGS` with its native name and English name.
2. Translate every key. Keep `{placeholders}` unchanged.
3. Add plural forms as objects (`one`, `few`, `many`, `other`) where the language needs them.
4. Add right-to-left languages to `I18N_RTL`.

## Code style

- Match the style of the surrounding code.
- Write user-facing text in plain, short English, and add every new string to all languages.
- Do not add external resources such as fonts, scripts or images from the network. The app must
  work fully offline.

## License

By contributing, you agree that your contributions are licensed under the
[GNU General Public License v3.0 or later](LICENSE), the license of this project.

The names "Hans Cleaner" and "Sheolware" and the Hans Cleaner logo are not covered by the code
license. See [TRADEMARKS.md](TRADEMARKS.md).
