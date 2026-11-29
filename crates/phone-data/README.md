# vestige-phone-data: libphonenumber geocoding, carrier and time-zone files

This crate carries **Google's libphonenumber data files and nothing else**. Vestige reads them,
offline, to show what a phone number the user added reveals: the area where it was given out,
the carrier it was first given to, and its time zones (`crates/phone`).

- **Source:** <https://github.com/google/libphonenumber>, release **v9.0.44** (2026-11-20),
  downloaded once on 2026-11-28 as a developer step (the tag's source archive from GitHub). The
  app never downloads anything.
- **Files (unmodified):** `data/geocoding/en/*.txt` (151 files), `data/geocoding/fr/*.txt`
  (13 files), `data/carrier/en/*.txt` (206 files), `data/timezones/map_data.txt`, and the
  project's `data/LICENSE`. About 7.3 MB of text.
- **Licence:** Apache License 2.0 (`data/LICENSE`), copyright The Libphonenumber Authors, the
  same licence as Vestige's code.
- **Checksums:** `data/SHA256SUMS`, checked by `tests/unmodified.rs`.
- **Matches:** the metadata version of the `rlibphonenumber` crate (2.2.17, "Used metadata
  version: v9.0.44"); `crates/phone/tests/countries.rs` checks both together.

What the files do **not** have, and the app says so ("Not in the data for this country"):
French place names for North America (`geocoding/fr` has no `1.txt`), carrier data for Canada
and the mainland US (`carrier/en/1.txt` covers Caribbean and Pacific ranges only), and area files
for many countries (for example France, Malaysia). Canada's 13 provinces and territories get
their official French names from a small table in `crates/phone/src/lib.rs` (Government of
Canada reference data, Open Government Licence – Canada).

Refresh: `docs/release-checklist.md`, "Phone data".
