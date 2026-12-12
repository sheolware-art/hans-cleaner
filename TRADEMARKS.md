# Trademarks

The source code of Hans Cleaner is free software under the
[GNU General Public License v3.0 or later](LICENSE). You may use, study, modify and share it under
the terms of that license.

The license covers the code. It does **not** grant rights to the following, which belong to
**Sheolware** (https://www.sheolware.com):

- the name **Hans Cleaner**
- the name and logo of **Sheolware**
- the Hans Cleaner logo and application icon

## Allowed without asking

- Building and using the unmodified software under its original name.
- Redistributing the unmodified, official release archive under the original name, for example
  in a distribution repository, as long as it is not presented as endorsed by Sheolware.
- Referring to the project by name, for example "based on Hans Cleaner" or "a fork of Hans Cleaner".

## Packages from distributions and app stores

Linux distributions, app stores and package managers that people trust are welcome to package
Hans Cleaner **under its own name, with the Hans Cleaner logo and icon**. This covers, among others:

- Flathub and other Flatpak repositories, and the Snap Store
- Debian, Ubuntu, Fedora, openSUSE, Arch Linux and the AUR, NixOS, Gentoo, Alpine, Void, Solus,
  and the distributions built on them
- Homebrew, MacPorts, winget, Scoop, Chocolatey
- FreeBSD ports and other BSD package collections

You may build Hans Cleaner from the source yourself, and you may make the changes a package needs:

- build fixes and changes to install paths
- using the system's copies of libraries instead of the bundled ones
- turning off the app's own updater, if it has one, so updates come from your package manager
- security fixes and fixes backported from newer versions
- changes the sandbox or the polkit helper needs to work in your system, as long as cleaning works as before
- the packaging files themselves (manifests, spec files, desktop files, metainfo, sandbox
  permissions)

In return, please:

1. Keep the features, the name, the icon and the look as they are. A package that adds, removes
   or changes features is a fork, and needs its own name.
2. Make it clear where the package comes from, for example "packaged by the Debian team", so
   people know it is not an official Sheolware build. Send bug reports that are about your
   packaging to your own tracker.
3. Keep the license file and the copyright notices.

You do not need to ask first. We are glad to hear about your package, though: open an issue in
this repository and we will list it and help where we can.

## Not allowed without written permission

- Publishing a modified version under the name "Hans Cleaner" or with the Hans Cleaner logo or icon. (Packages from distributions and app stores, as described
  above, are welcome.)
- Using the names or logos in a way that suggests Sheolware made, endorses or supports a product
  or service it does not.
- Publishing a modified version whose overall appearance (name, icon, colors, layout and theme
  together) is so close to the official Hans Cleaner that users could mistake it for the official
  app or for a release by Sheolware.

## Look and feel

The interface code (HTML, CSS and JavaScript) is covered by the GPL like the rest of the source,
so you may reuse parts of it. We ask that forks and derived apps give themselves their own visual
identity, with their own colors and theme, instead of shipping the Hans Cleaner look unchanged.

## Forks

If you publish a modified version, please:

- give it a different name and icon
- change the application id `com.sheolware.hans` and the polkit action id
  `com.sheolware.hans.helper` to identifiers you own
- change the install folder `/opt/hans-cleaner` so your version does not overwrite the official one
- remove the Sheolware links from the About section, or state clearly that your version is
  not affiliated with Sheolware

This protects users from modified builds that look like the official one.

For permission requests, contact Sheolware at sheolmustafa@gmail.com or through
https://www.sheolware.com.
