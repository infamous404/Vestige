<p align="center"><img src="app/ui/images/vestige-mark.png" width="128" height="128" alt="Vestige logo"></p>

# Vestige

*[Version française](README.fr.md)*

Vestige is a free, open-source desktop app that checks **your own** online exposure and gives
you a plain plan to reduce it. No account, no telemetry, everything stored on your computer,
encrypted. French (Canada) and English (Canada).

**Status:** in development, not released yet. Windows first; Linux is being completed.

## What it does

- **Breach check** for your email addresses (XposedOrNot) and an optional password check
  (Pwned Passwords: only a 5-character part of a scrambled fingerprint leaves your computer).
- **Username check** against the public WhatsMyName site list: every site shows found, not
  found, error or skipped, with a plain reason. Approximate, never proof.
- **Risk score 0–100** where every finding shows the points it adds, and an **action plan**
  with official, step-by-step guides.
- **My connections**: which programs on this computer talk to which servers, with the country
  and network operator from an offline database. Programs show as Known, Not on Vestige's list
  yet, or Take a look (only for a real anomaly), from an editable list of widely used programs
  with official sources. A live snapshot, never saved.
- **Start here** checklist for new users, and a top-bar count of the requests Vestige sent this
  session.
- **Password generator**, **best practices** (trusted tools and official Canadian sources) and a
  **Requests sent** page listing every request Vestige sends.
- **Simple and Advanced views**: plain language by default, technical detail on request.

Vestige is a self-check tool only. It is not for looking up other people.

## Privacy

- Nothing leaves your computer until you press a button that starts a check, and never in
  offline mode. Every request is listed on the Requests sent page.
- What leaves, to whom, and what each service can learn: [docs/threat-model.md](docs/threat-model.md)
  and [docs/egress.md](docs/egress.md). Summary: [PRIVACY.md](PRIVACY.md).
- Local data is in an SQLCipher-encrypted database; its key is in the operating system's
  keychain. "Delete all my data" removes both.
- Measured outbound connections of each release build are recorded in the threat model. The
  window uses Microsoft Edge WebView2 on Windows, which has its own connections; they are
  measured and documented there.
- 100% Rust (backend, interface, build tools). `unsafe` code exists only in `app/webview2`
  (four small, commented calls Tauri does not expose).

## Build

Requires the Rust toolchain pinned in `rust-toolchain.toml`, plus Trunk, the Tauri CLI and
`wasm-bindgen-cli` (versions in `docs/development.md`).

```text
cargo xtask ci          # fmt, clippy, all tests
cargo tauri dev         # run the app (development data folder)
cargo xtask release     # release build without traces of the build machine
```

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

## More

[PRINCIPLES.md](PRINCIPLES.md) (what Vestige promises), [CONTRIBUTING.md](CONTRIBUTING.md) (how to
help), [GLOSSARY.md](GLOSSARY.md) (the words, in plain language), [docs/development.md](docs/development.md)
(quick start for developers).

## Licence and credits

Created by infamous404. Code licensed under the [Apache License 2.0](LICENSE); see
[NOTICE](NOTICE) and [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).

- Breach data: [XposedOrNot](https://xposedornot.com). Its terms require attribution and a
  licence from XposedOrNot for commercial use of its data (the code's licence does not change
  that). The breach provider can be swapped (`docs/providers.md`).
- Site list: [WhatsMyName](https://github.com/WebBreacher/WhatsMyName) by Micah Hoffman and
  contributors, CC BY-SA 4.0, bundled unmodified in its own crate.
- Countries and network owners: IP Geolocation by [DB-IP](https://db-ip.com), CC BY 4.0, bundled
  unmodified; part of DB-IP's data comes from [GeoNames](https://www.geonames.org), CC BY 3.0.
- Font: Inter by The Inter Project Authors, SIL Open Font License 1.1.

Data sources: [DATA_SOURCES.md](DATA_SOURCES.md). Security reports: [SECURITY.md](SECURITY.md).
