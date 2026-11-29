# Data sources bundled with Vestige

Third-party data shipped inside Vestige, where it came from, and the attribution it needs.
(The README's `DATA_SOURCES.md` will be written from this file in the docs step.) Online
services Vestige contacts are listed in `docs/egress.md`.

## DB-IP Lite: IP to Country and IP to ASN

- **Used for:** the approximate country and the network owner (AS number and organisation) of
  the addresses on the My connections page. Read offline; no lookup is ever sent anywhere.
- **Files:** `crates/dbip-data/data/dbip-country-lite-2026-11.mmdb`,
  `crates/dbip-data/data/dbip-asn-lite-2026-11.mmdb` (MMDB, unchanged).
- **Source URLs:** <https://db-ip.com/db/download/ip-to-country-lite>,
  <https://db-ip.com/db/download/ip-to-asn-lite>; files from
  `https://download.db-ip.com/free/dbip-country-lite-2026-11.mmdb.gz` and
  `https://download.db-ip.com/free/dbip-asn-lite-2026-11.mmdb.gz`.
- **Downloaded:** 2026-11-17, once, by a developer (not by the app). Edition: November 2026.
- **Licence:** Creative Commons Attribution 4.0 International (CC BY 4.0),
  <https://creativecommons.org/licenses/by/4.0/>.
- **Attribution DB-IP asks for:** credit to DB-IP.com for the data; for pages that show results,
  a link back, suggested as "IP Geolocation by DB-IP" linking to <https://db-ip.com>. Vestige
  shows it on the My connections page and in Settings → Data sources.
- **GeoNames:** DB-IP's terms of service (<https://db-ip.com/tos.php>) say part of its data comes
  from GeoNames (<https://www.geonames.org>), CC BY 3.0. Vestige shows that attribution as well.
- **Terms read:** <https://db-ip.com/db/lite.php> and the three pages above, on 2026-11-17. The
  terms of service carry no date. They exclude any warranty ("as is") and say the paid-licence
  restrictions (including on redistribution) do not apply to the free CC BY 4.0 downloads.
- **Accuracy:** DB-IP calls the Lite editions "a subset of the full database with reduced
  coverage and accuracy". The country is where the address is located or registered, not who
  owns or controls the server. Vestige says "approximate, never proof".
- **Integrity:** MD5 and SHA-1 of the un-gzipped files match DB-IP's download pages; our own
  SHA-256 is pinned by `crates/dbip-data/tests/unmodified.rs` (table in
  `crates/dbip-data/README.md`).
- **Refresh:** by hand before a release (steps in `crates/dbip-data/README.md`).
- **Size cost** (measured 2026-11-17 with `cargo xtask release`): the two files add 18,163,342
  bytes to the program (`vestige-app.exe` 23,472 KiB → 41,484 KiB) and the Windows installer
  grows from 7,705,759 to 13,851,625 bytes (+6,145,866 bytes, about +5.9 MiB).

## libphonenumber (phone numbers)

- **Metadata** (validity, line type, region, formats): built into the `rlibphonenumber` crate
  2.2.17 (Apache-2.0), libphonenumber metadata v9.0.44.
- **Geocoding, carrier and time-zone files:** `crates/phone-data` (see its README), Google's
  libphonenumber v9.0.44 of 2026-11-20, unmodified, Apache-2.0, SHA-256 checked.
- **Country names:** `crates/dbip-data/data/country-names.tsv`, derived from the bundled DB-IP
  country database (same licence and attribution), by
  `crates/connections/examples/country_names.rs`.
- **French names of Canada's provinces and territories:** Government of Canada, "Reference
  data on Canadian Provinces and Territories" (Treasury Board of Canada Secretariat,
  open.canada.ca, read 2026-11-28), Open Government Licence – Canada.
- Read offline only; never downloaded by the app. Refresh: `docs/release-checklist.md`.

## WhatsMyName

See `crates/wmn-data/README.md` (CC BY-SA 4.0, final dataset of 2026-11-09, unmodified).
