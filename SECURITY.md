# Security Policy

Hans Cleaner deletes files and can run tasks as root through a `pkexec` helper. Security reports
are taken seriously and handled with priority by **Sheolware**.

## Supported versions

Security fixes are released for the latest published version only. Please update before you
report a problem.

## Reporting a vulnerability

**Do not open a public issue for security problems.**

Report privately through one of these channels:

- the **Report a vulnerability** button in the repository's Security tab (GitHub private
  vulnerability reporting)
- email to sheolmustafa@gmail.com
- the contact options on https://www.sheolware.com

Please include:

- the affected version and install method (`install.sh` system or `--user`)
- a description of the problem and its impact
- steps to reproduce, or a proof of concept
- whether the problem needs root, another local user, or only the logged-in user

## What to expect

- Acknowledgement of your report within **3 working days**
- An initial assessment within **10 working days**
- A fix, release and public advisory, coordinated with you

You are credited in the advisory unless you ask not to be.

## Scope

In scope:

- deleting, moving or writing files outside the documented targets
- privilege escalation through the root helper or the polkit action
- symlink, hard link or race attacks against cleaning, backup or restore
- command injection into package manager or system commands
- `install.sh` or `uninstall.sh` touching files outside their own install locations

Out of scope:

- files deleted by an item the user selected and confirmed, when the behaviour matches the
  documentation and the warning shown
- problems that need an attacker who is already root
- issues in third-party software (WebKitGTK, polkit, package managers) that should be reported to
  those projects
