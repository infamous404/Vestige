# Third-party notices

Vestige's own code is licensed under Apache-2.0 (copyright 2026 infamous404; see LICENSE and NOTICE). It bundles or uses the following
third-party works, each under its own license. Rust crate dependencies and their licenses are
checked by `cargo deny` (see `deny.toml`) and listed in the SBOM attached to each release.

## Inter typeface

- **What:** `app/ui/fonts/InterVariable.woff2`, the UI font, bundled in the app (never loaded
  from the internet).
- **Version:** 4.1, from the official repository <https://github.com/rsms/inter> (tag `v4.1`,
  `docs/font-files/InterVariable.woff2`), unmodified.
- **SHA-256:** `693b77d4f32ee9b8bfc995589b5fad5e99adf2832738661f5402f9978429a8e3`
- **Copyright:** © 2016 The Inter Project Authors.
- **License:** SIL Open Font License 1.1. Full text in `app/ui/fonts/LICENSE-Inter.txt`, which
  ships next to the font in the app. The font may be bundled with software; it may not be sold
  on its own.

## libphonenumber data

- **What:** Google's libphonenumber geocoding, carrier and time-zone files
  (`crates/phone-data/data/`), bundled in the app, read offline.
- **Version:** release v9.0.44 (2026-11-20) of <https://github.com/google/libphonenumber>,
  unmodified; SHA-256 of every file in `crates/phone-data/data/SHA256SUMS`.
- **Copyright:** The Libphonenumber Authors.
- **License:** Apache License 2.0 (`crates/phone-data/data/LICENSE`).
- The phone metadata itself is compiled in from the `rlibphonenumber` crate (Apache-2.0).

## French names of Canada's provinces and territories

- **What:** 13 English and French names (`CANADA_FR` in `crates/phone/src/lib.rs`).
- **Source:** Government of Canada, "Reference data on Canadian Provinces and Territories",
  Treasury Board of Canada Secretariat (open.canada.ca).
- **License:** Contains information licensed under the Open Government Licence – Canada
  (<https://open.canada.ca/en/open-government-licence-canada>).

## WhatsMyName site list

- **What:** `crates/wmn-data/data/wmn-data.json` (and its schema), the list of websites used by
  the optional username check, bundled in the app (never downloaded at runtime).
- **Version:** final dataset of 2026-11-09 (691 sites), from
  <https://github.com/WebBreacher/WhatsMyName>, commit `abcb19d6809f0e963e353819c571133b45b6a106`,
  unmodified. The project is archived.
- **SHA-256:** `a8b8385bee4b4c79f1fcdd458749ec89ba9d8dab94230353d09020b90b436324`
- **Copyright:** © 2015-2026 Micah Hoffman and the WhatsMyName contributors.
- **License:** Creative Commons Attribution-ShareAlike 4.0 International (CC BY-SA 4.0). The
  dataset sits in its own crate under that license, separate from Vestige's Apache-2.0
  code; see `crates/wmn-data/README.md`. Attribution is shown next to username results and in
  Settings → Data sources.

## Natural Earth (world map)

- **What:** `app/ui/data/world-map.tsv`, the world map of My computer's "Where it goes",
  simplified from Natural Earth's 1:110m countries (details in `docs/data-sources.md`).
- **License:** public domain. Made with Natural Earth (naturalearthdata.com).

## Breach and password data

Shown in the app with attribution to the provider that returned it (see `docs/providers.md`):
XposedOrNot, Have I Been Pwned / Pwned Passwords. Their data stays subject to their own terms.

## Design reference

The visual style was inspired by publicly visible digital-footprint dashboards. No third-party
assets, text, logos or code are included; colors were matched by eye and by sampling.
