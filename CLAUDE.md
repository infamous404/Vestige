# CLAUDE.md — Vestige

Rules and context for anyone (human or AI) working in this repo. **Keep this file updated** whenever a
rule, decision, or the project status changes.

## North star

- Vestige helps anyone understand and reduce their digital exposure: a child, an older person
  who is not technical, or a security professional.
- Simple mode: few words, one clear next step, nothing scary unless it is real. Advanced mode:
  full detail and control.
- Privacy first: everything stays on the computer, every connection is shown in the Network
  ledger, and we claim only what we measured.
- Free forever, open source, Windows and Linux, French and English.
- Quality over quantity: a feature ships only when it is tested, translated and explained.

## What Vestige is

An open-source, privacy-first desktop app that lets a person check **their own** online exposure and
gives them a clear plan to reduce it. Free, no accounts, no telemetry, everything stored locally.

**Scope statement:** Vestige is a *self-check* tool only. It is **not** an OSINT tool for looking up
other people. One "my profile" per install. **No bulk, batch or multi-target lookups of people —
ever.** Allowed later (build nothing for it now):
- one **own-domain email security check** (SPF, DKIM, DMARC...), behind an ownership checkbox;
- a **team roll-up** built only from redacted summaries that each person exports from their own
  copy of Vestige. An admin never enters other people's emails or usernames.

Licence: Apache-2.0, copyright 2026 infamous404 (`LICENSE`, `NOTICE`).

Stack: Tauri 2 (Rust backend) + Leptos (Rust/WASM frontend), Cargo workspace. **Windows and
Linux for v1.0** (see "Cross-platform"); macOS later. Bilingual **fr-CA and en-CA**; French is first-class, not a translation afterthought.

## Hard rules

### Language
- **Rust everywhere**: backend, frontend, CLI, build tooling (`cargo xtask`), CI helpers.
- Another language only if there is truly no Rust option, **and only after asking the owner first**.
- Plain CSS (custom properties / design tokens) for styling. No Node, npm, Tailwind, or JS build steps.
- Optional third-party tools (e.g. Holehe, PhoneInfoga) may only ever run as separate, optional,
  external plugins. Never vendored into or required by the core.

### Cross-platform (owner, 2026-11-17)
- Every core feature works on **Windows and Linux** before v1.0. Windows first, then the Linux
  version of the same feature, before the feature's review is closed where possible.
- OS-specific code sits behind **one platform interface per feature** with `cfg`; no
  `cfg(windows)` scattered through commands or UI.
- Windows-only `unsafe` stays in `app/webview2`, behind `cfg(windows)`.
- Each feature's report says what its Linux version needs and what is unavailable without
  root. CI builds and tests on both.
- Docker and WSL2 only after asking the owner each time (see decisions log).

### Zero cost, always (owner, 2026-11-18)
- The owner does not and will not pay for anything, ever: no paid services, paid APIs, paid or
  larger runners, paid code signing or paid tools. Only free, standard options.
- CI must fit GitHub's free allowance on the private repository (runs simply stop when it runs
  out; no payment method is on file) and runs free on standard runners once public. CI runs
  automatically on push to main; the costly Windows installer job runs only by hand
  (`workflow_dispatch`) and on version tags.
