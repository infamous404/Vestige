# Data sources bundled with Vestige

Third-party data shipped inside Vestige, where it came from, and the attribution it needs.
The short list is `DATA_SOURCES.md`. Online services Vestige contacts are listed in
`docs/egress.md`.

## DB-IP Lite: IP to Country and IP to ASN

- **Used for:** the approximate country and the network owner (AS number and organisation) of
  the addresses on My computer (Connections and Traffic). Read offline; no lookup is ever sent anywhere.
- **Files:** `crates/dbip-data/data/dbip-country-lite-2026-12.mmdb`,
  `crates/dbip-data/data/dbip-asn-lite-2026-12.mmdb` (MMDB, unchanged).
- **Source URLs:** <https://db-ip.com/db/download/ip-to-country-lite>,
  <https://db-ip.com/db/download/ip-to-asn-lite>; files from
  `https://download.db-ip.com/free/dbip-country-lite-2026-12.mmdb.gz` and
  `https://download.db-ip.com/free/dbip-asn-lite-2026-12.mmdb.gz`.
- **Downloaded:** 2026-12-11 by a developer (not by the app; first edition 2026-11-17). Edition:
  December 2026. SHA-256: country
  `83d74f5ddede7aa8a842e4025318f5428e06db969593a9210b92c80b17c09c1d`, ASN
  `c9d3c3f57a9dc394e754094f5ff8d596857066efd4a5a862afe817bc97b98f66`.
- **Licence:** Creative Commons Attribution 4.0 International (CC BY 4.0),
  <https://creativecommons.org/licenses/by/4.0/>.
- **Attribution DB-IP asks for:** credit to DB-IP.com for the data; for pages that show results,
  a link back, suggested as "IP Geolocation by DB-IP" linking to <https://db-ip.com>. Vestige
  shows it on My computer and in Settings → About.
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
  2.2.18 (Apache-2.0), libphonenumber metadata v9.0.45.
- **Geocoding, carrier and time-zone files:** `crates/phone-data` (see its README), Google's
  libphonenumber v9.0.45 of 2026-12-04 (downloaded 2026-12-11; source archive SHA-256
  `8d852f586cf0288cc3fefae45301c9b97e50d6d4158882a021217ec9c344ab52`), unmodified, Apache-2.0,
  SHA-256 of every file in `crates/phone-data/data/SHA256SUMS`.
- **Country names:** `crates/dbip-data/data/country-names.tsv`, derived from the bundled DB-IP
  country database (same licence and attribution), by
  `crates/connections/examples/country_names.rs`.
- **French names of Canada's provinces and territories:** Government of Canada, "Reference
  data on Canadian Provinces and Territories" (Treasury Board of Canada Secretariat,
  open.canada.ca, read 2026-11-28), Open Government Licence – Canada.
- Read offline only; never downloaded by the app. Refresh: `docs/release-checklist.md`.

## Natural Earth (world map)

- **What:** `app/ui/data/world-map.tsv`, the map of "Where it goes" on My computer
  (Dashboard). One line per country: its ISO 3166-1 alpha-2 code and one SVG path.
- **Source:** Natural Earth's 1:110m Admin 0 countries,
  `geojson/ne_110m_admin_0_countries.geojson` of the official repository
  <https://github.com/nvkelso/natural-earth-vector>, downloaded once on 2026-12-11 as a
  developer step (SHA-256
  `6866c877d39cba9c357620878839b336d569f8c662d3cfab4cb1dbe2d39c977f`).
- **Licence:** public domain (<https://www.naturalearthdata.com/about/terms-of-use/>). No
  credit is required; Vestige says "Map: Natural Earth (public domain)" under the map.
- **How it was made:** country code from `ISO_A2_EH`; Antarctica left out; outer ring of each
  polygon only; longitude -180 to 180 and latitude 84 to -58 projected flat (2.5 units per
  degree, viewBox `0 0 900 355`); Douglas-Peucker simplification at 0.7 units; whole units
  and relative moves. 174 countries, about 25 kB. Very small countries (for example
  Singapore) are not in the 1:110m file; the list next to the map names every country.
- Drawn offline only; the app never downloads map data. Refresh: not needed (borders change
  rarely); if ever, redo the steps above from the same file.

## WhatsMyName

See `crates/wmn-data/README.md` (CC BY-SA 4.0, final dataset of 2026-11-09, unmodified).
Re-checked 2026-12-11: the project is archived, and the three files on its `main` branch have
the same SHA-256 as the bundled copies, so nothing newer exists.
