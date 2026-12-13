<p align="center"><img src="app/ui/images/vestige-mark.png" width="128" height="128" alt="Vestige logo"></p>

# Vestige

<p align="center">
  <a href="https://github.com/infamous404/Vestige/releases/latest/download/Vestige-Setup-x64.exe"><img src="docs/images/download-windows.svg" height="56" alt="Download for Windows (.exe)"></a>
  &nbsp;
  <a href="https://github.com/infamous404/Vestige/releases/latest/download/vestige_amd64.deb"><img src="docs/images/download-linux-deb.svg" height="56" alt="Download for Linux (.deb, recommended for Ubuntu and Debian)"></a>
</p>
<p align="center">
  Windows 10 and 11 · Linux .deb is recommended for Ubuntu and Debian.<br>
  Other Linux: <a href="https://github.com/infamous404/Vestige/releases/latest/download/Vestige-x86_64.AppImage">AppImage</a> (on Ubuntu 24.04 and later it
  needs <code>libfuse2t64</code>). How to install: <a href="#download">below</a>.
</p>

*[Version française](README.fr.md)*

Vestige is a free, open-source desktop app that checks **your own** online exposure and gives
you a plain plan to reduce it. No account, no telemetry, everything stored on your computer,
encrypted. Windows and Linux; French (Canada) and English (Canada).

**Status:** version 1.0.0, the first release, is out.

Vestige is a self-check tool only. It is not for looking up other people.

## Download

