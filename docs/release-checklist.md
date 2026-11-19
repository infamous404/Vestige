# Release checklist

Work through it before tagging a release. Nothing is pushed or published without the owner's
word; the release workflow only makes a **draft**.

## Data refreshed and pinned

- [ ] **DB-IP Lite files and SHA-256 pin.** Download the current month's country and ASN
      `.mmdb.gz` from DB-IP's pages (accepting their terms), un-gzip, check MD5 and SHA-1
      against the page, replace `crates/dbip-data/data/`, update the file names, `EDITION`
      and the SHA-256 constants in `crates/dbip-data/src/lib.rs`, the table in
      `crates/dbip-data/README.md`, `docs/data-sources.md`, and the edition in the
      `attribution-dbip` / `conn-attribution` messages (fr and en; a test checks they match).
      Re-measure the installer size.
- [ ] WhatsMyName: still the pinned final dataset (`crates/wmn-data`), or a reviewed fork per
      the to-do in CLAUDE.md.
- [ ] Remediation cards: sources re-checked, `last_verified` updated where menus changed.
- [ ] Best-practices entries: each re-read on its official page and licence file;
      `last_verified` updated; `cargo xtask check-practices` passes.
- [ ] Known-programs list (`crates/connections/known-programs.yaml`): sources still valid.

## Checks

- [ ] `cargo xtask ci` (fmt, clippy, all tests) passes.
- [ ] `cargo deny check` and `cargo audit` pass (known warnings listed in CLAUDE.md).
- [ ] `cargo xtask privacy-scan --history` reports nothing.
- [ ] `cargo xtask release`, then `cargo xtask netcheck --seconds 120`: results
      recorded in `docs/threat-model.md` (address ranges only).
- [ ] Native checklist (`docs/native-test-checklist.md`) run on Windows and Linux.
- [ ] `CHANGELOG.md`: the version's section is complete and dated.
- [ ] Version bumped in the workspace `Cargo.toml` and `app/src-tauri/tauri.conf.json`.

## What the release workflow produces (`.github/workflows/release.yml`)

- [ ] Runs only on a version tag (`v*`). Windows installer, and Linux `.deb` and AppImage
      (Ubuntu 22.04 runner), built with `cargo xtask release --auditable` (paths remapped, dependency list
      embedded with cargo-auditable, built files scanned). Check: `cargo audit bin` on the
      executable lists only the known warnings.
- [ ] `SHA256SUMS.txt` (`cargo xtask checksums`), same format as `sha256sum`.
- [ ] CycloneDX SBOM of the whole workspace (`cargo xtask sbom`: runs
      `cargo cyclonedx --format json --all`, replaces the repository path with `/vestige`,
      checks and privacy-scans the files in `target/sbom/`). Run it locally before the first
      push too (`cargo install --locked cargo-cyclonedx`, dev tool only).
- [ ] The Windows installer passes `cargo xtask installer-test` (silent install, files, silent
      uninstall) before anything is attached.
- [ ] Build-provenance attestation for the installers, packages and checksum files
      (`actions/attest-build-provenance`); users can check it with `gh attestation verify`.
- [ ] Draft release reviewed by the owner before anything is published.

## Pending decisions (owner)

- Actions are pinned to full commit SHAs (2026-11-18; a guard test checks it). Update a pin
  deliberately: new SHA from the action's release tag, tag in the comment.
- Code signing: SignPath application once the repository is public.