- Code signing only through a free programme (SignPath's free plan for open source), never paid.

### No personal information, no matter what (owner, 2026-11-18)
- Nothing in the repository, its history, builds or docs may say or hint at anything about the
  owner or their PC: names, paths, PC name, addresses, network details, and no "taken from
  programs installed on this PC" or any list of software the owner uses.
- Data files (known programs, best practices) are chosen because programs are widely used, and
  sourced only from official publisher pages, official documentation or the project's own
  public source code.

### Git
- Committing locally is allowed.
- **NEVER** run `git push`, create a public repo, add/alter a GitHub remote's visibility, or publish
  anything unless the owner explicitly says so in that moment. The owner alone decides when the repo
  is pushed and when it becomes public.
- GitHub Actions workflows exist in the repo but only run once the owner allows a push.

### Privacy and security
- No telemetry, analytics, crash reporting, or update pings.
- **No outbound network calls** except the lookups listed under "Data sources". Offline mode must
  block all of them.
- Never log, print, or persist in plain text: emails, passwords, password hashes, API keys.
  Use redacting wrappers (e.g. `Secret<T>` / custom `Debug` impls) for these types.
- Zeroize secrets in memory (`zeroize`, `secrecy`). Passwords are hashed and dropped immediately.
- Local data lives in an encrypted SQLite database (SQLCipher). The DB key is stored in the OS
  keychain (`keyring-core` with a per-platform store), never on disk in plain text.
- **Where data and keys live, per platform** (the identifier `ca.vestige.desktop` decides the
  folder names):
  - Windows: data in `%LOCALAPPDATA%\ca.vestige.desktop` (not roaming); keys in Windows
    Credential Manager (`windows-native-keyring-store`).
  - Linux: data in `$XDG_DATA_HOME/ca.vestige.desktop` (default `~/.local/share/...`); keys in
    the Secret Service (GNOME Keyring, KWallet) through `dbus-secret-service-keyring-store`
    (encrypted session only). **If no keyring daemon is running, Vestige refuses to open
    storage** and says why: never a plain-text key file, never a fallback.
  - Development builds and throwaway folders follow the same rule on both (`.dev` folder and
    `Vestige-dev` service; `VESTIGE_DATA_DIR` with keys in memory only).
- API keys (e.g. optional HIBP key) are stored in the OS keychain only.
- **Never commit real personal data.** All tests, fixtures, demo data, and screenshots use fake data
  only: emails under `example.com` / `example.org` / `.test`, obviously fake usernames, made-up names.
- "Delete all my data" must remove the DB, cache, and keychain entries.
- **Throwaway data only (owner's rule, 2026-11-16):** every measurement, test and demo uses a
  throwaway data folder and **never the owner's real data**. Enforced in code: development
  builds use `%LOCALAPPDATA%\ca.vestige.desktop.dev` and the keychain service `Vestige-dev`;
  `VESTIGE_DATA_DIR=<absolute folder>` gives any build a throwaway folder with keys in memory
  only (`app/src-tauri/src/datadir.rs`). Start the app from tooling only through
  `xtask/src/sandbox.rs` (`cargo xtask netcheck`, `cargo xtask demo`); never run a build against
  the real folder to test or measure something. Guard: `xtask/tests/workspace_guard.rs`.
- **Automation never browses the owner's folders (owner, 2026-12-02).** Tests, screenshots and
  any scripted run never open, list or read the owner's own folders (pictures, documents,
  downloads, desktop...). A file dialog opened by automation starts in the throwaway sample
  folder (`VESTIGE_DIALOG_DIR`, honoured only outside the real data folder), and files are
  picked by typing their names there. Never inspect a dialog's file list, and never print,
  log or store a file name from the owner's folders.
- **The window is untrusted.** Full email addresses, raw breach data and secrets stay in Rust;
  the webview gets masked, minimal display data. A password exists in the page only inside its
  input field, until the scan starts. The window is built in `app/src-tauri/src/window.rs`
  (private mode, navigation locked to the app's pages, no new windows, downloads or
  permissions); never add a window through `tauri.conf.json` alone.
- **`unsafe` code** is forbidden everywhere except `app/webview2/src/lib.rs` (the WebView2 COM
  calls Tauri does not expose) and `crates/capture/src/pcap.rs` (calling the user's own
  Npcap or libpcap, expert mode; owner, 2026-12-06). Each block is small and has a SAFETY
  comment; a guard test scans every source file. Adding unsafe code anywhere needs the
  owner's approval.
- **Screenshots in demo mode only** (owner, 2026-12-06): the screenshot script checks the
  window's demo marker (`demo-mode-chip`) and refuses otherwise; never screenshot real data.
- In docs, claim only what was measured. Never claim "no Microsoft": WebView2 is Microsoft's.
- **Nothing about the owner or their machine in the repository or a build** (2026-11-17): no
  user or computer name, absolute user path, IP/MAC address, Wi-Fi name, email, real result or
  key in any tracked file, commit or build output. Measurement entries name the remote
  service and its address range (e.g. "a Microsoft address in `40.96.0.0/12`"), never the
  exact server (it depends on where the PC is), the machine, its hardware, Windows edition or
  build, or its network. `cargo xtask privacy-scan` (pre-commit hook) and
  `cargo xtask privacy-scan --history` (pre-push hook; both in `.githooks/`, enable with
  `git config core.hooksPath .githooks`; also in CI) must pass. Release builds only through
  `cargo xtask release` (neutral build folder, remapped paths, scanned).
- **The scan safety net fails loudly** (owner, 2026-11-22): the hooks run the scan with
  `set -eu` and `exec`, no pipe (`xtask/tests/hooks_guard.rs` proves a failing scan blocks a
  commit); xtask checks the exit code of every program it runs and fails if git answers only
  part of the history. When running a scan by hand, never pipe its output in a way that hides
  its exit code (no `| tail` without checking `PIPESTATUS`); read the scan's own exit code.

### Ethics / consent
- First launch: ethical-use disclaimer with a required checkbox ("this is my own data"). Nothing
  heavier. Then a short first-run walkthrough.
- Public pages and public APIs only. **No login probing, no password-reset probing**, no scraping
  behind authentication.

## Data sources (providers)

All behind a `Provider` trait in `crates/providers`: swappable, cached, with fallback if one is down.

| Provider | Purpose | Notes |
|---|---|---|
| XposedOrNot API | Email breach lookups | No key. Email is sent to XON (documented in threat model). |
| Pwned Passwords | Password exposure | k-anonymity: send **only the first 5 hex chars of SHA-1**. Use `Add-Padding`. |
| Have I Been Pwned | Email breaches (optional) | **Postponed to v1.5.** Provider code exists but is unreachable: no key screen, and its host is off the allowlist. Only ever with the user's own API key (keychain). |
| DB-IP Lite (bundled) | Country and network owner on My connections | **Offline**: country and ASN MMDB files bundled unmodified in `crates/dbip-data` (CC BY 4.0, kept apart from the MIT/Apache code); GeoNames credited too (DB-IP's terms). No lookup leaves the PC; never downloaded by the app; refreshed by hand (`docs/data-sources.md`). "Approximate, never proof". |
| libphonenumber (bundled) | What the user's own phone number reveals (Home) | **Offline**: metadata in `rlibphonenumber` =2.2.18; Google's geocoding, carrier and time-zone files v9.0.45 unmodified in `crates/phone-data` (Apache-2.0); refreshed by hand (`docs/release-checklist.md`). Never sent, never in the score. |
| WhatsMyName dataset | Username presence on public sites | 632 sites by default; the 21 that put the username in the host name are opt-in (Settings, with a warning). Final dataset (2026-11-09, project archived) bundled unmodified in `crates/wmn-data` (CC BY-SA 4.0, kept apart from the MIT/Apache code, attribution shown). Public profile pages only. Each site sees the request from the user's IP. |

HTTP politeness (shared client): per-host rate limits, timeouts, bounded retries with backoff,
honest `User-Agent` with no personal data, `tokio` + `reqwest` (rustls). How to add a provider is
documented in `docs/providers.md`.

## Architecture

```
vestige/
├─ Cargo.toml              # workspace
├─ crates/
│  ├─ capture/             # vestige-capture: expert-mode packet metadata (libloading, own parsers); unsafe only in src/pcap.rs
│  ├─ clean/               # vestige-clean: Clean a file (JPEG, PNG, WebP, HEIC, MP4/MOV, PDF, Office, ODF), own ZIP and box code, offline
│  ├─ cli/                 # vestige-cli: the `vestige` command (own profile only, masked by default), docs/cli.md
│  ├─ clipboard/           # vestige-clipboard: generated-password copy and clear (Windows WinRT, Linux arboard)
│  ├─ core/                # vestige-core: models, scoring, report rules. NO I/O. Must compile to wasm32.
│  ├─ connections/         # vestige-connections: My connections snapshot, Traffic sampler, firewall reader (Windows, Linux) + known-programs.yaml
│  ├─ dbip-data/           # vestige-dbip-data: DB-IP Lite country + ASN MMDB, unmodified (CC BY 4.0, data only)
│  ├─ i18n/                # vestige-i18n: Fluent (fluent-bundle) fr-CA / en-CA. wasm-safe.
│  ├─ phone/               # vestige-phone: phone number facts, offline (rlibphonenumber + the data below)
│  ├─ phone-data/          # vestige-phone-data: libphonenumber geocoding, carrier, time zones, unmodified (Apache-2.0, data only)
│  ├─ practices/           # vestige-practices: best-practices loader; best-practices.yaml (owner-editable)
│  ├─ providers/           # vestige-providers: Provider trait, HTTP client, cache, fallback, sources
│  ├─ remediation/         # vestige-remediation: guide loader + JSON schema; guides/*.yaml
│  ├─ session/             # vestige-session: data folder guard, storage, profile, checks, saved results (app + CLI, no Tauri)
│  ├─ report/              # vestige-report: PDF export (krilla) and JSON export, bundled Inter, no I/O
│  ├─ storage/             # vestige-storage: SQLCipher DB, migrations, instance lock, keychain secrets
│  └─ wmn-data/            # vestige-wmn-data: WhatsMyName dataset, unmodified (CC BY-SA 4.0, data only)
├─ app/
│  ├─ index.html, Trunk.toml  # Trunk entry (Tauri runs Trunk from app/)
│  ├─ ipc/                 # vestige-ipc: command names + payload types shared by backend and UI
│  ├─ src-tauri/           # vestige-app: Tauri 2 shell, commands (thin layer over the crates)
│  ├─ ui/                  # vestige-ui: Leptos CSR frontend, built by Trunk (fonts/, images/, styles/)
│  └─ webview2/            # vestige-webview2: WebView2 COM calls (crash reporting, shortcuts). Only crate with unsafe.
├─ assets/                 # vestige-logo-source.png (the logo) + app-icon-1024.png (generated)
├─ docs/                   # threat-model.md, egress.md (generated), scoring.md, providers.md, remediation.md,
│                          # data-sources.md, export-format.md + schema/, development.md, release-checklist.md,
│                          # native-test-checklist.md, known-programs-editing.md, best-practices-editing.md,
│                          # design/ (simple-advanced, simple-mode-v2, ux-review, ui-v3)
├─ xtask/                  # cargo xtask: validate guides, render icons, SBOM, release helpers
└─ .github/workflows/      # ci.yml, release.yml (do not run until the owner allows a push)
```

Design principles:
- `core` is pure and deterministic (input findings → score + report). Easy to unit-test, shared with
  the WASM frontend for types.
- App and CLI are thin shells over the same crates; their shared glue (data folder rules,
  storage, profile, checks, saved results) lives in `vestige-session`. No business logic in Tauri
  commands, the CLI's commands or the UI.
- Plain-language explanations (report summary, "Is this normal?") go through one interface,
  `Explainer` in `vestige-core`. The default and only v1.0 implementation is the templates
  and rules. Keep this boundary clean so an optional local model (LATER item A) can be added
  without a rewrite. No AI in v1.0.
- Future MCP server (NOT in v1): a separate, read-only, opt-in, local-only binary using the official
  `rmcp` crate, exposing only redacted data (no raw emails, passwords, or full profile URLs). Keep
  `core`/`storage` APIs read-friendly so this can be added without refactoring.

## Product rules (v1)

- Inputs: email(s), usernames, the user's own phone numbers (read offline, never sent, not
  scored; 2026-11-28), optional password check.
- Risk score 0–100, **fully explainable**: every finding shows how many points it adds. Weights live
  in code in one place and are documented in `docs/scoring.md` (keep them in sync).
- Report summary built from templates and rules — no cloud AI.
- Remediation guides: one YAML file per platform with both `fr` and `en`, steps like
  "App > Settings > Privacy > Profile visibility", and a `last_verified` date. Validated against a
  JSON schema in CI.
- No scheduled re-scans. No location map.

## Design

Approved by the owner on 2026-11-14: a **neutral near-black** look (no navy or indigo tint in any
background), dark theme by default, matching light theme. Colors were sampled from reference
screenshots kept in `design-reference/` (gitignored, never commit; no third-party text, logos or
branding may be copied, and nothing may imply an affiliation).

| Token (dark) | Value | Use |
|---|---|---|
| `--bg` / `--surface` | `#1d1f20` / `#141414` | app background / cards, sidebar, top bar |
| `--border` / `--border-strong` | `#222222` / `#424242` | card borders / outlined controls |
| `--text` / `--text-2` / `--text-3` | `#ffffff` / `#c9c9c9` / `#9e9da0` | text levels |
| `--accent` / `--accent-text` | `#5165f5` / `#8a9ae9` | filled pill buttons / links, outlined buttons, info borders |
| `--danger` / `--danger-bg` / `--danger-text` | `#8c2a1b` / `#3d120c` / `#da948f` | gauge arc / badges, password tags |
| `--warning` / `--warning-bg` | `#f0c844` / `#382a0f` | "Key exposures" border, data tags |
| `--success-bg` | `#2f5d40` | "Resolved" tab |

- All colors are CSS variables in one block at the top of `app/ui/styles/main.css`, redefined for
  `[data-theme="light"]`. Never hard-code a color elsewhere.
- Font: **Inter 4.1** (variable WOFF2) bundled in `app/ui/fonts/` with its OFL license; never
  loaded from a CDN. Attribution in `THIRD-PARTY-NOTICES.md` and Settings → About.
- Components: circular score gauge (270° arc, thin inner circle, level badge, 0/100 labels),
  report summary card with a faint red corner glow, yellow left-bordered "Key exposures", pill
  buttons (outlined blue text / filled blue), data tags (red for passwords, amber for other data),
  action cards (numbered square, chevron, green "Resolved" tab), filter pills, profile details
  panel (red left border for risks, blue for steps with `App → Profile → Settings → Privacy`
  paths).
- **Design preview** page (sidebar, development builds only) shows every component with fake data.
- Keyboard navigation, visible focus states, labels, WCAG AA contrast in both themes.

Branding (owner, 2026-11-18): the logo is a shield with an eye, fingerprint rings and circuit
lines, in a violet gradient, on a transparent background. Source: `assets/vestige-logo-source.png`.
Generated from it with `cargo xtask render-icon` (written fresh, no metadata kept; commands in
`docs/development.md`): the app icon `assets/app-icon-1024.png` (then `cargo tauri icon`) and the
window mark `app/ui/images/vestige-mark.png`. The mark sits left of the "VESTIGE" wordmark in the
top bar, the consent screen and the storage error screen, and large on the first walkthrough step.
The version with the wordmark drawn in is not used (image artifacts, embedded provenance metadata).
Any new logo file is checked for text, XMP and C2PA metadata before it is committed.

## Quality

- `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` must pass.
- Unit tests for scoring and every parser; HTTP providers tested against fixtures / mock servers
  (never live APIs in CI).
- CI (Windows and Linux runners, actions pinned to commit SHAs; written 2026-11-18): fmt, clippy, tests,
  `cargo audit`, `cargo deny`, `cargo xtask privacy-scan --history`, host allowlist (egress)
  guard, guide schema validation, CycloneDX SBOM, installer silent test on Windows (install,
  check files, uninstall; manual runs and version tags only, zero-cost rule), a "no internet" test.
- Release: GitHub Actions builds a Windows NSIS installer, a Linux `.deb` and AppImage, and
  SHA-256 checksums (draft release only; built like `cargo xtask release`). Unsigned at first
  (SignPath application once the repo is public).
- **Definition of done for every step** (owner, 2026-11-17): tests, clippy, fmt, `cargo deny`
  and `cargo xtask privacy-scan` pass; fr and en complete; `docs/threat-model.md` and
  `docs/egress.md` updated; connections re-measured in a throwaway folder
  (`cargo xtask netcheck`); a short report that says what was not verified.

## Order of work

Done (details in the decisions log): original steps 1–6 (providers, scoring, dashboard, username
check, remediation cards, history/PDF/settings), password generator, `Explainer` boundary, My
connections (reviews 1 and 2), best-practices page, release readiness, Simple/Advanced, UX build,
licence and minimal repo files, CI written, clean-up, pre-push audit and history rewrite, docs
clean-up and the new logo.

**Roadmap** (owner, 2026-11-22; replaces every earlier order). One step at a time, design
first where asked, stop for the owner's review after each; Windows and Linux; fr and en. Each new
module must plug into the layout from step 1 without reshuffling it.

1. [ ] **UI overhaul and future-proof layout**: one layout for Simple and Advanced (same pages,
   names and structure; Simple shows less), "Start here" removed, one Dashboard/Home, email
   asked once, profile in one column, navigation with a slot for every planned module (hidden
   until built), a written design system and one page template. Design:
   `docs/design/ui-v3.md` (approved; built: batch 1, the new Home, batch 3).
2. [ ] **Dashboard checks**, all in one "Check something I received" hub: phone number (fully
   offline, libphonenumber data; country, region, line type and original carrier only,
   honestly labelled), IP and domain/link check (trusted free sources, opt-in, in the Network
   ledger), email header / phishing analyzer (local), local password strength, VirusTotal for
   files and URLs (opt-in, the user's own free key, hash lookup first, never upload unless the
   user asks, clear note that the hash goes to Google).
3. [ ] **Metadata stripper** (images, PDF, Office): show what is hidden, then remove it; all
   local.
4. [ ] **Traffic module** (clean-room, Vestige's own design): connections-only view first
   (which program talks to which server, country, how much data); optional user-installed
   Npcap/libpcap later.
5. [ ] **Pre-release polish**: Sovereignty Score, optional local-only AI helper, final privacy
   pass, installers, native pass on both systems; the "Still open before going public" items
   below. Public only when the owner says so.

Done before this roadmap (2026-11-14 to 2026-11-21, details in the decisions log):
Simple/Advanced, minimal repo files and licence, CI written, clean-up, push readiness, first
private push (2026-11-19; every further push only on the owner's word), CLI, Linux keyring and
clipboard, Simple mode v2 (batches A and B), readability test on every Simple text, My computer
reads nothing until asked.

Ask before big technical decisions.

**v1.1 starts with the metadata stripper** (owner, 2026-11-17). Also after v1.0 (owner,
2026-11-17): opt-in update check (never automatic, signed, listed in the Network ledger; v1.0
ships manual downloads with checksums); JSON import of the user's own data; passphrases (once
word-list licences are checked); SignPath signing application once the repo is public.
**v1.1, also (owner, 2026-11-18):** reading a program's publisher on My connections, together
with digital signature verification (a name in file properties can be faked). It needs either
`unsafe` Win32 calls or a new dependency (pure-Rust PE reader); decide then, ask the owner.

**Later, from the UX review (owner, 2026-11-18; build none of it now):**
- "I know this program" on My connections: remembers a program name only (no path, address,
  port or time), encrypted, per computer, off by default, removable in Settings, included in
  "Delete all my data", never in exports or logs. Trade-off: the saved names reveal which
  software you use (readable by anyone who can open your Vestige data), and a fake program
  with the same name would show as known, so the temporary-folder and imitation checks must
  still win over it.
- Settings split into sections with a page index; action-plan progress on the Dashboard;
  keyboard shortcut help (`?`).

**Later, after v1.0, in this order — build none of it now** (owner's list, 2026-11-16; the
best-practices page and the password generator from this list are built):
1. Optional proxy setting (SOCKS5/HTTP) so users can route Vestige's lookups through Tor or a
   VPN, with a DNS-leak check.
2. Optional encrypted DNS (off by default, never silently falling back to plain DNS).
3. Metadata stripper (local; GPS shown as text only, no map).
4. Canadian rights kit (Law 25 / PIPEDA letters, credit report and fraud guidance), own-domain
   email check (SPF/DKIM/DMARC).
5. The rest of the ideas list: offline password strength estimate, two-step verification
   finder, account deletion finder (JustDeleteMe), email alias advice, phishing header
   explainer, device hygiene checklist, redacted team roll-up export, reproducible build notes
   and signed checksums.

6. **"Check what you received" (v1.1+).** Scope: verify a call, message or file *you received*;
   never investigate other people. Show database dates and honest accuracy limits in the app.
   Verify every licence and terms page before adding a source.
   - Offline: phone number origin (compare the `phonenumber` crate from
     whisperfish/rust-phonenumber, Apache-2.0, with `rlibphonenumber` for licence,
     maintenance, last release date and advisories); IP origin (offline DB-IP Lite, CC BY 4.0;
     IPLocate as alternative; avoid MaxMind); link analysis (local); email header analysis
     (local); file hashing (local SHA-256, never upload a file).
   - Online lookups, **all off by default**, each with a plain-language "what leaves your PC"
     notice and an entry in the Network ledger: Google Safe Browsing (hash prefix),
     MalwareBazaar, CIRCL Hashlookup, URLhaus lists (download, compare locally), and
     VirusTotal with the user's own API key (hash lookup only, never submit a file; warn that
     a link lookup sends the link and that the free tier is non-commercial).

Also later, unordered: password CSV import, MCP server, code signing (SignPath's free plan for
open source only; zero-cost rule).

**Later, added by the owner on 2026-11-18 (build none of it now):**
- Secrets finder (local: keys and passwords left in files), file encryption, redact-before-
  sharing (remove personal details from a file or screenshot before sending it).
- Username site list: refresh and prune plan (WhatsMyName is archived: a maintained fork or own
  list, still CC BY-SA 4.0 in a data-only crate).
- Device check; YARA-X file scanning (local); debloat research for Android and TV.
- From the assistant's suggestions (owner, 2026-11-18): a reminder to check again, shown only
  when Vestige is opened (never a background job); a "what changed" summary since the last
  check; an exposure timeline (text only, no map); a one-page masked family report; an offline
  password-strength check in the generator; a link check for the action plan's official links
  (with the "leaves Vestige" notice); an accessibility pass (larger text, high-contrast theme).

**Still open before going public** (owner, 2026-11-18):
- Native checklist A23 (owner's run). (Linux: verified on 2026-11-20, see the decisions log.)
- Full docs still to write: docs/pia.md and the purity table (CONTRIBUTING, PRINCIPLES, GLOSSARY and the developer quick-start done 2026-11-21, fr/en).
- Linux installers: `.deb` and AppImage (release workflow written, never run); test them in
  the Ubuntu VM before going public.
- Native checklist A26 (Linux keyring and clipboard) in the Ubuntu VM.
- 12 French remediation steps still unverified (re-checked 2026-11-21: no public official French page for Chess.com, Gravatar, MyFitnessPal, Trello; X's page shows a bot check). Re-check when platforms publish French pages.
- ~~Best practices drafts~~ reviewed and published by the owner on 2026-12-11 (Chrome Safety Check removed); no draft left.
- First CI run after the push (fix what fails on both systems).
- SignPath free plan application once the repository is public.
- ~~Docs refresh~~ done 2026-12-06 (README with Download, PRIVACY, SECURITY, threat model,
  native checklist final pass, CLI docs, CHANGELOG, data sources, NOTICE); older measurement
  entries and checklist sections keep the names of their time.
- **Linux window cache, to measure in the final pass** (owner, 2026-12-05): in the Ubuntu VM,
  measure what WebKitGTK keeps on disk for the window (cache, local storage) and whether
  Vestige must clear it like the WebView2 folder on Windows.
- **WebView2 connections, to investigate in the final pass** (owner, 2026-12-02): the runtime's
  own processes (not the page, not Vestige) made 0 to 3 connections per 120 s netcheck run.
  Seen so far: the Office front door (`52.96.0.0/14`, `40.96.0.0/12`; most runs);
  `20.190.128.0/18` (2026-11-21, once); `20.190.0.0/16`, `52.110.0.0/16` and `52.96.0.0/12`
  (2026-11-30, 3 in one run). Find which WebView2 service makes each one and whether a
  documented setting stops it; details in `docs/threat-model.md`.
  Investigated 2026-12-06: made by the main WebView2 process (not its network process), with
  no Office or account-broker module loaded; Microsoft documents no setting for it; tracking
  prevention off tried (1, 0, 0 against 1, 0, 1 connections in three runs each) and not kept.
  Open: what it sends (would need a TLS-intercepting proxy).

**Linux VM session** (owner, 2026-12-05): everything that needs the Ubuntu VM, done in one
sitting at the end. Throwaway data folder only (`VESTIGE_DATA_DIR`), fake data only.
1. `cargo run -p vestige-connections --example sock_diag_probe`: does `sock_diag` give byte
   counters for the user's own TCP connections without root, and do they move (counts only).
   Write the result in `docs/design/traffic.md` section 1.1, then remove "not yet confirmed on
   a real Linux machine" from the Traffic texts and docs if it worked.
2. Traffic checks: native checklist A32 (Start/Stop, Watching, bytes per program, computer
   total, firewall tab with ufw / firewalld / nftables as installed, CPU while watching) and
   A34 (the Dashboard, Get more detail with the libpcap commands).
3. Native checklist A26 (Linux keyring and clipboard).
4. Native checklist A30 (phone numbers) and A31 (Clean a file: HEIC in Linux viewers too).
5. The window cache measurement above (what WebKitGTK keeps on disk).
6. `cargo xtask ci` in the VM, then the `.deb` and AppImage install test (see above).
7. Native checklist A33 (packet capture with the system's libpcap: capture rights, names,
   library unloaded at Stop).

- **"My PC" family (later, not v1.0):** read-only "My PC" pages next to My connections: listening
  ports, startup programs and scheduled tasks, a firewall rules viewer, Wi-Fi basics. Show only;
  never change a setting.
- **Phone manual note (later):** a manual note for a phone number in the profile (never looked
  up), together with the offline phone-number origin idea (`rust-phonenumber`, see "Check what
  you received").

**Keep in mind (owner, 2026-11-17) — build none of it in v1.0:**

- **A. Optional local AI "brain" (v1.2+).** Off by default. Vestige ships no model and never
  downloads one. It talks only to a runtime already on this PC (Ollama, llama.cpp) over
  loopback or a local socket. Every non-loopback address is refused: there is no remote-URL
  option at all, and this is enforced in the egress allowlist with a test. The model only
  explains: no tools, no actions, no effect on scores, plans or any decision. It receives
  redacted data only (masked emails, no passwords, no raw usernames), because scan data, host
  names and email headers can carry prompt injection. Every output is labelled
  "AI-generated, may be wrong" / « Généré par IA, peut être inexact ». What is sent is shown
  in a local log. Docs say the local runtime itself may connect out and that this is outside
  Vestige's control. Check the licence of any model we mention. It plugs in behind the
  `Explainer` boundary (see Architecture); the templates stay the default.
- **B. Sovereignty indicator (v1.1+, Advanced section).** Measured relative to the user's own
  chosen country, never as a verdict.
  - The user picks a "home country" (any country) in Advanced settings, and optionally other
    trusted countries or a group (e.g. "France + EU"). Stored locally only. **Never** detected
    from the IP address or location.
  - It shows how "home" the user's digital footprint is, in separate layers, each with its
    coverage ("placed 41 of 52"):
    1. Connections: share going to servers in the home or trusted countries (DB-IP country
       from My connections; keep that data reusable).
    2. Apps: share of the programs on this PC whose publisher is based in the home or trusted
       countries. Investigate a sourced approach first: the publisher in each program's
       digital signature, read offline (may be unavailable without admin; the certificate's
       country is not always where the company is based). Fallback: a reviewed list with
       sources. Unknown stays unknown.
    3. Possibly later: services from profile and breach data, with a sourced list of
       operator countries.
  - Method written in `docs/`: private addresses excluded; "unknown" is never counted as
    foreign; every number links to the connections or programs behind it.
  - Country level only, no regions: "Canada" is possible, "Quebec" alone is not. The UI says so.
  - Honest limits in the app: hosting country and publisher country are approximate, and are
    not ownership or control (CDNs, foreign-owned servers located at home).
  - Never a verdict, never a legal claim, no scare scoring; no country is treated as bad. It
    only measures closeness to the user's chosen home.
- **C. "Canada and Quebec" section of the best-practices page.** Official
  sources first (Canadian Centre for Cyber Security, Canadian Anti-Fraud Centre, CAI Québec,
  OPC). A Quebec sovereignty project or company (Données Souveraines Québec, Fleurdelix,
  Oriso, ...) is listed only after checking what it is, its licence, its maintenance, a source
  URL and a `last_verified` date. Nothing unverified is listed.
- **D. Self-hosting and open alternatives (v1.1+).** Text-only guide cards (file sync, office
  suite, video calls, YunoHost, Nextcloud), each with selection criteria, a source and a
  `last_verified` date. No affiliate links or sponsors. Suggested only when Vestige has a real
  finding that relates to them.
- **E. Already listed above:** metadata stripper, "Check what you received" local tools,
  optional online lookups (VirusTotal etc.), Canadian rights kit, passphrases, proxy/Tor
  setting, optional encrypted DNS, optional packet-capture add-on, device check, business
  tab, optional MCP server.

## To-do (cross-step, do not drop)

- [x] **Attribution and licensing notice** (README added 2026-11-18): done in the app (next to results, Settings → Data
      sources) on 2026-11-14; **still to add to the README** (docs step). Original item: README *and* app (dashboard next to
      breach results, plus the About page), in fr-CA and en-CA:
  - "Breach data: XposedOrNot" with a link, wherever XposedOrNot results are shown (their
    terms require attribution). Same for HIBP when the user's key is used.
  - Vestige is free for personal use.
  - XposedOrNot's terms require a licence from them for commercial use of their data.
  - The breach provider can be swapped (own HIBP key, or a new provider via the `Provider`
    trait, see `docs/providers.md`).
  - Wording note: the *code* is Apache-2.0 (commercial use of the code is allowed); the
    commercial restriction applies to XposedOrNot's *data*. Phrase it so the two don't conflict.
- [x] README: add the WhatsMyName attribution (CC BY-SA 4.0, unmodified, separate crate) next to
      the XposedOrNot one.
- [ ] Later (not now): optional, user-triggered "update site list". WhatsMyName is archived, so
      it would need a maintained fork; any changed list must stay CC BY-SA 4.0 in a data-only crate.
- [ ] Before the first release: install-test the NSIS installer. Done by the CI job
      `installer` (`cargo xtask installer-test`: silent install, file check, silent uninstall),
      which runs on manual runs and version tags only; it has never run yet.
- [ ] **Every step:** re-measure the release build's outbound connections, WebView2 child
      processes included (`cargo xtask netcheck`), and update `docs/threat-model.md`.
- [x] `cargo audit` follow-up (closed 2026-11-18: in Cargo.lock only as serde_with's optional dependency, never compiled; ignored with that reason in `.cargo/audit.toml`): RUSTSEC-2026-0543 (`chrono` unmaintained, warning only, no fix
      available). Seen 2026-11-17; `chrono` is an old entry in `Cargo.lock` that `cargo tree`
      does not reach from any Vestige crate. Find out why it stays in the lock file and drop it
      if possible; add it to `deny.toml` ignores only with a reason.
- [ ] Re-check remediation cards against their sources from time to time (menus change); update
      `last_verified`. Unverified French steps: re-check when platforms publish French pages.

## Decisions log

| Date | Decision |
|---|---|
| 2026-11-14 | Styling in plain CSS with design tokens (no Node toolchain). |
| 2026-11-14 | i18n via `fluent-bundle` in a shared `vestige-i18n` crate (used by app, CLI, report text). |
| 2026-11-14 | DB key: random 256-bit key generated on first run, stored in OS keychain. |
| 2026-11-14 | License: dual `MIT OR Apache-2.0` (LICENSE-MIT + LICENSE-APACHE, holder "The Vestige contributors"). Replaced on 2026-11-18, see below. |
| 2026-11-14 | SQLCipher via `rusqlite` `bundled-sqlcipher-vendored-openssl`. Strawberry Perl is a build-time-only dependency on Windows (approved). |
| 2026-11-14 | Default git branch: `main`. No remote configured until the owner allows a push. |
| 2026-11-14 | Toolchain pinned in `rust-toolchain.toml` (1.100.0, edition 2024). Bump deliberately. |
| 2026-11-14 | HTTP: `reqwest` 0.13 with rustls + OS certificate store; HTTPS-only, no redirects, 4 MiB body cap, errors stripped of URLs. |
| 2026-11-14 | XposedOrNot via `GET /v1/breach-analytics?email=` (details in one call). We cap at 1 req/s and 20 req/h (their free limits: 2/s, 25/h, 100/day). Their terms require attribution wherever results are shown. |
| 2026-11-14 | Email lookups: cached 24 h under HMAC-SHA256 keys (no raw email in cache). HIBP first when the user has a key, then XposedOrNot. |
| 2026-11-14 | Password checks: Pwned Passwords only (5-char SHA-1 prefix + `Add-Padding`), never cached. XON's password API rejected: it sends a 10-char Keccak prefix (weaker anonymity). |
| 2026-11-14 | CI actions pinned to major tags for now; pin to commit SHAs before the repo goes public (done 2026-11-18: every action pinned to a full commit SHA). Release workflow only creates a **draft** release. |
| 2026-11-14 | Cache HMAC key persisted in the OS keychain (`vestige-storage::secrets`, Windows Credential Manager via `keyring-core` + `windows-native-keyring-store`). macOS/Linux stores added with those ports; until then `SecretError::Unsupported`. |
| 2026-11-14 | Scoring: integer hundredths (no floats); per-factor rank-based diminishing returns + factor caps + hard cap 100; whole-point breakdown by largest remainder. All weights in `ScoringWeights::DEFAULT` (versioned). Score depends only on scan results + scan date (never on action-plan state). |
| 2026-11-14 | `docs/scoring.md` weights tables and worked examples are generated from code and checked by tests (`crates/core/tests/scoring_docs.rs`, `crates/i18n/tests/translations.rs`). |
| 2026-11-14 | fr-CA typography: non-breaking space before `:` only, typographic apostrophes, `52 373 976` digit grouping, `5,25` decimals (tested). |
| 2026-11-14 | Scoring weights **v2** approved by the owner: sensitive personal data raised to 14 (top tier); common leaked password stays 30. |
| 2026-11-14 | Unverified breaches: one rule, `unverified_percent` = 50. Every item backed only by unverified breaches counts at half (per-breach items in breach count and recency; data kinds no verified breach confirms). Always shown, labelled "unverified" / « non vérifiée ». A breach is verified if any provider says so. |
| 2026-11-14 | Stable lines only: Tauri 2.12, Leptos 0.8 (crates.io lists Tauri 3 alpha / Leptos 0.9 rc; not used). |
| 2026-11-14 | App identifier `ca.vestige.desktop` (decides the data folder; change only before the first public release). Data in `%LOCALAPPDATA%` (not roaming). |
| 2026-11-14 | DB: `vestige.db`, SQLCipher raw 256-bit key in Credential Manager (`database-key.Vestige`), `secure_delete` on, schema via `user_version`. A missing key never triggers a silent new key while the DB exists. |
| 2026-11-14 | Trunk runs offline with a locally built `wasm-bindgen-cli` pinned to the `wasm-bindgen` version in `app/ui/Cargo.toml` (=0.2.130); no tool downloads. No wasm-opt for now. |
| 2026-11-14 | Strict CSP (`script-src 'self' 'wasm-unsafe-eval'`, `style-src 'self'`, IPC only); no inline styles in the UI. |
| 2026-11-14 | UI opened in a plain browser uses an in-memory stand-in backend (banner shown, nothing saved, no lookups) for layout work and screenshots. |
| 2026-11-14 | Placeholder app icon until the branding pass (replaced on 2026-11-18 by the owner's logo, see Design). Icon pipeline: `cargo xtask render-icon` then `cargo tauri icon`. |
| 2026-11-14 | cargo-deny: MPL-2.0 and CC0-1.0 allowed (Tauri/Leptos deps); "blessing" + WTFPL allowed only for `sqlcipher-src`. Ignored advisories (compile-time proc macros, no runtime code): RUSTSEC-2024-0436 `paste` (Leptos), RUSTSEC-2024-0370 `proc-macro-error` (gtk-rs, Linux). `cargo audit` also warns about `glib` (unsound, Linux GTK backend only). |
| 2026-11-14 | UI restyled to the owner-approved neutral near-black theme (see Design). Inter 4.1 bundled locally (OFL). Reference screenshots live only in gitignored `design-reference/`. |
| 2026-11-14 | Storage: exclusive OS lock (`vestige.lock`) so only one instance uses the data folder; a new DB key is read back from the keychain before use; an empty DB file without a key starts over. Cause of the observed DB/key mismatch not proven; most likely two instances creating a key at the same time. |
| 2026-11-14 | Storage error screen offers "Start fresh" (only for unreadable data: missing or wrong key), behind a required confirmation checkbox; deletes the DB files and the DB key, then shows the first-run screens. |
| 2026-11-14 | Browser-preview URL shortcuts (ignored inside Tauri): `#skip-intro`, `#light`, `#fr`/`#en`, `#page=settings|plan|profiles|history|design`, `#storage=wrong-key|key-missing|in-use|...`. |
| 2026-11-14 | Step 3b scan pipeline: `vestige-providers::scan::run_scan` (shared with the future CLI) runs every email through `EmailBreachService::scan_lookup` (live first; on offline / rate limit / provider down, falls back to the saved result of any age and says why) and the optional password through Pwned Passwords; `vestige-core::scan::ScanResult` holds masked emails only. |
| 2026-11-14 | Report summary: rules in `vestige-core::report::summarize` (counts, password line, most recent breach, risks, top 4 key exposures by points), templates in `vestige-i18n` (`summary.rs` + FTL). No AI. |
| 2026-11-14 | Provider cache persisted in the encrypted DB (`provider_cache`, HMAC keys, 24 h freshness, any-age fallback). Scans saved in `scans` (JSON, masked emails). Schema v2. |
| 2026-11-14 | "New scan" always tries live (per-host limits: XposedOrNot 1/s and 20/h). Rate limit without a retry hint: retry time = scan time + 1 h. Scanning requires accepted consent; overlapping scans are refused. |
| 2026-11-14 | Password: masked input, sent over in-process IPC only, wrapped in `SecretString` at once, `ScanRequest` zeroizes on drop and redacts `Debug`; never saved or logged. Only its 5-char SHA-1 prefix leaves the computer. |
| 2026-11-14 | Demo mode (Settings) shows `scan::demo_result()` (the "Typical" worked example, fake data) and never touches real results or the network. Offline mode is a persisted setting; no lookups at all. |
| 2026-11-14 | `VESTIGE_LOG=debug|info|warn` overrides the log level (no personal data in logs). |
| 2026-11-14 | The summary never calls an address clean when its lookup returned nothing (rate limit or provider down, no saved result): it says the summary is incomplete (`ReportSummary::unchecked_emails`). Attribution lists breach data first, then the password check. |
| 2026-11-14 | Release builds: Trunk without `wasm-opt` (`data-wasm-opt="0"` in `app/index.html`); the UI's wasm is not stripped (`[profile.release.package.vestige-ui] strip = false`) so wasm-bindgen can read its `target_features` section. |
| 2026-11-14 | WebView2 hardened with `additionalBrowserArgs` (Tauri's default `--disable-features` list kept, plus `--disable-background-networking --disable-component-update --disable-domain-reliability --no-proxy-server --no-pings --disable-sync --disable-crash-reporter --metrics-recording-only`; test-guarded). Measured: removes edge.microsoft.com, config.edge.skype.com, NEL and WPAD; one WebView2 connection to Microsoft's Outlook/Office 365 front door remains and is documented in `docs/threat-model.md` (owner approved). |
| 2026-11-14 | NSIS tooling downloaded once with the owner's approval: `nsis-3.13.zip` (tauri-apps/binary-releases) and `nsis_tauri_utils.dll` v0.5.3 (tauri-apps/nsis-tauri-utils), verified against Tauri's SHA-1 constants and GitHub's SHA-256 digests, unpacked to `%LOCALAPPDATA%\tauri\NSIS`. |
| 2026-11-14 | WhatsMyName: final dataset pinned (commit `abcb19d`, SHA-256 checked by a test) in the data-only crate `vestige-wmn-data` (license `CC-BY-SA-4.0`, cargo-deny exception for that crate only). Used entries: GET only, no extra headers (dataset `User-Agent` ignored, never spoofed), HTTPS only, no CAPTCHA/Anubis/DDoS-Guard walls, not `valid: false`: 653 of 691. |
| 2026-11-14 | Username check model (owner's choice): separate "Check usernames" button on the Profiles page; New scan stays emails + password. Each result combines the latest breach check and the latest username check (each with its own date); entries removed from the profile are dropped via opaque HMAC references (`CacheKeyer::subject_ref`). |
| 2026-11-14 | Username check politeness: 6 concurrent, 2 s and 60/h per host, 10 s timeout, no retries, 2 MiB cap, no redirects, Cancel aborts in-flight requests, offline stops it. Progress is polled by the UI (counts only). One check of either kind at a time. |
| 2026-11-14 | Results: found / not found / uncertain (blocked, rate limited, unreachable, unexpected, ambiguous). Only confirmed results score; uncertain never shown as found or clean; summary says when a check is incomplete or when emails were never checked. One-time notice ("each site will see a request for this username") with required checkbox, versioned (`USERNAME_NOTICE_VERSION`). |
| 2026-11-14 | Scoring weights **v3**: v2 values plus live public profiles (2 / 6 sensitive, cap 15). Sensitive categories proposed: dating, adult (`xx NSFW xx`), health, political (pending owner review). Typical example now has 3 profiles (score 90). |
| 2026-11-15 | Sensitive categories approved by the owner (dating, adult, health, political). Religion: no such category or site in the dataset; finance: mixed (tipping, payment profiles, trading), not added. |
| 2026-11-15 | Privacy rule: stay on WebView2 (stable Tauri 2); measure outbound connections of the release build after every step (`cargo xtask netcheck`, safe crates `sysinfo` =0.40.1 and `netstat2` =0.11.2, xtask-only, Windows-only); runtime allowlist in `PoliteClient` (`Egress`: lookup client = api.xposedornot.com + api.pwnedpasswords.com; username client = dataset hosts; HIBP API off the list until the owner approves an own-key option); CI guard `xtask/tests/egress_guard.rs`. |
| 2026-11-15 | Step 5: remediation cards are YAML in `crates/remediation/guides/`, parsed with `serde-saphyr` =2.0.0, embedded at build time (build.rs), schema-checked in CI with `boon` =0.6.1 (xtask dev-dependency). Paths copied from official help pages, per language; no French label is translated by us (unverified French steps show the English labels). 15 platforms chosen from XposedOrNot's catalog x WhatsMyName, approved by the owner. |
| 2026-11-15 | Action plan rules in `vestige_core::plan` (password always #1; steps only from real findings; stable keys). Resolved marks in `plan_resolved` (schema v3), never used for the score; demo-mode marks in memory only. |
| 2026-11-15 | Checkup fixes (the checkup document was removed on 2026-11-18 as outdated; its fixes are listed here): hosts are masked in HTTP logs (`Egress::log_label`; `crates/providers/tests/log_privacy.rs` captures a username check's logs); the Profiles panel shows a verified card or generic advice, never a guessed menu path; removing an email deletes its saved lookup and rebuilds the latest result without it; no fixed fallback cache key (lookups refused if no random key can be made); one consent-version check everywhere; failed saves and loads show a banner. |
| 2026-11-15 | Scope reworded (owner): still no bulk, batch or multi-target lookups of people, ever. Allowed later: one own-domain email security check with an ownership checkbox, and a team roll-up from redacted summaries each person exports themselves. Nothing built for business mode. HIBP own-key option postponed to v1.5. |
| 2026-11-15 | Retention (proposed with the checkup fixes, wired in step 6): saved lookups are deleted 30 days after they were fetched (fresh for 24 h, fallback up to 30 days); history entries are deleted after 24 months; the latest full result stays until replaced or deleted. |
| 2026-11-15 | Step 6 storage (schema v4): one `latest_result` row (the only place with profile addresses) plus `history` (one reduced entry per check: score, level, date, breach ids, site names, counts; never an address, username, profile address or password detail). Old per-scan full results are converted to history entries at first start, then dropped. Retention wired: history 24 months, saved lookups 30 days, applied at start and after each check. |
| 2026-11-15 | PDF export: new crate `vestige-report` using `krilla` =0.8.2 (MIT OR Apache-2.0, no default features), `woff2-patched` =0.4.0 (Apache-2.0, decodes the bundled Inter WOFF2: one font file for window and PDF) and `skrifa` (MIT OR Apache-2.0) for glyph mapping and widths. `rustybuzz` and `ttf-parser` were rejected (RustSec "unmaintained"), so text is placed one glyph per character (no kerning). Written to the Downloads folder, never overwriting; emails masked and profile addresses left out unless the user ticks a box; warning in the UI and in the file. No save dialog (no extra Tauri plugin). |
| 2026-11-15 | "Delete all my data": closes the DB, deletes its files and every keychain secret, writes a marker so the next start deletes `EBWebView` before the window exists (WebView2 locks it while running), then opens a new empty DB and shows the first-run screens. Refused while a check runs. |
| 2026-11-16 | Owner's decisions: keep Tauri 2 + Leptos and harden WebView2 (alternatives only in a scratch branch; findings would go in `docs/webview-evaluation.md`, not written yet, see Open questions); the shared WebView2 runtime is not blocked in the firewall (other apps rely on it); never claim "no Microsoft". |
| 2026-11-16 | Throwaway-data rule after a measurement migrated the real database: three data modes in `datadir.rs` (real / dev build / `VESTIGE_DATA_DIR` throwaway with in-memory keys, fail closed), `xtask/src/sandbox.rs` (`netcheck`, `demo`), before/after check of the real folder, guard tests. The window shows a banner when it is not on real data. |
| 2026-11-16 | Window hardening: built in code (`window.rs`, config `create: false`): InPrivate, explicit data folder, navigation allowlist, new windows / downloads / all permission requests denied, autofill and password saving off, `Permissions-Policy` + `nosniff` + COOP headers, CSP without frames/workers/media, capability with **no** Tauri permission, `removeUnusedCommands`. WebView2 folder deleted at exit and at every start. |
| 2026-11-16 | `app/webview2` (`vestige-webview2`): the only crate allowed `unsafe` (about 4 small COM blocks, each with a SAFETY comment, guarded by a test). Creates the WebView2 environment itself to turn on custom crash reporting (Tauri/wry do not expose it) and turns browser accelerator keys off in release builds. Direct deps `webview2-com` 0.39 / `windows` 0.62 / `windows-core` 0.62 = the versions Tauri already uses. Made during the hardening; **pending the owner's review**. (Note: approved by the owner the same day, see the 2026-11-16 "Owner's decisions after the hardening review" row; kept as history.) |
| 2026-11-16 | The window never gets a full email address back: `Profile` carries masked addresses + row ids; removal by id. Usernames and public profile addresses stay in full (public, and needed to recognise them). The password field is not bound to UI state (read once from the DOM, emptied). |
| 2026-11-16 | Links are still never opened by Vestige (text to copy); the opener and shell plugins stay forbidden by the egress guard. Opening links in the user's browser after a click would need the owner's approval (new dependency). |
| 2026-11-16 | One-time notice on Windows about WebView2 diagnostic data, with the optional "required only" tip (`WEBVIEW_NOTICE_VERSION`, setting `notice.webview`). French menu names not checked on a French Windows. |
| 2026-11-16 | Microsoft documents browser flags as development aids that may change; only `no-proxy-server` and `msSmartScreenProtection` are in its docs. Existing flags kept (measured, harmless); no new flag added. |
| 2026-11-16 | Owner's decisions after the hardening review: keep the `unsafe` in `app/webview2` (four small commented blocks, guarded by a test, to be listed in the README purity table); links stay text, no opener plugin; masked emails are numbered ("Email 1 (j•••@e•••.com)") in the profile, the notices and the PDF; the French Windows menu names in the WebView2 notice are marked unverified. |
| 2026-11-16 | Privacy audit fixes: host names removed from network error text (a username can be in the host); SQLite `temp_store = MEMORY`; the window gets the exported PDF's file name, not its path; window-supplied text is logged only after validation. Profile capped at 10 addresses and 10 usernames (`MAX_PROFILE_*`, error `ProfileFull`); "resolved" marks only for steps of the current plan. |
| 2026-11-16 | Flow tests (`app/src-tauri/src/flow_tests.rs`): the real commands on Tauri's mock runtime, a throwaway folder and a local mock server (first run, scan, username check, plan, history, PDF, offline, provider down, rate limit, removal, delete all, caps). `AppState::open_wired` + `Wiring` exist for them; production always uses `Wiring::production()`. Development builds embed the Windows common-controls manifest through the linker (`build.rs`) so test programs can start; release builds are unchanged. |
| 2026-11-16 | Username in DNS (owner): the 21 sites that put the username in the host name are **skipped by default** (632 sites checked); opt-in switch in Settings with a fr/en warning (DNS resolver and network see the username). Two lists and two clients: the default client's allowlist has no subdomain rule. Vestige uses the system DNS, no built-in encrypted DNS; docs say a VPN with its own DNS gives the most privacy. Setting `check.username_host_sites`. |
| 2026-11-16 | Owner: no fifth `unsafe` call to turn off Windows Error Reporting (limit documented); no random delay between email lookups (linkability documented; hiding the IP address needs a VPN or Tor). |
| 2026-11-16 | Order of the next parts (owner), one at a time with a review after each: 1. skip-sites default; 2. Network Ledger page (host, time, purpose, data class sent, bytes; session-only by default; `docs/egress.md` generated from the allowlist, CI fails on drift); 3. README en/fr and repo files (privacy architecture and measured results first, purity table with the unsafe blocks, skills map, demo screenshots, SECURITY, CONTRIBUTING, PRINCIPLES, PRIVACY, DATA_SOURCES, licences and attributions); 4. CI on Windows and Linux with actions pinned to commit SHAs; 5. private push only when the owner says so; 6. CLI crate, masked output by default. |
| 2026-11-16 | Network ledger (part 2): recorded inside `PoliteClient` (every `get` declares a `Purpose`; one purpose = one kind of personal data), kept in memory only (`vestige_providers::ledger::Ledger`, 10,000 entries, cleared by "Clear the list", "Delete all my data" and closing). Entries hold host label, time, purpose, approximate bytes sent, bytes received, status: no address, username, path or query. Page lists the allowlist too, opt-in sites with their state, and says WebView2 is outside the ledger. No persistence option. |
| 2026-11-16 | `docs/egress.md` is generated from the allowlists; `crates/providers/tests/egress_doc.rs` fails on drift. Regenerate only after the owner approves a host change: `VESTIGE_WRITE_DOCS=1 cargo test -p vestige-providers --test egress_doc`. |
| 2026-11-17 | Owner: Vestige should be almost complete before the first push. The repo stays private until the owner says so; the README and docs come **last** so every claim matches the final app. "My connections" direction: option C starting with A (live list of program → server with country and network owner from an offline database, plain-language fr/en, "Is this normal?" summary first, "Advanced" toggle). **No packet capture and no Npcap in v1.0** (licence forbids redistribution, adds a driver); capture stays an optional add-on in LATER. Any new dependency or language needs the owner's approval first. |
| 2026-11-17 | v1.0 scope approved (owner): native test fixes; password generator (random characters only); My connections + minimal Wi-Fi card (two reviews: list and summary, then DB-IP country and network owner); best-practices page. Then README and repo files, CI, CLI, final native pass. v1.1: local "Check what you received", metadata stripper, Canadian rights kit, passphrases. v1.2: online lookups, one at a time, off by default. |
| 2026-11-17 | Approved: `maxminddb` (read from bytes, never `open_mmap`), `windows` crate WinRT/IP Helper features. Prefer the `windows` crate directly over shipping `netstat2`/`sysinfo` if that avoids a dependency (say why otherwise). DB-IP Lite may be bundled after reading its terms of service; attribution shown; country is approximate, never proof, and the app says so. |
| 2026-11-17 | Wi-Fi card: protection type, encryption, signal bars only. **Never** read or show the network name, BSSID or channel; **never** request location. My connections: live snapshot only; never saved to disk, history, PDF or logs; no reverse DNS, no network lookups; demo mode and screenshots use fake connection data only. |
| 2026-11-17 | Repository privacy (owner, blocking before any push): no personal or machine detail in any tracked file, any commit of any branch, or any build output (user name, PC name, absolute user paths, IP/MAC, Wi-Fi names, emails, real results, keys). Measurement entries in docs may name the remote service, never the owner's machine, hardware, Windows build or network. Guard: personal-data scan as pre-push hook and in CI; release builds remap paths. |
| 2026-11-17 | Owner: git history rewritten into **one fresh first commit** from the clean state (older commits held machine details and exact server addresses). Full old history (all branches, spike included) saved first as a git bundle outside the repository (location not recorded here); then reflog expired and objects garbage-collected. Commit identity: author and committer `infamous404` with the GitHub noreply address (set in the repo's local git config; the privacy scan ignores exactly that public handle). `spike/my-connections` deleted; its findings were kept in `docs/design/my-connections.md` with fake examples only (removed 2026-11-18 as outdated). |
| 2026-11-17 | Owner: native checklist has no VM/installer part; the installer test goes into CI (Windows runner: silent install, check the files, uninstall), plus a "no internet" test. Docker and WSL2 may be used to build and test the Linux version **only after asking the owner each time**: throwaway data only, never mount the home or real data folders, no network beyond package downloads, report what was run. Local AI and the Sovereignty indicator are LATER (items A and B), not v1.0. |
| 2026-11-17 | v1.0 order (owner), review after each: 1. password generator (now, while the owner tests); 2. My connections review 1 (list, "Is this normal?", Advanced toggle, written reviewed list of known programs, no guessing), only after the native checklist results; 3. review 2 (DB-IP Lite country and network owner after reading DB-IP's terms, attribution, "approximate, never proof", database bundled per release, no in-app download, neutral "Where does it go?" summary by country and network operator, never saved, country data reusable by the later indicator); 4. best-practices page with a "Canada and Quebec" section; 5. README en/fr and repo files; 6. CLI, masked by default; 7. CI on Windows and Linux (build, tests, clippy, deny, audit, privacy-scan, allowlist guard, installer silent test, checksums, actions pinned to SHAs); 8. final native pass and privacy scan; 9. private push, then public, only on the owner's word. |
| 2026-11-17 | Architecture: one `Explainer` interface for plain-language explanations; templates and rules are the default; no AI in v1.0. |
| 2026-11-17 | Explainer built: `vestige_core::explain::{Explainer, Subject}`; `impl Explainer for I18n` is the only implementation; the dashboard, the PDF and the tests go through it (the template methods are crate-private). |
| 2026-11-17 | Password generator (v1.0 step 1): rules in `vestige_core::generator` (alphabet, unbiased pick, exact entropy with inclusion-exclusion for "one of each", strength levels <64 / 64–79 / 80–127 / 128+ bits); random bytes from `getrandom` in the backend (`generate_password`); symbols `!#$%&*+-.:=?@^_~`; length 8–128, default 20; only options saved (`generator.options`). Page clears the password on leave, regenerate or after 5 min. Copy through the backend: WinRT clipboard via the `windows` crate (features `ApplicationModel_DataTransfer`, `Foundation`; same 0.62 already in the tree, no new crate in Cargo.lock), history and cloud sync excluded, private marker, cleared after 30 s and at exit only if still Vestige's copy; the copy command accepts only generator-shaped text. Password text not selectable on the page (copy button only). |
| 2026-11-17 | Owner: the clipboard ownership check stays the private marker format (`Contains` reads only the list of formats, never data); no fifth `unsafe` block for `GetClipboardSequenceNumber`. Documented in `docs/threat-model.md`; "transfers no data" is on native checklist A15. Generator and Explainer approved. |
| 2026-11-17 | Owner: cross-platform rule (Windows and Linux for every core feature before v1.0, one platform interface per feature, Windows-only `unsafe` stays in `app/webview2`); "v1.0 core to finish" list (8 steps, see Order of work) replaces earlier orders; v1.1 starts with the metadata stripper; added to after-v1.0: opt-in update check, JSON import, passphrases, SignPath application. |
| 2026-11-17 | My connections review 1: rules in `vestige_core::connections` (reach of an address, grouping per program, tags Known / System / Take a look / Unidentified, folder check against the list, overview counts, demo snapshot with documentation addresses); platform crate `vestige-connections` (one `snapshot()`; Windows via `netstat2` =0.11.2 + `sysinfo` =0.40.1 as approved, because the `windows` crate exposes IP Helper only as `unsafe` functions; Linux via `/proc/net` with std only); reviewed list `crates/connections/known-programs.yaml` (14 entries, each with an official source and `last_verified`, validated by tests); "Is this normal?" through `Explainer` (`Subject::Connections`); command `connections_snapshot` (async, demo mode, nothing saved or logged); page with Advanced toggle; home folder masked in paths. UDP ports in the OS temporary range are not counted as listening. |
| 2026-11-17 | Owner (after review 1 accepted): Linux Rust target added to the toolchain (type-check only; `vestige-connections` passes clippy for Linux); "My PC" family defined under Later; phone manual note moved to Later; docs fixed (no `crates/cli/` until step 6, `keyring-core`, Linux data folder and Secret Service rule, Quality CI/Release lines). Windows "System" (PID 4): no Microsoft page documents it, so it stays "take a look" with a calm file-sharing note. Linux clipboard (`arboard`) and Secret Service store: ask the owner with licence and maintenance details when those steps come. Native checklist A16 passed. |
| 2026-11-17 | My connections review 2: DB-IP Lite country and ASN (November 2026) downloaded once as a developer step and bundled unmodified in the data-only crate `vestige-dbip-data` (CC-BY-4.0, own cargo-deny exception; MD5/SHA-1 match DB-IP's pages, our SHA-256 pinned by a test; source, date and terms in `docs/data-sources.md`); read with `maxminddb` =0.33.0 (no default features, `from_source` on bytes, never `open_mmap`; brings `ipnetwork`); internet addresses only. "Where does it go?" (`Destinations`: by country, by network operator, placed/total; neutral; reusable by the sovereignty indicator) through the `Explainer`. Wi-Fi card: Windows via WinRT (`windows` features `Networking_Connectivity`, `Foundation`; all calls safe, no `unsafe`), Linux signal only; never the network name. DB-IP and GeoNames attribution on the page and in Settings. History fold of 2026-11-17 (owner): fix commit folded into the review 1 commit, backup bundle kept outside the repo, reflog expired and objects collected. Scans and measurements run directly. |
| 2026-11-17 | Best-practices page (v1.0 step 3): entries in the owner-editable data file `crates/practices/best-practices.yaml` (model and rules in `vestige_core::practices`, loader in `vestige-practices`, check with `cargo xtask check-practices` and tests; guide in `docs/best-practices-editing.md`). 12 starter entries, each re-read on its official page and licence file on 2026-11-17. No Quebec projects, no O&O ShutUp10++. **Links now open on click (owner, 2026-11-17; replaces "links stay text")**: two clicks with a "this leaves Vestige" notice; the window sends an entry id only; the backend checks the link and starts the system opener (`explorer.exe` / `xdg-open`) with one argument, no shell, no plugin, no new dependency; the only place that starts a program (guard test). |
| 2026-11-18 | Release readiness (v1.0 step 4): stable finding IDs (`vestige_core::findings`: `password`, `data/<kind>`, `breach/<id>`, `recent/<id>`, `profile/<site>`; fixed names, never derived from type names) and confidence (`confirmed` / `unverified`); JSON export `vestige-export` v1 (`vestige_report::json`, Settings → Export as JSON, Downloads, never overwrites; emails and usernames always masked, profile addresses only with full details; schema `docs/schema/vestige-export-v1.schema.json` validated by tests with `boon`; doc `docs/export-format.md`); "Your top 3 actions" on the dashboard; language rules test (banned fr terms in messages and data files, missing and orphan keys, pseudo-locale) and `#pseudo` preview shortcut; 15 unused messages removed; `CHANGELOG.md`; `docs/release-checklist.md` (incl. DB-IP refresh and SHA-256 pin); release workflow builds with `cargo xtask release` and adds an SBOM of the whole workspace and a build-provenance attestation (guard test). cargo-auditable pending the owner. |
| 2026-11-18 | Owner accepted step 4; A17 and A18 passed natively (Wi-Fi item reopened). **cargo-auditable** (0.7.7, rust-secure-code, MIT OR Apache-2.0) approved for CI release builds only, after a test build through Tauri worked: `cargo xtask release --auditable` makes xtask Tauri's `--runner`, which hands the build to `cargo auditable build`; the embedded list holds crate names, versions and "crates.io"/"local" only, no paths (checked); `cargo audit bin` reads it. **cargo-cyclonedx** (0.5.10, CycloneDX project, Apache-2.0) approved as a local dev tool: `cargo xtask sbom` collects the SBOMs in `target/sbom/`, replaces the repository path (it named the user) with `/vestige`, checks them and privacy-scans them; the release workflow uses the same command. Neither ships in the app. |
| 2026-11-18 | Username check bugs (owner's native report): the check worked, but the button needed a Dashboard username and about half the sites came back "uncertain" with no visible reason (measured once with a made-up handle; numbers in `docs/threat-model.md`). Fixes: "Check a username" on the Profiles page (one typed username, no email or profile, same notice, client, allowlist and ledger; result in memory only, never saved, scored or exported); every site has an outcome (`vestige_core::profile::SiteOutcome`: found, not found, error with reason and HTTP status, skipped with reason) shown site by site with plain reasons; new reason "redirected" (redirects are still never followed). Live diagnosis tool: `crates/providers/examples/username_probe.rs` (made-up handles only). |
| 2026-11-18 | Wi-Fi card: with a VPN (or a cable) carrying the internet, Windows reports that as the internet connection, so the card said "not through Wi-Fi". Now it falls back to the Wi-Fi adapter's own connected profile (`GetConnectionProfiles`, `GetNetworkConnectivityLevel`; `windows` feature `Foundation_Collections`, no new crate, no `unsafe`) and says another connection carries the traffic. Still never the network name, router address, channel or location. |
| 2026-11-18 | Simple/Advanced views: design written (`docs/design/simple-advanced.md`, fr/en). |
| 2026-11-18 | Owner: A19 and the Wi-Fi items of A17 passed natively. Simple/Advanced approved and **built** with two additions: plain, non-technical Simple wording in both languages ("program", not "process"; no hash, bits or AS numbers in Simple), and a first-run question asked once (Simple recommended). Display-only setting `ui.display` (`simple`/`advanced`, unknown reads as Simple), command `set_display_mode`, top-bar switch and Settings row; UI module `display.rs` with `<AdvancedOnly>` and `<AdvancedOrWhileOn>` (settings that change what leaves the computer stay visible in Simple while on); My connections button starts from the global choice. Tests: unit, flow, two guard tests (protected texts never inside `<AdvancedOnly>`; the mode read only in `display.rs`), browser-preview checks (both views, fr/en, light/dark, pseudo-locale at 1100 and 900 px, keyboard); native item A20. Licence decision (Apache-2.0, holder "infamous404") recorded for step 2. |
| 2026-11-18 | Owner: **A20 not passed** (native). Cause: the switch worked, but Advanced additions sat in closed rows, cards and panels, and Simple hid almost nothing. Fixed: Advanced opens "Why this score", action cards, My connections rows and the username site list; Simple hides more secondary detail; `<SimpleOnly>` and `use_advanced()` added to `display.rs`; My connections' own Advanced button removed (the global switch controls the page). **Profiles page merged into the Dashboard** (inputs, "Check a username" with no email, username results in place, score and summary, top 3 actions; Profiles nav entry, empty "Profiles found" box and duplicate usernames card removed; texts updated in both languages). **My connections three states**: Known (green), Not on Vestige's list yet (grey, calm), Take a look (amber: listed name in another folder, name imitating a system program, program in a temporary or Downloads folder); overview counts; owner-editable list with `category`, `cargo xtask check-programs` and `docs/known-programs-editing.md`; 22 entries, each re-read on its official page (Dropbox, Proton VPN, Mullvad, lsass, sshd, chronyd, systemd-timesyncd and -networkd added). Publisher reading needs a new dependency (asked); "I know this program" proposed only. UX review in `docs/design/ux-review.md` (nothing built). Native items A20 (rerun), A21, A22. |
| 2026-11-18 | **Licence (owner): Apache-2.0**, copyright holder "infamous404" (handle only, no real name or email): `LICENSE` (Apache-2.0 text; `LICENSE-MIT` removed), `NOTICE` (copyright, DB-IP CC BY 4.0, GeoNames CC BY 3.0, WhatsMyName CC BY-SA 4.0, Inter OFL, dependency licences from cargo-deny), `license = "Apache-2.0"` and `authors = ["infamous404"]` in the workspace (data crates keep CC-BY-4.0 / CC-BY-SA-4.0), Tauri bundle copyright and licence, app texts and "Created by infamous404" on the About page; guard test for licence fields, LICENSE and NOTICE. Minimal README (en/fr), SECURITY.md, PRIVACY.md, DATA_SOURCES.md (step 2 of the plan to the first push). |
| 2026-11-18 | Owner: **A20, A21, A22 passed** natively. Known-programs **second sourcing rule**: an official product page plus the process name from the publisher's documentation, or else from the project's own public source code (`name_documented: false`, `name_source`), shown as "process name not documented by the publisher"; never third-party sites; programs chosen because they are widely used. List: 41 entries (see the decisions row of the final pre-push audit). Publisher reading moved to v1.1 with signature verification; "I know this program" to Later. **UX built**: small bugs (site filter kept on language change, French button on one line, "Why this score" foldable in Advanced), sidebar groups (Check, Your computer, Tools, Learn, Transparency), "Start here" checklist (setting `ui.start_here_dismissed`), top-bar trust indicator (`ledger_count`, counts only), "check" instead of "scan" ("Check my exposure"), empty states with a next step, one main action per page, profile card folding after setup, shorter "Is this normal?" in Simple (`Subject::ConnectionsBrief` / `ConnectionsNotes`). Settings sections, plan progress and shortcut help moved to Later. Native item A23. |
| 2026-11-18 | **CI (step 3 of the plan to the first push)**: `ci.yml` on Windows and Linux (fmt; build, clippy and all tests on both, incl. the egress and workspace guards and the data-file checks; tests with the network cut off in a Linux network namespace; wasm check and lint; `privacy-scan --history`; cargo audit; cargo deny; Windows release build plus `cargo xtask installer-test` on manual runs only (zero-cost rule); SBOM). `release.yml` only on a `v*` tag: Windows installer (with installer test) and Linux `.deb` + AppImage via `cargo xtask release --auditable` (Linux support added: path remapping for the Linux target, `-ffile-prefix-map` for C, `--bundles deb,appimage`), checksums, attestations, SBOM, draft release only. Every action pinned to a full commit SHA (checkout v7.0.1, rust-cache v2.9.3, install-action v2.90.6, cargo-deny-action v2.1.2, upload-artifact v7.0.2, download-artifact v8.0.2, attest-build-provenance v4.2.2, action-gh-release v3.0.4), read-only permissions by default (write only for attestations and the draft), `persist-credentials: false`, no secrets, artifacts kept 7 days; guard test checks pins, permissions, tag-only release and valid YAML. Nothing has run yet (no push). Cost on a private repo: GitHub Free includes $12/month of compute (Linux $0.006/min, Windows $0.010/min, per GitHub's billing page read 2026-11-18); estimate in the step 3 report. |
| 2026-11-18 | Owner: **zero-cost** and **no-personal-information** rules (see Hard rules); installer CI job by hand only. **Known-programs list rebuilt** from public sources only (official docs or the projects' own public source code; the "official installer" option removed): 41 entries. **Step 4**: `cargo xtask release` empties `app/dist` first; RUSTSEC-2026-0543 (`chrono`) ignored in `.cargo/audit.toml` with its reason (lock-file-only optional dependency of `serde_with`, never compiled). **Final pre-push audit**: privacy scan of files, full history, built files and SBOMs clean; manual search found only the public handle, fake fixtures and a DB-IP operator name; identities are the noreply address. Fixed: the built-files scan now also ignores the public handle in UTF-16 (Windows version info), which had flagged the copyright line; stale release-only dead-code allowance removed; release-only unused-dependency warning silenced with a reason; `.gitignore` covers backups and exports; README updated. Still open: the known-programs wording of 2026-11-18 is in commit history (`afdd3f3` and the two commits after it), rewrite only with the owner's OK. |
| 2026-11-18 | Owner approved the audit. **History rewrite** (owner's OK): backup bundle first, outside the repository (location not recorded here), then the four commits that contained the known-programs "installed copy" wording folded into one (same final tree, same identity), the two newer commits replayed, reflog expired, gc; history scan, file scan and pre-push hook: nothing found. Four outdated docs removed (`docs/checkup.md`, `docs/design/my-connections.md`, `docs/design/my-connections-mockup.html`, `docs/design/best-practices-candidates.md`). "Still open before going public" and the Later additions recorded under Order of work. |
| 2026-11-18 | Owner: docs and privacy clean-up before the push. Removed from tracked files: the hint about the public handle and the computer name (CLAUDE.md, privacy-scan comments and test fixture made generic), the backup folder path and the machine detail, the toolchain-installation row, "on this PC" wording in the checklist. Outdated points fixed: installer job wording (manual runs and tags only), action pinning row, one order-of-work list, Later list, licence wording, Status, Architecture tree, the `webview-evaluation.md` reference, old wording ("scan", "Profiles", "Check usernames") in the checklist and threat model, and the threat model's external-links paragraph. |
| 2026-11-18 | **New logo** (owner): shield, eye, fingerprint rings and circuit lines in violet. `assets/vestige-logo-source.png` (the owner's clean PNG: transparent, only sRGB/gAMA/pHYs chunks); `cargo xtask render-icon` now also takes a PNG (trims transparent edges, scales, pads, writes a new file through `tiny-skia`, already in the tree via `resvg`: no new dependency) and makes `assets/app-icon-1024.png` (Tauri icons regenerated) and `app/ui/images/vestige-mark.png` (copied by Trunk). The mark is left of the wordmark everywhere the wordmark shows, and large on walkthrough step 1. Old logo files (`vestige-logo.svg`, `assets/app-icon-placeholder.svg`) and the eye icon removed. The owner's second file (logo with the wordmark) is not used: blotchy artifacts and an embedded C2PA provenance block. |
| 2026-11-18 | Walkthrough: the card keeps one height on every step (every step's text sits invisibly in the same grid cell, so the tallest step sets the height in the current language and width); the buttons no longer move. The Back button is hidden, not just greyed, on step 1. Native item A24. |
| 2026-11-18 | **History rewrite 2** (owner's instruction): the removed machine and path hints were in older commits (from the first commit on), so every commit was rewritten with the same text replacements in four files (`CLAUDE.md`, `xtask/src/privacy.rs`, `docs/native-test-checklist.md`, `docs/threat-model.md`); identities, dates and messages kept; final tree unchanged. Backup bundle first, outside the repository (location not recorded here); then old refs removed, reflog expired, `gc --prune=now`. |
| 2026-11-19 | Old icon still in the title bar and taskbar (owner's native report): `tauri-build` embeds the icon but never told Cargo to rerun when the icon files change, so the cached build kept the old resource. `app/src-tauri/build.rs` now reruns on any change in `icons/`. The NSIS installer also gets the logo (`bundle.windows.nsis.installerIcon`). Checked: icons extracted from the new exe and installer, and the title bar of a demo window. |
| 2026-11-19 | **First private push** (owner: "simply push on github for the first time"): `git remote add origin` with the owner's private repository, `git push -u origin main`; the owner's own sign-in, no token handled. History privacy scan clean before and in the pre-push hook. CI starts on push to main; its results not read yet (no `gh` installed). |
| 2026-11-19 | **First CI run** (owner's report): Windows tests and the Linux offline-namespace tests failed on `log_privacy::username_never_appears_in_logs`, not a leak: the usernames were masked; the `<user>.localhost` test sites needed the OS resolver, which GitHub's Windows runner and an offline namespace do not provide for `*.localhost`, so the host-name site came back unreachable and a positive check failed (Linux with network passed). Fix (tests only): `HttpConfig::loopback_names`, a test resolver (listed names to 127.0.0.1, every other name refused, never the OS), empty in the app and installed only when set; used by that test and the flow tests; guard test `only_tests_set_the_loopback_resolver`; the test now checks the privacy assertions first, then that every path ran (2 found, 1 failed). No new dependency, no `unsafe`. CI and `cargo xtask ci` run tests with `--no-fail-fast`. Dependabot: weekly, grouped, at most 2 open pull requests per ecosystem; its pull requests run the Linux CI jobs only (no Windows job; the installer job was already manual only). |
| 2026-11-19 | **Second CI run**: all green except the history privacy scan, which flagged Dependabot's own commits on its leftover `dependabot/cargo/*` branches (author `dependabot[bot]` with its noreply address, GitHub's web committer address, and Dependabot's sign-off line with GitHub's support address; exact values in `xtask/src/privacy.rs`); confirmed by fetching them, none on `main`. Fix (owner): `xtask/src/privacy.rs` allows exactly that identity, never a pattern: the author name and email must both match; GitHub's web committer is accepted only on such a commit; only that exact sign-off line is removed before the message is scanned. Tests: a human commit with a real email is still flagged (author and committer), GitHub's committer on a human commit is flagged, look-alike Dependabot identities get no exception, another address in a Dependabot message is still flagged. |
| 2026-11-20 | **Linux verified** (owner): Ubuntu 24.04 virtual machine; all workspace tests pass (340 passed, 0 failed, 3 ignored, same as Windows); the app starts with `cargo tauri dev`, and the owner walked through it with no problems. |
| 2026-11-20 | **Name: "Vestige" is final** (owner's decision, after the owner's own check). |
| 2026-11-20 | **CLI** (plan approved by the owner): new crate `vestige-session` (no Tauri, no new dependency) holds what the app and the CLI share: `datadir` (moved, plus `local_data_dir()` found like Tauri's `app_local_data_dir`, and `APP_IDENTIFIER`, guarded against `tauri.conf.json`), `store` (opening storage, cache key), `results`, `cache`, `clock` (moved), `profile` (consent, notice, profile with caps) and `checks` (exposure check, username-check saving, email removal, results of removed usernames); the app calls it, its flow tests unchanged and passing. New crate `vestige-cli` (binary `vestige`): `status`, `profile` (add/remove, values from standard input only), `consent`, `check` (`--password-stdin`, `--usernames --accept-notice`, `--offline`), `report` (text = the PDF's blocks; `--json` = the app's export v1), `plan`, `connections` (addresses, ports, process numbers and folders only with `--full`), `generate`, `help`, `--version`; `--lang fr|en`, `--full` (warning in the output and on standard error), `--output` (never replaces a file without `--force`), `--fail-on`, `--quiet`. Exit codes 0 done, 1 internal, 2 usage, 3 fail-on, 4 incomplete, 5 storage/agreement. Own profile only, same caps, same data and lock as the app (exit 5 while the app is open); errors never repeat user text. Std-only parser (no clap), password from standard input only (no rpassword, no `unsafe`); tokio features `rt` and `time` only. Tests: parser units, 13 end-to-end tests (throwaway folder, mock server, JSON schema), guard updates (CLI resolves its folder through the guard, never opens the keychain directly, egress lists). Docs: `docs/cli.md` / `docs/cli.fr.md`, README (en/fr). |
| 2026-11-20 | **Linux keyring and clipboard** (owner approved both). Keyring: `dbus-secret-service-keyring-store` =1.0.1 with `dbus-secret-service` pinned to =4.1.0 (4.2.0 was one day old) and `crypto-rust` (the store always opens an encrypted Diffie-Hellman session, never plain); 15 new crates on Linux (MIT/Apache-2.0); uses the system libdbus-1 that Tauri already links; no keyring daemon = the existing storage error screen with Linux wording, CLI exit 5. Clipboard: new crate `vestige-clipboard` (one interface; Windows code moved unchanged from the app) with `arboard` =3.7.0 on Linux (no default features, `wayland-data-control`) and `wl-clipboard-rs` =0.9.5 (already arboard's) to list offered types; 20 new crates on Linux, pure Rust, no new system library. Same safety as Windows: copy marked `x-kde-passwordManagerHint`, cleared after `CLIPBOARD_CLEAR_SECS` and at exit only while still Vestige's copy (X11: arboard lets go only if still the owner; Wayland data-control: types checked, no content read; another password manager's later copy would also be cleared there, documented). `AppStatus.keychain` (`Keychain`) picks Linux wording for the texts that name a Windows service (storage errors, Settings key location and delete-all, generator clipboard note); `#linux` preview shortcut. cargo deny and audit pass; NOTICE updated. Linux build not checked from Windows (SQLCipher's OpenSSL needs a Linux C compiler); `vestige-clipboard` type-checked for Linux. |
| 2026-11-21 | **French steps and best-practices drafts** (owner). The 14 unverified French remediation steps re-checked against official pages only: 2 verified (Tumblr two-factor `Paramètres > Sécurité > Double authentification` and privacy `Paramètres du blog > Visibilité`, from help.tumblr.com/fr, cited as sources); 12 left unverified with the reason noted in each guide (Chess.com redirects French to English; Gravatar English only; MyFitnessPal's French article needs a sign-in; Atlassian/Trello English and Japanese only; X shows a bot check, not bypassed). Best practices: optional `draft: true` field (`Practice::draft`; `vestige_practices::published()` leaves drafts out of the app and the preview; `check-practices` lists them; test `drafts_never_reach_the_app`); 5 drafts from official pages (Firefox, Chrome Safety Check, Cyber Centre ITSAP.00.001, Apple parental controls, Google Family Link). Docs (fr/en): CONTRIBUTING, PRINCIPLES (from the North star), GLOSSARY, developer quick-start at the top of `docs/development.md` (exact versions, honest first-build note). |
| 2026-11-21 | **Simple mode v2, batch A** (design `docs/design/simple-mode-v2.md` approved by the owner with three changes: "Your results stay on this computer", no score number in Simple, « Adresses vérifiées » and « demandes »). First run is three steps: agree (`consent.rs`), email and optional password (`first_check.rs`, the address goes through the normal profile and check commands), result; the Simple/Advanced question is removed (Simple by default, `display_chosen` no longer read by the UI) and the four walkthrough pages are a folded "How Vestige works" card on Best practices. Home in Simple is its own layout (`dashboard/simple.rs`): headline by what was found (an incomplete check is never clean), level as shape + word (`components/status.rs`), Why? with the score and the points, one next-step card, profile line, folded username check, past checks link; the incomplete-check notices, attributions and shared banners stay (guard test `simple_home_shows_what_both_views_must_show`). My plan in Simple: only the current step open, "It’s done" opens the next, one official help page per card (all sources in Advanced). New pages start at the top. Simple styling via `data-display` (18px text, 52px buttons, 20px bold main button). No new dependency, no `unsafe`. Batch B waits for the owner's OK. |
| 2026-11-21 | **Simple mode v2, batch B** (owner approved batch A; Why? in whole points in Simple). Checked first, with real git output: nothing pushed since the last push; `design-reference/` never in any commit (already in `.gitignore`); the untracked logo file gone and never committed. Simple sidebar: 6 entries (`SIMPLE_NAV` in `shell.rs`), History from Home, Network ledger from the top-bar sentence, theme button only in Settings in Simple. Simple pages: Past checks (trend sentence, `LevelBadge` per check; delete buttons, chart and changes in Advanced), My computer (status sentence through the Explainer, new `Subject::ConnectionsStatus`; Wi-Fi in one sentence when clearly protected or open; top two countries; other programs folded), Password maker (12 / 20 / 32), Learn (topic tiles), Requests sent (one line per service, « demandes » in French Simple texts), username results ("Found on N sites. Is this you?", "Not checked on N sites"). Advanced filters, local and kept across language changes: plan (all / to do / done), history (level), connections (search, kind, reach), ledger (host search, purpose), best practices (search, section, open source), username sites (search). **Bigger text**: setting `ui.bigger_text`, command `set_bigger_text`, `data-text` attribute, both views (20 px Simple, 17 px Advanced); flow test. Readability test `crates/i18n/tests/readability.rs` (LIX on every `simple-*` and `firstrun-*` message, limits 30 en / 35 fr, sentences at most 20 words, average at most 12, jargon list): measured en 19.9, fr 33.5. Simple: 3 px focus ring, 48 px choice buttons, no text under 16 px. Native item A27. No new dependency, no `unsafe`. |
| 2026-11-21 | **Readability test on every Simple text** (owner; Bigger text stays in both views). Checked again with real git output, GitHub's pull-request refs included: `design-reference/` and the owner's logo file were never in any commit. `crates/i18n/tests/readability.rs` now measures every message the Simple view can show (window code outside `<AdvancedOnly>` and Advanced choices, enum message ids from `app/ipc` and `vestige-core`, the Explainer's My computer texts): 559 messages. Rules: every sentence at most 20 words; texts of 15+ words at most LIX 50 en / 55 fr; all together at most LIX 30 en / 35 fr and 12 words per sentence; jargon list. Not measured, with reasons in the test: attributions and credits, CLI texts, `conn-details-pids` and `sites-http-status` (Advanced only by code shape). About 30 English and 70 French texts rewritten (shorter sentences, plainer words, same meaning and same protected wording); measured en 29.5, fr 35.0. Golden tests and the `docs/scoring.md` reasons block updated; new test for the My computer status sentence. |
| 2026-11-21 | **French readability headroom** (owner: French was at exactly 35.0, aim for about 32). About 140 French Simple texts made plainer, same meaning, required wording kept ("Approximatif, jamais une preuve", warnings, what is sent, the approved first-run texts and button names unchanged): breach reasons say « figure dans » instead of « a été exposé(e) dans », shorter My computer notes, plainer errors, settings and notices. Measured by the test: French LIX 32.3 (7.1 words per sentence), English unchanged at 29.5; limits unchanged (30 en / 35 fr). Plural test and the `docs/scoring.md` reasons block updated. |
| 2026-11-21 | **My computer reads nothing until asked** (owner's rule). Checked the whole app: only the My computer page read (on open); no other page, top bar, Start here or timer read. Now: the page shows what it looks at and one button "Look at my computer" (Simple and Advanced); it reads once after the click, Refresh only on a click, leaving stops reading. Opt-ins: "Remember my choice" (setting `conn.read_on_open`, command `set_computer_read_on_open`, off by default, switch in Settings, visible in Simple while on, cleared by Delete all) and an Advanced 30-second auto-refresh (page state only, off by default). The window reads only in `read_now`, which needs a `UserAsked` proof made only by a click, the saved setting or the turned-on auto-refresh. The bundled DB-IP database now opens on the first look (`OnceLock`), not at start. Guard test and flow test `my_computer_reads_nothing_until_asked` (reads counted: zero from start, first run, check, username check, plan, history, ledger, settings). New texts pass the readability rules. Native item A28. |
| 2026-11-22 | **New roadmap** (owner; replaces the old order): 1. UI overhaul and future-proof layout; 2. "Check something I received" hub (phone offline, IP/domain/link opt-in, email header analyzer, password strength, VirusTotal with the user's own key, hash first); 3. metadata stripper; 4. traffic module (connections-only first, optional user-installed Npcap/libpcap later); 5. pre-release polish (Sovereignty Score, optional local AI helper, privacy pass, installers, native pass). Each module plugs into the step 1 layout. Step 1 design written: `docs/design/ui-v3.md` (navigation map with hidden slots, design system, page template `PageFrame`, before/after per page, sketches, fr/en wording, three build batches, open questions); no code changed. |
| 2026-11-22 | **Scan safety net** (owner, after the command-output tool was removed and a piped scan once failed silently): new `.githooks/pre-commit` (file scan) beside `pre-push` (history scan), both `set -eu` + `exec`, no pipe; `xtask/tests/hooks_guard.rs` checks the hooks' text and commits in a throwaway repository with a stand-in failing scan (commit refused, proof the hook ran) and a passing one (commit made). xtask's `git cat-file` batch readers now check git's exit status and that every requested object came back (a partial answer used to be zipped and could skip files silently). Commands run directly (the command-output tool gone); CLAUDE.md wins over any plugin. UI v3 approved with the owner's answers: phone in "Check something I received"; My plan stays in the sidebar; Past checks and Requests sent only in Advanced's sidebar (Simple reaches them from Home and the top bar); Simple has one "Look at my computer" button, Advanced separate connections and Wi-Fi buttons; "Requests sent" and "Past checks" in both modes. |
| 2026-11-22 | **UI v3, batch 1 (the frame)**: `components/page.rs` `PageFrame` (the page's one name as the only `h1`, a one-line purpose, then the body) on all eight pages; one sidebar table for both views (`NAV_TOP` + `NAV_GROUPS` in `shell.rs`; group headings in Advanced only; the Records group, Past checks and Requests sent, Advanced-only); one name per page in both views (the former `simple-nav-*` messages; the Advanced names and titles removed); "Start here" removed everywhere (component, CSS, texts, command `dismiss_start_here`, setting `ui.start_here_dismissed`, status field); theme button removed from the top bar (Settings has it); one request-line text; main action first under the page header (`.page-action`); spacing and radius tokens. Guard test `one_layout_for_both_views`. Readability unchanged (en 29.4, fr 32.3). Not in batch 1: Check me, one Home layout and the reason line next to a disabled button (batch 2); section tabs, Wi-Fi buttons and Learn tiles in Advanced (batch 3). |
| 2026-11-28 | **Home redone** (owner, after testing batch 1 in the real window; replaces the Home part of UI v3 batch 2 and the planned Check me page; design `docs/design/ui-v3.md` section 12). `url` updated to 2.5.9 (owner's OK; `form_urlencoded` 1.2.3 comes with it; RUSTSEC-2026-0592 fixed). One Home for both views (`dashboard/home.rs`): result sentence, level badge, Why?, next step; Advanced adds the gauge, date, summary with key exposures and opens Why?. **Your information** (`dashboard/info.rs`): one list (emails masked, usernames in full as decided 2026-11-16), one add field with a type choice (Email, Username; `InfoKind::Phone` reserved, not offered, no storage yet), one **Check** (emails, then saved usernames after the one-time notice) with the reason next to it (`check_blocker`). "Check a username" card removed; Advanced "Check a name once" inside the block (memory only). Password check moved to the Password maker ("Is my password safe?", new command `check_password`: k-anonymity, never saved, history or score; demo and offline send nothing; first run keeps its optional password). Layout: content centred, 1120 px cap for every page; fields and items wrap; under 720 px the sidebar becomes a row above the page. Guards `home_shows_what_both_views_must_show`, `home_has_one_check_and_says_why_it_cannot_run`; flow test `the_password_maker_check_sends_five_characters_and_keeps_nothing`. Purpose labels in `docs/egress.md` regenerated (no host change). |
| 2026-11-28 | **UI v3 batch 3 and polish** (owner; design `docs/design/ui-v3.md` section 13). `cookie` 0.18.3 (owner's OK; RUSTSEC-2026-0594): cargo deny and audit pass. Usernames stay in full. Password maker check stays out of the score; "Add to my plan" (command `add_password_step`, setting `plan.password_step` = a count only; only right after a leaked check, from a count kept in memory; step key `password:added`, first in the plan unless a full check already found a leaked password). Risk score gauge ("Risk score" caption, level badge with shape under the number) and report summary in both views; Simple short summary (`Subject::SummaryShort`) with "Show the full summary"; the summary texts are now in the readability test. Section tabs (`components/tabs.rs`): My computer Connections · Wi-Fi (Advanced: one button per tab via `Look`; `read_now` still the only read), Password maker, Settings (4 tabs, never empty). Learn tiles in both views. Plan progress bar, loading lines, one demo notice style. |
| 2026-11-28 | **UI v3 rough edges fixed** (owner): fr « Mot de passe », « Historique », « Voir l’historique »; chart axis title `history-axis`; Requests sent says nothing-sent once; Learn and Past checks intros moved to end notes; Learn tiles first, folds below (both views); `Explainer::explain_lines` (default: the paragraph as one line; I18n: summary, short summary and the connections notes as sentences), summary and "Is this normal?" as short lines, notes folded under Why? in both views; Home tighter, Check after the list, next-step button beside its title: main action measured visible at the default window and 200 % scaling (Simple and Advanced, en and fr). Push only when the owner says the final version is ready. |
| 2026-11-30 | **Clean a file, phases 1 and 2** (owner; design `docs/design/metadata.md`). New crate `vestige-clean`: JPEG (segments; Exif/XMP/IPTC/COM/APP3–15/trailer dropped, ICC and APP14 kept), PNG (ancillary chunks except colour/animation dropped, CRCs checked), WebP (EXIF/XMP chunks, VP8X flags, RIFF size), own Exif/TIFF reader (bounded, thumbnail with its own Exif read too), XMP reader; PDF with **`lopdf` =0.47.0** (Info, every Metadata stream, PieceInfo, ID removed, pruned, a fresh file so older versions go; attachments, annotations, forms, scripts reported; encrypted refused); docx/xlsx/pptx and odt/ods/odp with **our own ZIP reader/writer** (no `zip` crate; limits and hostile-archive tests) and **`quick-xml` =0.42.0** (properties emptied, custom props, thumbnails, comments with their markers, people lists, `rsid`s, attached template removed; tracked changes reported only; images inside cleaned). `flate2` direct (already shipped). Copies `-clean` / `-nettoye`, then `-2`; temporary file + hard link (never replaces) or rename; re-read, deleted if not clean. Windows Mark of the Web: addresses shown and dropped, `ZoneId` kept on the copy (NTFS test). Page Tools → Clean a file (French sidebar « Nettoyer », one line): drag and drop (Tauri window event, Rust only, while the page is open) and **"Choose files"** (`tauri-plugin-dialog` =2.8.4, opened from Rust; window still has no permission); names only to the window; memory only; demo samples. cargo deny and audit pass. Tests: generated samples for every format (GPS, thumbnail with its own GPS, XMP, IPTC, PDF with XMP in three places and an older version, docx with comments, tracked changes and an inner photo), broken files, ZIP attacks, files on disk, flow test, guard. Native item A31. |
| 2026-12-02 | **Clean a file, phase 3, and fixes** (owner). Testing rule (Hard rules): automation never browses the owner's folders; "Choose files" starts in `VESTIGE_DIALOG_DIR` outside real data. Tracked changes (docx, ODF): kept, authors become "Author" / « Auteur », dates removed (ODF: fixed 1970 date, required by the format); the page says so. **MP4/MOV**: own ISO box reader (`crates/clean/src/bmff.rs`), never reads the video data, up to 32 GiB; `udta`, `meta`, XMP and extra top-level `uuid` blocks become zeroed `free` boxes, header dates zero; timed metadata tracks reported. **HEIC**: Exif and XMP items blanked in place; enabled after a Windows-made HEIC cleaned by Vestige decoded with identical pixels and opened in Photos (Linux viewers not verified, A31). No new dependency. WebView2 connections item added under "Still open before going public". |
| 2026-12-02 | **Polish and quality pass** (owner). pin-project-lite 0.2.19 (0.2.17 yanked; lock file only). One size formatter (`I18n::size`: o/ko/Mo/Go, B/kB/MB/GB; sizes inside Clean a file values too). Simple: nothing under 16 px; gauge caption fits in French; Past checks chart dates. Words: "Requests sent" everywhere, "Risk score", "The password you checked"; French singular texts never print a fixed 1 (test); Linux wording for WebView2 texts. Clean a file: reading and cleaning outside the page lock, drops on their own thread, change counter polled instead of the full list, ids kept across resets, temp name per process; exports delete a partial file. Bigger items listed for the owner, not built. |
| 2026-12-05 | **Owner's decisions after the polish pass**. English says "leak" everywhere (texts, `docs/scoring.md` generated block, design preview; message ids unchanged). Clean a file: `I18n::clean_text` translates the labels the reader writes in English (whole phrases and a few patterns: thumbnail, custom property, parts, colour profile...); raw field names and values read from the file are unchanged (test). Found profiles: `with_full_usernames` (vestige-session) puts the profile's own usernames back in full for the window only, matched by opaque reference (`latest_scan`, `run_scan`); saved results, exports and the CLI stay masked; the one-time "Check a name once" result stays masked (the name is not kept). Under 720 px the sidebar folds behind a "Menu" button (`aria-expanded`, Escape returns focus, closes on page change). Docs refresh and the Linux window-cache measurement recorded for the final pass. Traffic view design written: `docs/design/traffic.md` (no code). |
| 2026-11-28 | **Phone numbers** (owner; design `docs/design/phone-lookup.md`). `phonenumber` 0.3.10 rejected (heapless 0.7 "unsound" advisories and atomic-polyfill "unmaintained" via postcard; cargo deny failed); **`rlibphonenumber` =2.2.17** approved (deny and audit pass; its build code read: bundled protos compiled with pure-Rust protox, bundled Unicode tables, no download). Google's geocoding, carrier and time-zone files **v9.0.44** unmodified in the data-only crate `vestige-phone-data` (SHA256SUMS test); lookup in `vestige-phone` (std only, libphonenumber's own rules: longest prefix, area only for geographical numbers, carrier only for mobile-capable types). Every `log` macro compiled out (`log` feature `max_level_off`: rlibphonenumber traces numbers), no `log` logger (guard). Country names from a table derived from DB-IP (`country-names.tsv`, example `country_names`); Canada's 13 provinces and territories in French from Government of Canada reference data (OGL – Canada). Stored encrypted (schema v5 `profile_phones`, E.164, cap 10), masked everywhere, never sent (no ledger entry; flow test), not in the score or the history. Without `+`: read as +1 with a hint. "Add to my plan" (setting `plan.phone_steps`, step ids only): carrier PIN (OPC), app codes (Cyber Centre ITSAP.00.105), Do Not Call List (Canadian numbers); "unlisted number" dropped (no readable official page). Advanced: every field, "Show the full number", "Check a number once, without saving it". Exports: masked, area/carrier/time zones only with full details; CLI `profile add-phone/remove-phone`. Display-only source hosts added to the egress guard's text list. Privacy scan: inside `crates/phone-data/data/` the local user name counts only inside a path (it is part of real place names there); every other check unchanged (unit test). Tests: Google's example numbers for every region (1,128), six countries with fake or example numbers, storage, flow, guards, readability. Native item A30. |
| 2026-12-05 | **Traffic and Firewall, phases 1 to 4** (owner approved `docs/design/traffic.md` with additions; answers: netlink crates at their exact versions on Linux, sysinfo `network` feature, "activity" on Windows, 60-minute auto-stop, first time session-only, no reverse DNS). Clean-room research (public pages only, no source code) written in the design. **Windows spike**: `GetAttributedNetworkUsageAsync` works unpackaged without admin but put all traffic in one or two entries on the test computer, so Windows shows activity (open and new connections), not bytes per program. **Linux**: `sock_diag` byte counters through `netlink-sys` =0.8.8, `netlink-packet-core` =0.7.0, `netlink-packet-sock-diag` =0.4.2 (already in `Cargo.lock`; Linux target only; the two `tcp_info` fields read by Vestige itself so older kernels work); spike command `sock_diag_probe` for the Linux VM session; marked "not yet confirmed on a real Linux machine". sysinfo `network`: `cargo tree` identical, no new crate. Core `vestige_core::traffic` (`Watch`: per-program activity, bytes, servers with country, first time, worth a look = Take a look or >50 MB sent on Linux; caps 200 programs, 2,000 servers, one hour; computer total from the busiest adapter so a VPN is not counted twice), sampler `vestige_connections::traffic::Sampler` (keeps one process list on Windows), app watcher thread (`commands_traffic.rs`: start from a click only, stop on Stop, leaving My computer, demo mode, Delete all, 60 minutes; memory only; no HTTP client), Traffic tab (Simple summary through the Explainer `Subject::Traffic`, bar chart, programs in use; Advanced search, filters, sort, servers, activity timeline), top-bar "Watching traffic". **Firewall** (read-only): core parsers (Windows rule strings, ufw, firewalld), Linux reader (configuration files, std only), Firewall tab (`Subject::Firewall`); the Windows reader needs `windows-registry` =0.6.1 as a direct dependency (already compiled via `reqwest`): **asked, not added**. Top bar wraps instead of overflowing. Guard tests `traffic_reads_nothing_before_start_watching`, `firewall_reads_only_after_a_click_and_never_writes`; flow test `traffic_reads_only_while_watching_and_sends_nothing`. Native item A32; "Linux VM session" checklist added. No `unsafe` in Vestige code. **Measured 2026-12-06** (Windows, release, throwaway folder, real watching never screenshotted): Vestige 0.4 to 0.8 % of one core (was 1.2 %: the process list is now refreshed only for new programs, fully every 30 s); the window adds about 2 to 4.5 % (was 6.5 %: the Traffic view is built once and redraws only what changed, rows keyed, which also keeps the search focus, the Stop button and open folds across readings); netcheck 0 connections. |
| 2026-12-06 | **Windows firewall reader, Traffic opt-ins, expert-mode detection** (owner). `windows-registry` =0.6.1 approved as a direct dependency of `vestige-connections` (Windows only; already in the lock: the tree diff adds only `windows-registry`, `windows-result`, `windows-strings` under that crate; deny and audit pass): read-only (`LOCAL_MACHINE.open`, read access), three profiles plus rules from the local and the group-policy keys (policy wins), denied keys reported as "needs admin rights"; measured without admin: every profile and rule readable; `@…` rule names not resolved (that would need `unsafe`). Phase 5: schema v6 (`traffic_days`, `traffic_known`), settings `traffic.keep_days` (0/7/30/90) and `traffic.remember_programs`, module `vestige_session::traffic`; saved at Stop, leaving and the time limit, never in demo mode; days in UTC like Past checks; retention at start and after each save; turning off deletes; Settings card in Advanced, visible in Simple while on; "Past days" card on Traffic; flow test `traffic_opt_ins_are_off_by_default_save_summaries_only_and_off_deletes`. Expert mode: `vestige_connections::capture::installed()` checks that `System32\Npcap\wpcap.dll` or `libpcap.so.1` / `libpcap.so.0.8` exists (loads nothing); opt-in `traffic.capture` refused without it and captures nothing; capture crates proposed in `docs/design/traffic.md` section 13.1, **waiting for the owner**. |
| 2026-12-06 | **Packet capture, expert mode** (owner approved `libloading` =0.9.1 in a new crate `crates/capture`, own parsers, no `etherparse` or `simple-dns`). Lock gains `libloading` 0.9.1 only; deny and audit pass. `unsafe` only in `crates/capture/src/pcap.rs` (at most 8 blocks, each with a SAFETY comment; crate lints deny unsafe by default and undocumented blocks; parsers, counters and made-up packets `#![forbid(unsafe_code)]`); guard `unsafe_code_is_forbidden_everywhere_but_the_two_approved_files` also scans the text of every `.rs` file. Library loaded only by `vestige_capture::run`, only while watching Traffic with `traffic.capture` on and never in demo mode, from `vestige_connections::capture::library()` (Windows folder from the registry, not `SystemRoot`; absolute path and known file names checked; Windows search limited to the DLL's folder and System32), and unloaded when watching ends (session `Drop` sets the stop flag; reads wait at most 0.5 s). Reads one adapter on Windows, `any` on Linux, not promiscuous, 600-byte snap length; own parsers for Ethernet/VLAN, SLL, SLL2, NULL, raw IPv4/IPv6, TCP, UDP and DNS answers (backward pointers only, 16 jumps, 253 characters, plain host names); counts bytes per TCP connection (new `Connection::local_port`, memory only), totals and names (caps 20,000 and 4,000), memory only, nothing written, logged or sent. Windows gets bytes per program through `Tally::fill`; servers get names; Advanced "Packet capture" card; Simple one line. Demo mode feeds made-up packets through the same parsers. Tests: truncation at every length, oversized lengths, IPv6 extension loops, 200,000 random and 50,000 changed frames, 100,000 random DNS messages (own xorshift); flow test `capture_runs_only_with_the_opt_in_while_watching_and_keeps_counts_only` with a fake capture source. Top bar shows **Demo: made-up data** (`id="demo-mode-chip"`) in demo mode; the screenshot script (outside the repository) refuses to take or keep a picture without it; guard `demo_mode_shows_the_marker_the_screenshot_script_checks`. Not verified: a real library (no Npcap here); libpcap on the Linux VM list. |
| 2026-12-06 | **Final audit and release preparation** (owner). Independent reviewer agent (CLAUDE.md as the checklist): 15 findings, 14 small ones fixed (checks take the check flag before reading the profile; removals and Delete all wait for a running check; removing a username drops its sites from the saved result; parser panics caught per file in Clean a file; "." and ".." usernames never requested; throwaway-folder exports stay out of Downloads; first-run password kept on a failed add; phone plan steps go with the last number; ZIP inflate cap 256 MiB; no-hard-link fallback copies into a new file; 64-bit libpcap first; trunk 0.22.1 and tauri-cli 2.12.4 pinned without third-party prebuilt binaries; Traffic summary kept on Start again and at exit; remove buttons greyed out during a check). The big one decided by the owner: **Removed. Undo** for 10 s (the removal is sent only then: the window never holds the full address; at once on Check or leaving Home); Delete all keeps its confirmation. Release workflow attaches one merged `SHA256SUMS.txt` (guard). WebView2 investigation and the tracking-prevention trial (not kept) in `docs/threat-model.md`. Docs refreshed (README with Download and SmartScreen, PRIVACY, SECURITY, threat model, native checklist final pass and Part D, CLI docs, CHANGELOG, data sources, NOTICE); `docs/release-checklist.md` now runs to a public 1.0.0. Local installer test (owner allowed): silent install and uninstall passed; folder, Start menu entry and uninstall entry gone; real data folder unchanged. |
| 2026-12-06 | **Final quality pass** (owner). Release checklist step 7 ends with an independent privacy audit of a fresh clone (`crates/clean/examples/inspect_files.rs` reads every image and document). Audit by a separate agent: nothing names the owner; fixed in the current files: invented scanner fixtures (Windows build, address), the sample GPS moved to the open Atlantic (`30°15'18" N, 40°20'24" W`), neutral setup wording. In history only (removed by history rewrite 3, next row): a C2PA manifest in the old `vestige-logo.svg` (the 2026-11-18 logo row was wrong to say only the second file had one), the old fixtures and the old GPS sample. QA in the real window by a separate agent (demo and fake data, throwaway folder), fixed: a check where nothing answered (offline, every provider down) shows no score, level or summary and is never saved (`ScanResult::nothing_checked`); Why? folded in both views and opened right under the result; focus moves to the result after Check, to the username notice, to Why?, back to Check after "Not now", to the list heading when Undo ends, and to the page heading when a focused control disappears (`keep_focus_in_page`); demo-mode password check says nothing was checked, an empty field says so; phone card title follows the language; Traffic texts (saved summaries, limits heading, plurals); demo notices on Wi-Fi and Firewall; Clean a file (French GPS, "file not found", unreadable files counted apart, main button above the list, no Clear in demo, untranslated "end of file"); duplicate WhatsMyName credit and "Not on Vestige's list" line removed; "done" instead of "resolved" in My plan; Settings lists phone numbers and Traffic summaries; Learn buttons named per page; `novalidate` on the first-run form. |
| 2026-12-06 | **History rewrite 3** (owner's OK). Backup bundle first, outside the repository (location not recorded here), verified. `git filter-branch --tree-filter` (built into git) over every commit of `main`: the old `vestige-logo.svg` (C2PA manifest) removed; the same text replacements as the current files in every version (sample GPS, scanner fixtures, Windows edition and WebView2 version in measurement notes, a phone-design example place, a tunnel-adapter note, the VPN test wording in the native checklist, the names of local developer tools and their ignored folder); the three data crates left untouched. Authors, committers, dates and messages kept (two old messages still name the developer tools: kept as the owner asked). Remote-tracking refs and `refs/original` deleted, reflog expired, `gc --prune=now`; history scan and a fresh-clone audit by a separate agent. **Plan (owner):** when the release is ready, the owner creates a new empty private GitHub repository and pushes the rewritten history there, then deletes the old repository (its pull-request refs from Dependabot cannot be removed otherwise). Never fetch from the old repository again: it would bring the old history back. |
| 2026-12-11 | **First run in one screen, universal texts, Learn catalogue** (owner). First run: one welcome screen (what Vestige does in two sentences, language, the unchanged agreement, Continue straight to Home); the email step, `first_check.rs`, the `finish_walkthrough` command and the `walkthrough.done` setting removed; Home's empty state invites adding an email, username or phone in Your information. Universal: Learn's "Your rights in Canada" became **Your privacy rights** (access, correction, deletion, saying no to sale, sharing or ads; regulator last; not legal advice) with official sources labelled by region (EU EDPB, France CNIL, UK ICO, California CPPA, Canada OPC, Quebec CAI); Canadian sources and tips labelled Canada; the +1 phone hint and README wording made universal; the Do Not Call step stays automatic for Canadian numbers only. Catalogue in `best-practices.yaml`: 14 categories, new fields `platforms`, `replaces`, `last_activity`, `region`, `changes_device` (all checked by `validate()` and `cargo xtask check-practices`; rights entries need a region, debloat entries need `changes_device`); 72 entries, 60 of them drafts for the owner's review, each checked one by one (licence, official link, recent release, reputation); exclusions with reasons in `docs/best-practices-editing.md`. Drafts show (marked "Draft") in development builds and throwaway folders only; the real data folder shows published entries only. Learn: search in both views, Advanced topic, platform and open-source filters, "Replaces" on every card, licence, activity and sources in Advanced. No new dependency, no `unsafe`. |
| 2026-12-11 | **Learn published, My computer Dashboard** (owner). Every reviewed draft published, Chrome Safety Check removed (71 entries); "No independent audit looked up yet" where audits were not looked up. Learn layout: one aligned filter row, tiles of one height, cards in a fixed order with buttons sized to their text; the two-step link is one shared component (`leave_link`). My computer opens on **Dashboard**: top bar (Start/Stop, time, one sentence, "Detail level: Basic / Detailed"), two-way chart (received above, sent below, whole computer from the adapter), Worth a look; Advanced adds programs with filters, **Where it goes** (countries from every server watched, world map bundled as `app/ui/data/world-map.tsv` from Natural Earth 1:110m, public domain, downloaded once with the owner's OK), **Services** (IANA well-known ports), **What happened** (first time, new country, worth a look; filters) and **Get more detail** (what Npcap/libpcap adds, Npcap's official page through the two-step link with the fixed id `npcap`, Linux package commands to copy; Vestige never installs or bundles it). Core: `TrafficView::{countries, services, events}`, `Service`, `EventKind`. No new dependency, no `unsafe`, nothing new read or sent. Native item A34. |
| 2026-12-11 | **Data refresh and version 1.0.0** (owner). DB-IP Lite country and ASN, December 2026 edition (MD5 and SHA-1 match DB-IP's pages; SHA-256 pinned; country names regenerated, unchanged but for the header). libphonenumber v9.0.45 data with `rlibphonenumber` =2.2.18 (owner's OK; the crate's source compared with 2.2.17: only the version and `metadata.bin` differ, same build script and dependencies; `Cargo.lock` changes only that entry, an unrelated `syn` re-resolution of `cssparser-macros` was reverted). WhatsMyName: archived, `main` identical to the pinned files. Version 1.0.0 in the workspace and `tauri.conf.json`; CHANGELOG dated 2026-12-11; README says 1.0.0 is ready. `origin` now points to the new private repository; never fetch from the old one. |
| 2026-12-11 | **One download per system, serde 1.0.230** (owner). Release files get fixed names in `release.yml` (`Vestige-Setup-x64.exe`, `vestige_amd64.deb`, `Vestige-x86_64.AppImage`); both READMEs open with download buttons (own SVGs in `docs/images/`, no badge service) linking to `releases/latest/download/<file>`, the AppImage as a text link (needs `libfuse2t64` on Ubuntu 24.04+), three-step install notes and SmartScreen (fr/en); guard checks names and links match. Installer finish page: Tauri's own (bundler 2.10.4) already shows "Run Vestige" ticked; no custom NSIS template. `serde`, `serde_core`, `serde_derive` 1.0.229 (yanked) to 1.0.230, nothing else in the lock file; deny and audit pass. |
| 2026-12-12 | **Release build fixes** (owner, after the first v1.0.0 release run). Linux binary: the built-file scan found the home, Cargo home, rustup home and repository paths; cause: openssl-src passes every cc flag to OpenSSL's Configure on non-MSVC targets, and OpenSSL records its compiler command line in the binary, so our `-ffile-prefix-map=<path>=...` C flags put the paths there. Fixed in `xtask/src/release.rs`: no C path flag on Linux (none needed: OpenSSL builds from a copy in the build folder, aws-lc-sys maps its own folder, SQLCipher's `__FILE__` is debug-only); Rust remapping now also covers the rustup home's default folder and, last, the home folder (both systems). Built-file scan unpacks Linux packages (`.deb` with `dpkg-deb -x`; AppImage: squashfs found after the ELF part, `unsquashfs`; nothing from the package is run) and scans every file; an unreadable package is an error (test with a real `.deb` on Linux). AppImage tools pinned by SHA-256 (placed in `~/.cache/tauri` before the build; table and re-pin steps in `docs/release-checklist.md`), and the job fails if Tauri downloaded anything else. Build tools (trunk, tauri-cli, wasm-bindgen-cli, cargo-auditable) installed with `cargo install --locked` at exact versions (cargo-binstall and install-action's prebuilt binaries dropped for them; the Windows job had failed on `unzip`). Not verified locally: the Linux build (no Linux toolchain here); the next release run checks it. |
| 2026-12-12 | **Release run 2** (owner): build, built-file scans (inside the `.deb` and AppImage too), installer test and checksums passed on both systems; only `attest-build-provenance` failed (not offered on user-owned private repositories). Attestation steps now run only when the repository is public (`if: ${{ !github.event.repository.private }}`, guard test); the release checklist re-runs the release once public, before the draft is published. Build tools cached with `actions/cache` v6.1.0 (restore and save, pinned SHA) per system under a key naming every exact version, saved right after the build; CI's installer job installs the same four tools under the same key. Checked the release workflow for other public-only or one-system steps: none (the README's `releases/latest` links work only once the release is published and the repository public, as the checklist says). |
| 2026-12-13 | **Repository public; release assets and notes** (owner). The release has exactly five files: `Vestige-Setup-x64.exe`, `vestige_amd64.deb`, `Vestige-x86_64.AppImage`, `vestige-sbom.zip` (the per-crate CycloneDX SBOMs, `xtask.cdx.json` left out as build tooling) and one `SHA256SUMS.txt` covering the other four (`fail_on_unmatched_files`); every one of them attested (the zip in the SBOM job, the merged checksum file in the draft job; the per-job checksum files are no longer attested). Draft text from `cargo xtask release-notes <tag> <out>` (`xtask/src/notes.rs`): both READMEs' Download sections (links, install steps, checksums and attestations, SmartScreen; in-page links made absolute) and the tag's CHANGELOG section; refused if the CHANGELOG has no section for the tag; tests. READMEs: 1.0.0 is out. |
| 2026-12-13 | **1.0.0 published by the owner.** An older draft for the tag had kept its 29 old files beside the new ones (the release action updates an existing draft). The draft job now deletes every older draft for its tag first and stops, touching nothing, if the tag already has a published release (`gh api` with the job's own token; guard test). Checked from outside with no sign-in: the README's five `releases/latest/download/` links answer 200, `SHA256SUMS.txt` matches the other four files, and GitHub's public attestation API has one attestation for each of the five files, from `release.yml` on `refs/tags/v1.0.0` at 6f483cc. |

## Commands

Run `cargo xtask privacy-scan`, `cargo xtask netcheck` and every measurement directly and
report their real, unshortened output.

Plugins and tools that suggest smaller changes never override CLAUDE.md: tests, fr/en, docs,
the privacy scans, the throwaway-data rule and the definition of done are never cut.

- `cargo tauri dev` (repo root): run the desktop app. See `docs/development.md`.
- `cargo xtask ci`: fmt check, clippy `-D warnings`, all tests (same as CI).
- `cargo xtask checksums <dir>`: write `SHA256SUMS.txt` for release artifacts.
- `cargo xtask netcheck [--seconds 120]`: measure the release build's outbound connections, WebView2
  child processes included (Windows). Run after every step; see `docs/threat-model.md`.
  Uses a throwaway data folder and fails if the real data folder changed.
- `cargo xtask demo [--exe <path>]`: open a build with an empty throwaway data folder (demos,
  screenshots). Never demo on the real data.
- `VESTIGE_WRITE_DOCS=1 cargo test -p vestige-providers --test egress_doc`: regenerate
  `docs/egress.md` from the allowlists (only after an approved change of hosts).
- `cargo xtask release [--no-bundle]`: release build without traces of the build machine
  (builds in `VESTIGE_BUILD_DIR`, default `C:\vestige-build`; remaps paths; copies results to
  `target/release/`; scans them). Use it instead of `cargo tauri build` for anything shared.
- `cargo xtask privacy-scan [--history | --files <path>...]`: personal-data scan of tracked
  and new (not ignored) files, of every commit of every branch, or of built files. Run it
  **before** committing new files.
- Release: follow `docs/release-checklist.md` (data refresh, checks, what the workflow builds).
- `cargo xtask sbom`: CycloneDX SBOM of every workspace crate in `target/sbom/` (needs
  `cargo install --locked cargo-cyclonedx`; paths neutralised and privacy-scanned).
- `cargo xtask release --auditable`: also embeds the dependency list (needs `cargo-auditable`;
  used by the release workflow; locally only to test it).
- `cargo run -p vestige-providers --example username_probe -- <made-up-handle>`: live
  per-site diagnosis of the username check. Made-up handles only (ask the owner before any
  real username); output stays out of the repo.
- `cargo xtask installer-test [<setup.exe>]`: silent install, file check and silent uninstall of
  the NSIS installer, real data folder compared before and after. Installs into
  `%LOCALAPPDATA%\Vestige`; locally only on a computer with no installed Vestige (it refuses
  otherwise; owner allowed a local run, 2026-12-06).
- `cargo xtask render-icon <svg|png> <png> [size] [padding%]`: make the app icon and the window
  logo from the logo source (commands in `docs/development.md`).
- `cargo run -p vestige-cli -- help` (or the built `vestige` binary): the command-line tool; see
  `docs/cli.md`. It uses the same data folder rules as the app (development folder in
  development builds, `VESTIGE_DATA_DIR` throwaway); tests use a throwaway folder only.
- `cargo xtask check-programs`: check the owner-editable known-programs list of My connections
  (`docs/known-programs-editing.md`).
- `cargo xtask check-practices`: check the owner-editable best-practices file
  (`docs/best-practices-editing.md`).
- `cargo deny check` / `cargo audit`: supply-chain checks (installed locally).
- `cargo check -p vestige-core -p vestige-i18n --target wasm32-unknown-unknown`: shared crates
  must stay wasm-safe.
- `cargo run -p vestige-providers --example live_check -- <own-email>`: manual live API check.
  Use only placeholder (`test@example.com`) or your own address. Never in CI.
- `cargo test -p vestige-storage -- --ignored`: round trip through the real OS keychain
  (`Vestige-test` service, cleaned up). Never in CI.
- Changing scoring weights: edit `ScoringWeights::DEFAULT`, bump `version`, run
  `cargo test -p vestige-core -p vestige-i18n`, then
  `cargo xtask sync-blocks docs/scoring.md target/tmp/scoring_docs_expected.md target/tmp/scoring_reasons_expected.md`.

## Open questions

- After step 5: time-boxed evaluation, in a scratch folder or branch and not on main, of Tauri 3
  alpha with the CEF runtime vs WebView2: installer size, measured outbound connections, build
  effort, and the cost of shipping Chromium security updates ourselves. Findings in
  docs/webview-evaluation.md. No switch without my approval.

## Status

Short form; details are in the decisions log. Updated 2026-12-13.

- [x] Repository: branch `main` pushed to the private GitHub repository (2026-11-19); author
      and committer `infamous404` with the GitHub noreply address. The new repository is
      public (owner, 2026-12-13); 1.0.0 is drafted by the release workflow, the owner publishes.
- [x] Toolchain pinned in `rust-toolchain.toml` (Rust 1.100, wasm32 and Linux targets); setup
      steps in `docs/development.md`.
- [x] Built: providers, scoring (weights v3), dashboard with profile and username checks,
      remediation cards and action plan, history, PDF and JSON export, settings, "Delete all my
      data", password generator, `Explainer`, My connections (list, "Is this normal?", "Where
      does it go?", Wi-Fi card), best-practices page, Network ledger, Simple/Advanced, UX
      build, WebView2 hardening, throwaway-data rule, privacy scan, CI workflows (never run).
- [x] Native checklist: A16 to A22 passed in the native window (owner). A1 to A15 and Part B
      have no recorded result in `docs/native-test-checklist.md`; A23 and A24 are next.
- [x] Linux (owner, 2026-11-20): Ubuntu 24.04 virtual machine, all workspace tests pass (340
      passed, 0 failed, 3 ignored), app starts with `cargo tauri dev`, walk-through with no
      problems.
- [x] Name "Vestige" final (owner, 2026-11-20).
- [x] CLI `vestige` and the shared `vestige-session` crate (2026-11-20); native item A25.
- [x] Linux keyring (Secret Service) and Linux clipboard (2026-11-20); native item A26.
- [x] Docs clean-up, privacy wording, new logo and the walkthrough fix (2026-11-18).
- [x] Simple mode v2 batch A (first run, Home, Why?, My plan) and batch B (other pages,
      Advanced filters, Bigger text, readability test, native item A27), 2026-11-21, committed
      locally.
- [x] Readability test on every Simple text, French headroom, My computer reads nothing until
      asked (2026-11-21), committed locally.
- [x] UI v3 design approved; scan safety net (pre-commit hook, loud failures); batch 1 (the
      frame) built, 2026-11-22, committed locally.
- [x] Home redone (one Home, Your information, one Check, password check on the Password
      maker), 2026-11-28, committed locally.
- [x] UI v3 batch 3 and polish (tabs, risk score in both views, Add to my plan), 2026-11-28,
      committed locally.
- [x] UI v3 rough edges fixed, 2026-11-28, committed locally; fresh backup bundle made.
- [x] Phone numbers (offline, every country in libphonenumber's data), 2026-11-28, committed
      locally; fresh backup bundle made.
- [x] Clean a file, phases 1 and 2 (JPEG, PNG, WebP, PDF, Office, ODF), 2026-11-30, committed
      locally; fresh backup bundle made.
- [x] Clean a file, phase 3 (HEIC, MP4, MOV), neutral tracked-change authors, testing rule,
      2026-12-02, committed locally; fresh backup bundle made.
- [x] Polish and quality pass (sizes, Simple text sizes, names, French plurals, Clean a file
      responsiveness), 2026-12-02, committed locally; fresh backup bundle made.
- [x] Owner's decisions after the polish pass (leak, Clean a file labels, full usernames on
      found profiles, Menu button) and the traffic design, 2026-12-05, committed locally.
- [x] Traffic and Firewall on My computer, phases 1 to 4 (Windows spike, live list, Linux
      bytes, activity timeline, read-only firewall), 2026-12-05, committed locally.
- [x] Windows firewall reader (`windows-registry`), Traffic opt-ins (phase 5) and expert-mode
      detection with its opt-in, 2026-12-06, committed locally.
- [x] Packet capture, expert mode (`crates/capture`, `libloading`, own parsers), demo marker
      and screenshot guard, 2026-12-06, committed locally.
- [x] Final audit (independent review, fixes, Undo on removal), WebView2 investigation, docs
      refresh, Download section, release workflow and checklist to 1.0.0, 2026-12-06,
      committed locally.
- [x] Final quality pass (privacy audit of a fresh clone, QA in the real window, fixes) and
      history rewrite 3, 2026-12-06, committed locally; backup bundles made.
- [x] First run in one screen, universal texts and privacy rights, Learn catalogue (72
      entries, 60 drafts for review), 2026-12-11, committed locally; backup bundle made.
- [x] Learn published (71 entries, no drafts) and polished; My computer Dashboard (two-way
      chart, Where it goes with a bundled map, Services, What happened, Get more detail),
      2026-12-11, committed locally; backup bundle made.
- [x] Data refreshed (DB-IP December 2026, libphonenumber v9.0.45 with `rlibphonenumber`
      2.2.18, WhatsMyName re-checked unchanged) and version 1.0.0, 2026-12-11, committed
      locally; backup bundle made. New private repository is `origin`; not pushed.
- [x] Repository public (owner, 2026-12-13). Release workflow: five files (installers,
      `vestige-sbom.zip`, `SHA256SUMS.txt`), attestations, notes from the READMEs and the
      CHANGELOG; READMEs say 1.0.0 is out.
- [x] **1.0.0 published** by the owner (2026-12-13); links, checksums and attestations
      checked from outside.
- [ ] **Now:** the rest of `docs/release-checklist.md` (repository settings, SignPath). No push
      until the owner says so.
