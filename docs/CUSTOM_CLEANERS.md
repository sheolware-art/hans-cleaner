# Custom cleaners

Hans Cleaner can clean apps it does not know about. Describe each app in an XML file and put the
file into:

```
~/.config/hans-cleaner/cleaners/
```

Then open **Settings → Cleaning → Custom Cleaners** and press **RELOAD**. The app appears in the
**Custom Cleaners** category on the main screen, with one area for every option in the file.
**OPEN FOLDER** creates the folder and an `example.xml.sample` you can copy.

The format is a subset of [BleachBit's CleanerML](https://docs.bleachbit.org/doc/cleanerml.html),
so many BleachBit cleaners work after small changes.

## Example

```xml
<?xml version="1.0" encoding="UTF-8"?>
<cleaner id="myapp">
  <label>My App</label>
  <description>Cache and logs of My App</description>
  <running type="exe">myapp</running>
  <option id="cache">
    <label>Cache</label>
    <description>Downloaded images and thumbnails</description>
    <action command="delete" search="walk.files" path="~/.cache/myapp"/>
  </option>
  <option id="logs">
    <label>Logs</label>
    <description>Old log files</description>
    <warning>Logs help with bug reports.</warning>
    <action command="delete" search="glob" path="~/.config/myapp/logs/*.log"/>
  </option>
</cleaner>
```

## Elements

| Element | Meaning |
|---------|---------|
| `<cleaner id="…">` | One app. The id may contain letters, digits, `-` and `_`, and must be unique across all files. |
| `<label>` | Name shown in the app. |
| `<description>` | Short text under the name. An option without its own description uses the cleaner's. |
| `<running type="exe">name</running>` | While a process with this name runs, the app is skipped and shown as "open". |
| `<running type="pathname">~/path</running>` | While this file exists (for example a lock file), the app is skipped. |
| `<option id="…">` | One area that can be selected on its own. |
| `<warning>` | Shown before cleaning; the area is marked as risky. |
| `<action command="delete" search="…" path="…"/>` | What to delete. An option can have several actions. |
| `<action command="ini" search="file" path="…" section="…" parameter="…"/>` | Removes `parameter` from `[section]` of an INI file, or the whole section when `parameter` is left out. |
| `<action command="json" search="file" path="…" address="a/b"/>` | Removes the key at `address` (keys separated by `/`) from a JSON file. |
| `<action command="vscdb" search="file" path="…" key="…"/>` | Removes the row with this key from the `ItemTable` of a VS Code style `state.vscdb` database. |

Elements and actions with an `os` attribute other than `linux` or `unix` are ignored, so files
written for several systems can be used as they are.

## Search types

| `search` | Deletes |
|----------|---------|
| `file` | the file or folder at `path` |
| `glob` | every match of the pattern; `*`, `?` and `[abc]` are supported |
| `walk.files`, `walk.all` | everything inside the folder; the folder itself is kept |
| `walk.top` | the folder together with everything inside it |

## Editing settings files

`ini` and `json` actions change a file instead of deleting it. Everything else in the file is kept,
the file is replaced in one step, and with Backup Before Delete the original is copied to the
backup first. Keys are matched without regard to case, and KDE keys such as `File1[$e]` match
`File1`. Files that are not plain text, larger than 8 MB, not yours, or links are skipped.

```xml
<option id="recent">
  <label>Recent Media</label>
  <action command="ini" search="file" path="~/.config/vlc/vlc-qt-interface.conf" section="RecentsMRL"/>
  <action command="json" search="file" path="~/.config/Code/User/globalStorage/storage.json" address="openedPathsList"/>
</option>
```

Close the app first, or add a `<running>` element so the option is skipped while the app runs;
otherwise the app may write the old values back when it exits.

## Paths

Paths must be inside your home folder. They can start with `~/`, `$HOME/`, `$XDG_CONFIG_HOME/`,
`$XDG_CACHE_HOME/`, `$XDG_DATA_HOME/` or `$XDG_STATE_HOME/`, or with the full path of your home
folder.

To keep a wrong file from doing damage, these are refused:

- paths outside the home folder, `..`, `**`, and patterns directly in the home folder (`~/*`)
- whole folders such as `~/.config`, `~/.local/share`, `~/.cache`, `~/Documents` or
  `~/Downloads`; a pattern inside them needs a fixed part, for example `~/Downloads/*.part` or
  `~/.config/*/Crashpad`
- `~/.ssh`, `~/.gnupg`, `~/.pki`, `~/.password-store`, `~/.local/share/keyrings` and Hans' own
  folders
- `regex`, `nregex`, `wholeregex`, `nwholeregex` and `type` attributes, and commands other than
  `delete`, `ini` and `json`; the option that uses them is skipped instead of deleting more than
  intended

Problems are listed under Settings → Cleaning → Custom Cleaners with the file name and the
reason. Other options and files keep working.

## Built-in definitions

Hans ships definitions for common apps in the same format (`src-tauri/cleaners/*.xml`). They
appear under **Applications** only when the app is installed. A file of your own with the same
`id` does not replace them; both are listed.

## Notes

- Symbolic links are never followed, Excluded Paths are honoured, and Dry Run and Backup Before
  Delete work as for every other area.
- Custom cleaners run as your own user. They are disabled when the whole app runs as root.
- At most 50 files of up to 256 KB each are read.
