# Release checklist: from here to a public 1.0.0

Work through it in order. Nothing is pushed, tagged, published or made public without the
owner's word at that moment; the release workflow only makes a **draft**. Steps marked
**(owner)** are the owner's to do or to approve.

## 1. Native passes (owner)

- [ ] Windows: `docs/native-test-checklist.md`, "Final pass for version 1.0.0" (F1 to F7) and
      Part D (installer).
- [ ] Windows: the My computer Dashboard (A34): Start and Stop, the two-way chart, Worth a
      look, and in Advanced Where it goes (map), Services, What happened and Get more detail
      (the Npcap link's two steps open npcap.com in the browser; nothing else).
- [ ] Windows with Npcap installed: A33 (packet capture), or leave expert mode marked "not yet
      tried with a real library" in the app and the docs.
- [ ] Ubuntu VM session (CLAUDE.md, "Linux VM session"): the final pass, A26, A30 to A34, the
      window-cache measurement, `cargo xtask ci`, and Part D (`.deb` and AppImage from the
      draft release, step 6).
- [ ] Fix what fails; re-run the affected items.

## 2. Data refreshed and pinned

- [x] **DB-IP Lite files and SHA-256 pin** (December 2026 edition, 2026-12-11). Download the current month's country and ASN
      `.mmdb.gz` from DB-IP's pages (accepting their terms), un-gzip, check MD5 and SHA-1
      against the page, replace `crates/dbip-data/data/`, update the file names, `EDITION`
      and the SHA-256 constants in `crates/dbip-data/src/lib.rs`, the table in
      `crates/dbip-data/README.md`, `docs/data-sources.md`, and the edition in the
      `attribution-dbip` / `conn-attribution` messages (fr and en; a test checks they match).
      Re-measure the installer size.
- [x] **Country names** (phone results): after the DB-IP refresh, run
      `cargo run --release -p vestige-connections --example country_names > crates/dbip-data/data/country-names.tsv`.
- [x] **Phone data (libphonenumber)** (v9.0.45 with `rlibphonenumber` 2.2.18, 2026-12-11). Check crates.io for a newer `rlibphonenumber`; if there
      is one, read its change log, run `cargo deny check` and `cargo audit`, and bump the exact
      pin in `crates/phone/Cargo.toml`. Note the libphonenumber version its README names
      ("Used metadata version"). Download that tag of `google/libphonenumber` from GitHub
      (developer step; the app never downloads it), copy `resources/geocoding/en`,
      `resources/geocoding/fr`, `resources/carrier/en`, `resources/timezones/map_data.txt` and
      `LICENSE` unmodified into `crates/phone-data/data/`, regenerate `data/SHA256SUMS`
      (`sha256sum` with two spaces, sorted paths), update `LIBPHONENUMBER_VERSION` and
      `RELEASE_DATE` in `crates/phone-data/src/lib.rs`, `DATA_VERSION` and `DATA_DATE` in
      `app/ui/src/pages/dashboard/phones.rs` (a guard test checks they match), the version in
      `crates/phone/tests/countries.rs`, `crates/phone-data/README.md`, `docs/data-sources.md`
      and NOTICE. Run `cargo test -p vestige-phone -p vestige-phone-data`. If the crate did not
      change, keep the data at the same tag (crate and data must match).
- [ ] **French names of Canada's provinces and territories** (`CANADA_FR` in
      `crates/phone/src/lib.rs`): still as in the Government of Canada's reference data.
- [x] **WhatsMyName** (re-checked 2026-12-11, unchanged): the project is archived; the pinned final dataset (`crates/wmn-data`,
      2026-11-09) stays unless the owner picks a maintained fork (CC BY-SA 4.0, data-only
      crate, reviewed like a new dependency).
- [ ] Remediation cards: sources re-checked, `last_verified` updated where menus changed;
      unverified French steps re-checked.
- [ ] Best practices: each entry re-read on its official page and licence file;
      `last_verified` updated; no entry left as a draft (all reviewed and published by the
      owner on 2026-12-11); `cargo xtask check-practices`.
- [x] World map (`app/ui/data/world-map.tsv`, Natural Earth, public domain): nothing to
      refresh unless a border changes; steps in `docs/data-sources.md`.
- [ ] Known programs (`crates/connections/known-programs.yaml`): sources still valid;
      `cargo xtask check-programs`.

## 3. Version and records

- [x] Version `1.0.0` in the workspace `Cargo.toml` and `app/src-tauri/tauri.conf.json`;
      `cargo check` updates `Cargo.lock`.
