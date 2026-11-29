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
- [ ] **Phone data (libphonenumber).** Check crates.io for a newer `rlibphonenumber`; if there
      is one, read its change log, run `cargo deny check` and `cargo audit`, and bump the exact
      pin in `crates/phone/Cargo.toml`. Note the libphonenumber version its README names
      ("Used metadata version"). Download that tag of `google/libphonenumber` from GitHub
      (developer step; the app never downloads it), copy `resources/geocoding/en`,
      `resources/geocoding/fr`, `resources/carrier/en`, `resources/timezones/map_data.txt` and
      `LICENSE` unmodified into `crates/phone-data/data/`, regenerate `data/SHA256SUMS`
      (`sha256sum` with two spaces, sorted paths), update `LIBPHONENUMBER_VERSION` and
      `RELEASE_DATE` in `crates/phone-data/src/lib.rs`, `DATA_VERSION` and `DATA_DATE` in
      `app/ui/src/pages/dashboard/phones.rs` (a guard test checks they match), the version in
      `crates/phone/tests/countries.rs`, `crates/phone-data/README.md` and
      `docs/data-sources.md`. Run `cargo test -p vestige-phone -p vestige-phone-data` (Google's
      example numbers for every region must still read back). If the crate did not change,
      keep the data at the same tag (crate and data must match).
- [ ] **Country names** (phone results): after a DB-IP refresh, run
      `cargo run --release -p vestige-connections --example country_names > crates/dbip-data/data/country-names.tsv`.
- [ ] **French names of Canada's provinces and territories** (`CANADA_FR` in
      `crates/phone/src/lib.rs`): still as in the Government of Canada's reference data.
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
