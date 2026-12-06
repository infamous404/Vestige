# Development guide

## Quick start

*Démarrage rapide en français : [plus bas](#démarrage-rapide).*

Exact versions the project is built and tested with (Rust is enforced by `rust-toolchain.toml`;
use the same versions of the other tools):

| Tool | Version | Why |
|---|---|---|
| Rust | 1.100.0, pinned in `rust-toolchain.toml` (rustup installs it on first use) | the whole project |
| Trunk | 0.22.1 | builds the window's WebAssembly |
| Tauri CLI (`cargo tauri`) | 2.12.4 | runs and bundles the app |
| wasm-bindgen-cli | 0.2.130, must match `app/ui/Cargo.toml` | Trunk runs offline with this local copy |

**Windows 10/11** (PowerShell):

```powershell
winget install --id Microsoft.VisualStudio.2022.BuildTools -e --override "--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
winget install --id Rustlang.Rustup -e
winget install --id StrawberryPerl.StrawberryPerl -e
cargo install --locked trunk --version 0.22.1
cargo install --locked tauri-cli --version 2.12.4
cargo install --locked wasm-bindgen-cli --version 0.2.130
```

Open a new terminal, then from the repository root: `cargo xtask ci` (checks and tests) and
`cargo tauri dev` (the app, with its development data folder).

**Linux, Ubuntu 24.04** (bash):

```bash
sudo apt update
sudo apt install -y build-essential curl pkg-config perl libssl-dev libdbus-1-dev \
  libwebkit2gtk-4.1-dev libxdo-dev libayatana-appindicator3-dev librsvg2-dev
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal
. "$HOME/.cargo/env"
cargo install --locked trunk --version 0.22.1
cargo install --locked tauri-cli --version 2.12.4
cargo install --locked wasm-bindgen-cli --version 0.2.130
```

Then `cargo xtask ci` and `cargo tauri dev`. The app keeps its key in your desktop keyring
(GNOME Keyring or KWallet); without one it shows why and opens nothing. The CLI:
`cargo run -p vestige-cli -- help`.

**How long the first build takes, honestly:** the first build compiles OpenSSL and SQLCipher
from source, Tauri, and several hundred crates. On the PC this project is developed on, the
first `cargo tauri dev` took 5 to 15 minutes and the first release build 20 to 30 minutes; a
slower machine or a virtual machine can take longer. The `cargo install` lines above add a few
minutes each. Later builds take seconds (window code) to a few minutes (backend). These are
rough observations, not measurements under controlled conditions.

### Démarrage rapide

Versions exactes : Rust 1.100.0 (fixée dans `rust-toolchain.toml`, installée par rustup au
premier usage), Trunk 0.22.1, Tauri CLI 2.12.4, wasm-bindgen-cli 0.2.130 (doit correspondre à
`app/ui/Cargo.toml`).

- **Windows 10/11** : les mêmes commandes PowerShell que ci-dessus (outils de compilation de
  Visual Studio 2022, rustup, Strawberry Perl, puis les trois `cargo install`).
- **Linux, Ubuntu 24.04** : les mêmes commandes bash que ci-dessus (paquets `apt`, rustup, puis
  les trois `cargo install`). L’application garde sa clé dans le trousseau de votre bureau
  (GNOME Keyring ou KWallet); sans trousseau, elle explique pourquoi et n’ouvre rien.

Ensuite, à la racine du dépôt : `cargo xtask ci` (vérifications et tests), `cargo tauri dev`
(l’application, avec son dossier de données de développement) et
`cargo run -p vestige-cli -- help` (l’outil en ligne de commande).

**Durée de la première compilation, honnêtement :** elle compile OpenSSL et SQLCipher à partir
du code source, Tauri et plusieurs centaines de crates. Sur le PC où le projet est développé, le
premier `cargo tauri dev` a pris de 5 à 15 minutes et la première version de production de 20 à
30 minutes; une machine plus lente ou une machine virtuelle peut prendre plus de temps. Chaque
`cargo install` ajoute quelques minutes. Les compilations suivantes prennent quelques secondes
(code de la fenêtre) à quelques minutes (code du moteur). Ce sont des observations
approximatives, pas des mesures faites dans des conditions contrôlées.

## One-time setup (Windows)

On a new PC, in PowerShell:

```powershell
winget install --id Microsoft.VisualStudio.2022.BuildTools -e --override "--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
winget install --id Rustlang.Rustup -e
winget install --id StrawberryPerl.StrawberryPerl -e   # build-time only, for SQLCipher's OpenSSL
cargo install --locked trunk --version 0.22.1
cargo install --locked tauri-cli --version 2.12.4
cargo install --locked wasm-bindgen-cli --version 0.2.130   # must match app/ui/Cargo.toml
```

WebView2 ships with Windows 11. Open a **new** terminal afterwards so `cargo` and `perl` are on
the PATH. The Rust toolchain version is pinned in `rust-toolchain.toml` and installs itself.

## Run the app

From the repository root:

```powershell
cargo tauri dev
```

- The first run compiles OpenSSL/SQLCipher and Tauri: allow 5 to 15 minutes. Later runs take
  seconds.
- Tauri starts `trunk serve` (the UI on `http://127.0.0.1:1420`) and opens the Vestige window.
- Editing UI code (`app/ui`) rebuilds and reloads the window. Editing backend code
  (`app/src-tauri`, `crates/*`) restarts the app.
- Logs in the terminal show commands and storage status, never personal data.
- `VESTIGE_LOG=debug|info|warn` overrides the log level (development builds default to debug,
  releases to warn). Emails are logged masked, passwords never.

### Test data only: never the real data

Rule: **every measurement, test and demo uses a throwaway data folder, never your real data.**
It is enforced in code (`app/src-tauri/src/datadir.rs`, `xtask/src/sandbox.rs`) and by tests
(`xtask/tests/workspace_guard.rs`):

| How the app is started | Data folder | Keys |
|---|---|---|
| Installed app or release build, started normally | `%LOCALAPPDATA%\ca.vestige.desktop` (your real data) | Windows Credential Manager, service `Vestige` |
| Any development build (`cargo tauri dev`) | `%LOCALAPPDATA%\ca.vestige.desktop.dev` | Credential Manager, service `Vestige-dev` |
| Any build with `VESTIGE_DATA_DIR=<absolute folder>` | that folder, emptied of Vestige's files at every start | in memory only (Credential Manager is not touched) |

- `cargo xtask netcheck` and `cargo xtask demo` set `VESTIGE_DATA_DIR` to a new folder under
  `target\tmp\`, delete it afterwards, and compare your real data folder before and after.
- The app refuses to start if `VESTIGE_DATA_DIR` is relative, is (or contains, or is inside)
  a real or development data folder, or is a folder with content that Vestige did not create.
- A banner in the window says when it is not using your real data.
- Unit and integration tests use temporary folders and an in-memory key store.

To show the app to someone, or to take screenshots:

```powershell
cargo xtask demo        # release build, empty throwaway folder; then turn on demo mode in Settings
```

### See the first-run screens again

Close the development build, then delete its database (a new key is created automatically
next time):

```powershell
Remove-Item "$env:LOCALAPPDATA\ca.vestige.desktop.dev\vestige.db"
```

### Browser preview (UI only)

```powershell
cd app
trunk serve
```

Open `http://127.0.0.1:1420` in a browser. A banner says it is a preview: an in-memory
stand-in replaces the backend, nothing is saved, and nothing is looked up. Useful for layout
work and screenshots. Reload to start over.

Shortcuts in the URL hash (browser preview only; the real app ignores them), combined with `&`:

| Shortcut | Effect |
|---|---|
| `#skip-intro` | Skip the consent screen and the walkthrough |
| `#light` | Light theme |
| `#fr` / `#en` | Language |
| `#page=design` | Design preview (all components with fake data; development builds only) |
| `#page=ledger`, `#ledger-empty`, `#host-sites` | Network ledger page (fake entries) / with no entry / with the opt-in username sites on |
| `#page=settings`, `plan`, `history`, `connections`, `generator`, `practices`, `ledger` | Open that page (the username check is on the Dashboard) |
| `#storage=wrong-key`, `key-missing`, `in-use`, `keychain`, `too-new`, `other` | Show a storage error screen |
| `#scan=typical` | Start with the fake "Typical" scan (demo banner) |
| `#scan=limited`, `down`, `offline`, `none-limited` | Fake scan in that state (rate limit with cache, provider down, offline, rate limit without cache) |
| `#offline`, `#demo` | Turn offline or demo mode on |
| `#why` | Open the "Why this score" panel |
| `#notice` | The username-check notice is already confirmed |
| `#webview-notice`, `#test-data` | Show the WebView2 diagnostic-data notice / the test-data banner |
| `#check=running` | Start with a fake username check in progress (on the Dashboard) |
| `#open-all` | Open every step on the Action plan page (for screenshots) |

Example: `http://127.0.0.1:1420/#skip-intro&light&page=design`.

### If the app says your data can't be opened

Vestige refuses to guess: if the database and its key in Windows Credential Manager don't match
(or the key is missing), it says so and deletes nothing. The screen offers **Start fresh**, which
(after you tick a confirmation box) deletes the old database and its key and starts over.

Only one Vestige window can use the data at a time (`vestige.lock` in the data folder); a second
one shows "Vestige is already open in another window".

## Release build

```powershell
cargo xtask release --no-bundle   # target\release\vestige-app.exe, nothing downloaded
cargo xtask release               # also the NSIS installer (downloads NSIS tooling once)
```

`cargo xtask release` wraps `cargo tauri build` so the files carry no trace of your machine: it
builds in a neutral folder outside your user profile (`VESTIGE_BUILD_DIR`, default
`C:\vestige-build`), remaps the Cargo home, repository and build folder in every path, keeps
only the debug file's name, copies the executable and installer to `target\release\`, and
searches them for your user name, computer name and paths. A plain `cargo tauri build` works
for local testing but embeds those paths: never share its output.

- Runs `trunk build --release` first (no `wasm-opt`: `data-wasm-opt="0"` in `app/index.html`),
  then embeds the UI in the executable. The production CSP applies; there is no dev server.
- The first release build compiles OpenSSL for SQLCipher again (run it from PowerShell, where
  `perl` is Strawberry Perl, not Git Bash's own Perl): allow 20 to 30 minutes. Later builds
  are much faster.
- Release logs default to `warn`; run with `VESTIGE_LOG=debug` to see each command.

After every step, measure the release build's outbound connections (including WebView2's child
processes) and update `docs/threat-model.md`:

```powershell
cargo xtask netcheck --seconds 120
```

It runs the build with a throwaway data folder (see "Test data only" above) and fails if your
real data folder changed during the run.

## Where things live

| Path | What |
|---|---|
| `app/src-tauri` | Tauri backend: window, commands, wiring to the crates |
| `app/ui` | Leptos UI (WebAssembly), styles in `app/ui/styles/main.css` |
| `app/ipc` | Command names and payload types shared by backend and UI |
| `app/index.html`, `app/Trunk.toml` | Trunk entry point (Tauri runs Trunk from `app/`) |
| `crates/i18n/locales` | All UI text, fr-CA and en-CA |
| `%LOCALAPPDATA%\ca.vestige.desktop\vestige.db` | Encrypted database (SQLCipher); `vestige.lock` next to it |
| Windows Credential Manager → `database-key.Vestige`, `cache-hmac-key.Vestige` | Encryption keys |

## Checks

Before the first push from a clone, turn on the personal-data guard (it runs
`cargo xtask privacy-scan --history` before every push):

```powershell
git config core.hooksPath .githooks
```

```powershell
cargo xtask ci                     # fmt, clippy -D warnings, all tests
cargo check --target wasm32-unknown-unknown -p vestige-ui -p vestige-core -p vestige-i18n
cargo deny check
cargo audit
```

## Icons

The logo's source is `assets/vestige-logo-source.png` (transparent background). The app icon
and the logo shown in the window are made from it with Rust (trimmed, scaled and written as
new files, so no metadata of the source is kept), then the icon is expanded by the Tauri CLI:

```powershell
cargo xtask render-icon assets/vestige-logo-source.png assets/app-icon-1024.png 1024 3
cargo xtask render-icon assets/vestige-logo-source.png app/ui/images/vestige-mark.png 256 0
cargo tauri icon assets/app-icon-1024.png --output app/src-tauri/icons
```

(Remove the generated `android/` and `ios/` folders: Vestige is desktop-only.) A new logo
source must have no text, XMP or C2PA metadata chunks: check before committing.