- [x] `CHANGELOG.md`: the 1.0.0 section complete and dated; "Nothing has been released yet"
      removed.
- [ ] README (en/fr): the status line says 1.0.0 is ready (2026-12-11); change it to "out"
      when the release is published; the fixed download file names (`Vestige-Setup-x64.exe`,
      `vestige_amd64.deb`, `Vestige-x86_64.AppImage`) match
      the draft's files.
- [x] CLAUDE.md status updated.

## 4. Final checks (local)

- [ ] `cargo xtask ci` (fmt, clippy, all tests) passes on Windows, and in the Linux VM.
- [ ] `cargo deny check` and `cargo audit` pass (known warnings listed in CLAUDE.md).
- [ ] `cargo xtask privacy-scan --history` reports nothing.
- [ ] `cargo xtask release` (installer and built files scanned), then `cargo xtask installer-test`
      (only on a computer without an installed Vestige).
- [ ] `cargo xtask netcheck --seconds 120`, three runs: Vestige 0 connections; results recorded
      in `docs/threat-model.md` (address ranges only).
- [ ] `cargo xtask sbom` (needs `cargo-cyclonedx`): paths neutral, scanned.
- [ ] Docs claim only what was measured: README, PRIVACY, SECURITY, threat model, egress
      (`egress_doc` test), data sources, NOTICE, CLI docs.
- [ ] Commit; fresh backup bundle outside the repository.

## 5. Push and CI (owner)

- [ ] **(owner)** Create a **new, empty, private** GitHub repository (the history was rewritten
      on 2026-12-06; the old repository keeps the old history in its pull-request refs, which
      cannot be deleted). Point `origin` at it and push `main`. The pre-push hook runs the
      history scan. Never fetch from the old repository: that would bring the old history back.
- [ ] **(owner)** Once the new repository holds everything: delete the old repository on
      GitHub, then delete the pre-rewrite backup bundle.
- [ ] CI green on Windows and Linux (fmt, clippy, tests, offline tests, wasm, privacy scan,
      audit, deny, SBOM). Fix what fails, then push again on the owner's word.
- [ ] Optional: run the CI workflow by hand once (`workflow_dispatch`) to run the Windows
      installer job.

## 6. Tag and draft release (owner)

- [ ] Check that the draft's files carry the fixed names and that the README buttons
      (`releases/latest/download/<file>`) download them once the release is published.
- [ ] **(owner)** Tag `v1.0.0` on the commit that passed CI and push the tag. The release
      workflow runs only on `v*` tags.
- [ ] The workflow builds: the Windows installer (with the installer test), the Linux `.deb`
      and AppImage (Ubuntu 22.04), all with `cargo xtask release --auditable` (paths remapped,
      dependency list embedded, built files scanned, the `.deb` and the AppImage unpacked and
      every file inside scanned); the CycloneDX SBOM of the app's crates as one
      `vestige-sbom.zip` (xtask left out); one merged `SHA256SUMS.txt` covering the four other
      files; a **draft** release with exactly those five files, its text made by
      `cargo xtask release-notes <tag>` (the READMEs' Download sections in English and French,
      then the tag's CHANGELOG section; the job fails if the CHANGELOG has no section for the
      tag). Build-provenance attestations, for all five files, only once the
      repository is public: GitHub refuses them on a user-owned private repository, so those
      steps are skipped while it is private (see section 7).
- [ ] Check the draft: exactly the five files; `SHA256SUMS.txt` lists the other four and matches
      (`sha256sum --check`); `cargo audit bin` on the Windows executable lists only the known warnings.
- [ ] Install the draft's files: Windows (SmartScreen as the README describes), Ubuntu VM
      (`.deb` and AppImage, native checklist Part D).
- [ ] Read the generated release notes; the honest limits (unsigned, WebView2
      connections, Linux traffic bytes and packet capture not confirmed if still so).

## 7. Publish and go public (owner)

