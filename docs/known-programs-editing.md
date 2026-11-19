# Editing the known-programs list

My connections compares each program's name with `crates/connections/known-programs.yaml`. You
can add, edit or delete entries; then run:

```text
cargo xtask check-programs
```

It checks every rule below, prints the number of entries by category, and fails on any
problem. The tests run the same check.

## What the list decides

| State | When | Colour |
|---|---|---|
| Known (or "Part of Windows / Linux") | The name is on the list | green |
| Not on Vestige's list yet | The name is not on the list | neutral grey, calm wording |
| Take a look | A real anomaly: a listed name running from another folder than the documented one; a name one letter away from (or looking like) a system program's name; a program running from a temporary or Downloads folder | amber |

Being on the list means "this name belongs to a known program", nothing more. Not being on it is
normal. Nothing is ever called dangerous.

## One entry

```yaml
- id: dropbox                     # unique, lower case
  os: windows                     # windows or linux
  category: cloud-sync            # see the list below
  names: [dropbox.exe, dropboxupdate.exe]   # process names, lower case
  kind: app                       # app, or system for parts of the operating system
  publisher: Dropbox, Inc.
  description:
    en: Dropbox desktop app and its updater, which sync your Dropbox files.
    fr: Application de bureau Dropbox et son outil de mise à jour, qui synchronisent vos fichiers Dropbox.
  folders: []                     # optional, see below
  source: https://help.dropbox.com/installs/configuring-firewall
  last_verified: 2026-11-18
```

Rules:

- **Source:** an official page of the program: the publisher's product page or documentation,
  or the project's own repository or manual. No entry without one; never a third-party site.
- **Choice:** programs are listed because they are widely used, never because they are on a
  particular computer. Nothing in this file may describe a specific PC or its owner.
- **Process name:** from the publisher's documentation when it names it (then nothing more to
  add). Otherwise from the project's own public source code, with:
  ```yaml
  name_documented: false
  name_source: https://raw.githubusercontent.com/<project>/<file>   # the line that names it
  ```
  The app then says "process name not documented by the publisher". No entry without a public
  source for its name.
- **Names:** exactly as the operating system reports them, lower case. On Linux a process name is
  at most 15 characters (`systemd-timesyncd` is reported as `systemd-timesyn`). A name can be on
  one entry only.
- **Folders:** only when the source documents where the program is installed. Lower case, ending
  with `\` or `/`. With no folder, the entry is a **name match only**: the page says so and no
  folder is checked.
- **Categories:** `system`, `browser`, `vpn`, `messaging`, `password-manager`, `cloud-sync`,
  `game-launcher`, `developer-tool`, `updater`, `hardware`, `security`, `other`.
- **Description:** one plain sentence in English and French (typographic apostrophes in
  French).
- **`last_verified`:** the day you read the source (`YYYY-MM-DD`).
- `kind: system` names are also used to spot imitations (a different name one letter away), so
  add system programs with care.