One file per system, always the latest version, from this repository's
**[Releases page](https://github.com/infamous404/Vestige/releases/latest)**. Download only from
there.

### Windows 10 and 11 (64-bit)

1. Download **[Vestige-Setup-x64.exe](https://github.com/infamous404/Vestige/releases/latest/download/Vestige-Setup-x64.exe)**.
2. Open it. Windows may show "Windows protected your PC": click **More info**, then
   **Run anyway** (why: [Windows SmartScreen](#windows-smartscreen) below).
3. Click **Install**. At the end, **Run Vestige** is ticked: click **Finish** and Vestige opens.

It installs for your user only (no administrator rights), in `%LOCALAPPDATA%\Vestige`.

### Linux: Ubuntu and Debian (recommended)

1. Download **[vestige_amd64.deb](https://github.com/infamous404/Vestige/releases/latest/download/vestige_amd64.deb)**.
2. In a terminal, in the download folder: `sudo apt install ./vestige_amd64.deb`
3. Open **Vestige** from your applications menu.

### Linux: other distributions (AppImage)

1. Download **[Vestige-x86_64.AppImage](https://github.com/infamous404/Vestige/releases/latest/download/Vestige-x86_64.AppImage)**.
2. Make it runnable: `chmod +x Vestige-x86_64.AppImage`. On Ubuntu 24.04 and later, first
   `sudo apt install libfuse2t64` (older Ubuntu: `libfuse2`).
3. Run it: `./Vestige-x86_64.AppImage`

On Linux, Vestige needs a running keyring (GNOME Keyring or KWallet) to keep its encryption
key; without one it refuses to open and says why. The Linux packages are built and tested
automatically on Ubuntu, and the app was tested on Ubuntu 24.04 during development. If
something doesn't work on your distribution, please open an issue.

### Check the download (recommended)

The release has a `SHA256SUMS.txt` file with one fingerprint per file. Compare yours with it
before you install.

Windows (PowerShell, in the folder of the download):

```powershell
(Get-FileHash .\Vestige-Setup-x64.exe -Algorithm SHA256).Hash.ToLower()
```

The result must equal the line for that file in `SHA256SUMS.txt`.

Linux (in the folder with the download and `SHA256SUMS.txt`):

```text
sha256sum --check --ignore-missing SHA256SUMS.txt
```

It must print `OK` for your file. If you use the GitHub command-line tool, you can also check
that GitHub built the file from this repository:
`gh attestation verify <file> --repo infamous404/Vestige`.

### Windows SmartScreen

The installer is **not code-signed yet** (signing through a free open-source programme is
planned once the repository is public). Because of that, Windows usually shows a blue window,
**"Windows protected your PC"**, with **Unknown publisher**. To go on safely:

1. Check the fingerprint as above. If it does not match, delete the file and do not run it.
2. Click **More info**. The app name must be the Vestige installer and the publisher
   **Unknown publisher**.
3. Click **Run anyway**.

Your browser may also say the file is not commonly downloaded; keep it only if the fingerprint
matches. Never turn SmartScreen off for this.

### Uninstall

First, in Vestige, use **Settings → Delete all my data**: it removes the database and the keys
in your system's keychain. Then remove the program: Windows **Settings → Apps → Installed apps →
Vestige → Uninstall**; Debian or Ubuntu `sudo apt remove vestige`; AppImage: delete the file.

## What it does

- **Home: your information and one Check.** Add your email addresses, usernames and phone
  numbers. Check looks up leaks of your email addresses (XposedOrNot), looks for public profiles
  under your usernames on the WhatsMyName site list (after a one-time notice: each site sees
  the request), and reads what your phone number reveals, fully offline. Results: a **risk
  score from 0 to 100** where every finding shows the points it adds, a short summary and one
  next step. Username results are approximate, never proof.
- **My plan:** steps built only from what was found, with official help pages.
- **Past checks:** a reduced history (score, level, date, names of leaks and sites).
- **My computer** (reads nothing until you click):
  - **Connections:** which programs talk to which servers, with the country and network
    operator from an offline database (approximate, never proof). Programs show as Known, Not
    on Vestige's list yet, or Take a look (only for a real anomaly).
  - **Wi-Fi:** protection, encryption and signal. Never the network name or your location.
  - **Traffic:** after **Start watching**, which programs use the internet, how much, and to
    where, until you stop (at most 60 minutes). Windows shows activity (connections); Linux
    counts bytes per program (not yet confirmed on a real Linux machine). Optional, off by
    default: a daily summary kept 7 to 90 days.
  - **Firewall:** the firewall's state and rules in plain words, read-only.
  - **Expert mode (optional):** with Npcap (Windows) or libpcap (Linux) that **you** installed,
    Traffic can also read packet headers: data per program on Windows and server names from
    DNS answers. Headers only, memory only, nothing saved or sent. It usually needs
    administrator rights, which Vestige never asks for. Not yet tried with a real Npcap.
- **Password maker:** random passwords, and **Is my password safe?** (Pwned Passwords: only 5
  characters of a scrambled fingerprint leave your computer).
- **Clean a file:** shows what photos, videos and documents reveal (place, dates, camera, names,
  hidden thumbnails, comments) and writes a clean copy next to them. JPEG, PNG, WebP, HEIC,
  MP4, MOV, PDF, Word, Excel, PowerPoint and OpenDocument. Nothing is sent.
- **Learn:** trusted open-source tools and replacements, good habits, and official sources
  for your privacy rights in several regions.
- **Requests sent:** every request Vestige sent this session, and a count in the top bar.
- **Settings:** Simple or Advanced view, bigger text, light or dark theme, offline mode, demo
  mode (made-up data), PDF and JSON export, and **Delete all my data**.

## Privacy

- Nothing leaves your computer until you press a button that starts a check, and never in
  offline mode. Hosts outside a fixed list are refused in code. Every request is listed on the
  Requests sent page. Details: [PRIVACY.md](PRIVACY.md).
- What leaves, to whom, and what each service can learn, with measurements:
  [docs/threat-model.md](docs/threat-model.md) and [docs/egress.md](docs/egress.md).
- Local data is in an SQLCipher-encrypted database; its key is in the system's keychain.
- Each release build's own outbound connections are measured: Vestige's process makes none
  until you start a check. On Windows the window uses Microsoft Edge WebView2, whose own
  processes sometimes open a connection to Microsoft (measured and explained in the threat
  model).
- 100% Rust. `unsafe` code only in `app/webview2/src/lib.rs` (WebView2 calls Tauri does not
  expose) and `crates/capture/src/pcap.rs` (calling your own Npcap or libpcap in expert mode),
  each block small and commented; a test fails if it appears anywhere else.

## Command-line tool

`vestige` (crate `crates/cli`) runs the same self-check on your own profile from a terminal or
a script: masked output by default, JSON reports in the app's export format, exit codes for
scripts (`--fail-on high` exits 3), French and English. Addresses, usernames and passwords are
read from standard input, never from the command line. See [docs/cli.md](docs/cli.md).

```text
vestige consent
echo "you@example.com" | vestige profile add-email
vestige check --fail-on high
vestige report --json --output report.json
```

## Build from source

Requires the Rust toolchain pinned in `rust-toolchain.toml`, plus Trunk, the Tauri CLI and
`wasm-bindgen-cli` (versions in [docs/development.md](docs/development.md)).

```text
cargo xtask ci          # fmt, clippy, all tests
cargo tauri dev         # run the app (development data folder)
cargo xtask release     # release build without traces of the build machine
```

## More

[PRINCIPLES.md](PRINCIPLES.md) (what Vestige promises), [CONTRIBUTING.md](CONTRIBUTING.md) (how to
help), [GLOSSARY.md](GLOSSARY.md) (the words, in plain language), [CHANGELOG.md](CHANGELOG.md),
[SECURITY.md](SECURITY.md) (reporting a problem).

## Licence and credits

Created by infamous404. Code licensed under the [Apache License 2.0](LICENSE); see
[NOTICE](NOTICE) and [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).

- Leak data: [XposedOrNot](https://xposedornot.com). Its terms require attribution and a
  licence from XposedOrNot for commercial use of its data (the code's licence does not change
  that). The provider can be swapped (`docs/providers.md`).
- Site list: [WhatsMyName](https://github.com/WebBreacher/WhatsMyName) by Micah Hoffman and
  contributors, CC BY-SA 4.0, bundled unmodified in its own crate.
- Countries and network owners: IP Geolocation by [DB-IP](https://db-ip.com), CC BY 4.0, bundled
  unmodified; part of DB-IP's data comes from [GeoNames](https://www.geonames.org), CC BY 3.0.
- Phone data: [libphonenumber](https://github.com/google/libphonenumber) by The Libphonenumber
  Authors, Apache-2.0, bundled unmodified.
- Font: Inter by The Inter Project Authors, SIL Open Font License 1.1.

Data sources: [DATA_SOURCES.md](DATA_SOURCES.md).