- [ ] **(owner)** Before making the repository public: `cargo xtask privacy-scan --history`
      once more; review open issues, pull requests and Actions logs for personal details;
      delete leftover branches (Dependabot's included); the old repository is already deleted.
- [ ] **Last step before going public: independent privacy audit of a fresh clone.** Clone the
      repository into a throwaway folder and have a separate reviewer agent that has not seen
      the work check it for anything about the owner or their computer (names, user and
      computer names, paths, emails, network details, software lists, real screenshots or real
      data): every file, the full history of all branches and tags, commit identities, image
      metadata (EXIF, XMP, PNG text), PDF and Office metadata, test fixtures and sample files,
      the SBOM, Cargo metadata, docs, and the built installers and binaries; plus Vestige's own
      Clean a file reading every image and document. Every finding fixed (a history rewrite
      only with the owner's OK, after a backup bundle), then audited again.
- [ ] **(owner)** Make the repository public.
- [ ] **Attestations, before publishing.** Re-run the release workflow for the tag (Actions →
      Release → the tag's run → Re-run all jobs), or move the tag again, so the attestation
      steps run now that the repository is public. Each run deletes older drafts for its tag
      first and makes a fresh one (it stops if that tag is already published); check its files and `SHA256SUMS.txt` again; then
      `gh attestation verify <file> --repo infamous404/Vestige` passes for each installer and
      package.
- [ ] **(owner)** Publish the draft release.
- [ ] Repository settings to turn on once public:
  - Private vulnerability reporting (SECURITY.md points to it).
  - Dependabot alerts and Dependabot security updates (version updates are already set in
    `.github/dependabot.yml`).
  - Secret scanning and push protection.
  - A ruleset for `main`: no force-push, no deletion, CI required before merging.
  - Actions: workflow permissions read-only by default (the workflows ask for what they need);
    allow only the pinned actions the workflows use, or actions from verified creators.
  - Optional: code scanning (CodeQL, free for public repositories).
  - Description, topics and website; turn off the wiki and projects if unused.
- [ ] Check that the README's Download links now open the release.

## 8. Code signing (after going public)

- [ ] **(owner)** Apply to SignPath's free plan for open-source projects (needs a public
      repository with an OSI licence, releases built on GitHub Actions, and the project's
      code-signing policy). Free only (zero-cost rule).
- [ ] Once accepted: a reviewed change to `release.yml` that sends the Windows installer to
      SignPath and attaches the signed file (the owner approves the change and the secrets
      setup; never a paid service). The README's SmartScreen section then changes.

## Notes

- Actions are pinned to full commit SHAs (a guard test checks it). Update a pin deliberately:
  new SHA from the action's release tag, tag in the comment.
- Build tools in the workflows are pinned too: trunk 0.22.1, tauri-cli 2.12.4,
  wasm-bindgen-cli 0.2.130 (and cargo-auditable 0.7.7 for releases), compiled from crates.io
  source with `cargo install --locked` (no prebuilt binaries, no cargo-binstall; a guard test
  checks it). They are built once per system and kept with `actions/cache` under a key that
  names every exact version, saved right after the build (a later failing step keeps them);
  the CI installer job uses the same key, so a manual CI run on `main` fills the cache that
  release tags then restore. A version bump changes the key and builds them once again. Bump them together with
  `docs/development.md`.
- AppImage tools. tauri-bundler 2.10.4 downloads them unless they are already in
  `~/.cache/tauri`, and has no setting for their addresses. The Linux release job therefore
  puts exact copies there first, checked with `sha256sum --check` against the SHA-256 digests
  GitHub publishes for these release files (read on 2026-12-12 through GitHub's public API):

  | File (in `~/.cache/tauri`) | Source | SHA-256 |
  |---|---|---|
  | `AppRun-x86_64` | tauri-apps/binary-releases, tag `apprun-old` (31,552 bytes) | `f30140a43a0a59e46db21bdefdf749b9e9f2c6946e92afabbacf98b8ae73fb4f` |
  | `linuxdeploy-07333c6-x86_64.AppImage` | tauri-apps/binary-releases, tag `linuxdeploy-07333c6`, `linuxdeploy-x86_64.AppImage` (19,810,808 bytes) | `36a2d7e274d12e1050d0e9ecfe11d339ed54720b2bec464c286d53f8b07f5c62` |
  | `linuxdeploy-plugin-appimage.AppImage` | linuxdeploy/linuxdeploy-plugin-appimage, tag `continuous` (2026-06-07 build, 16,529,912 bytes) | `31e9f25d8f6169cd27cf443facf36232f95a47dd890b007adcda375cacc1b098` |

  After the build, the job fails if `~/.cache/tauri` holds any other file than these and
  Tauri's two embedded plugin scripts, which would mean that something was downloaded.
  The appimage plugin has no numbered release with a published digest, so its moving
  `continuous` tag is pinned by content: when upstream rebuilds it, the checksum fails and the
  release stops. Then read the new digest (`api.github.com/repos/linuxdeploy/linuxdeploy-plugin-appimage/releases/tags/continuous`),
  look at what changed, and update `release.yml` and this table together. When tauri-cli is
  bumped, check `src/bundle/linux/appimage/linuxdeploy.rs` in the matching tauri-bundler
  for new file names or a new linuxdeploy tag.
