# vestige-dbip-data: DB-IP Lite databases

This crate carries **one third-party dataset and nothing else**: DB-IP's free "IP to Country
Lite" and "IP to ASN Lite" databases in MMDB format. Vestige uses them, offline, to show the
approximate country and the network owner of the addresses on the My connections page.

## Attribution

**IP Geolocation by DB-IP** (<https://db-ip.com>).

- **Files:** `data/dbip-country-lite-2026-11.mmdb` and `data/dbip-asn-lite-2026-11.mmdb`
- **Source:** <https://db-ip.com/db/download/ip-to-country-lite> and
  <https://db-ip.com/db/download/ip-to-asn-lite>, downloaded once on 2026-11-17 as a developer
  step (`.mmdb.gz` from `https://download.db-ip.com/free/`), then un-gzipped. The app never
  downloads anything.
- **Edition:** November 2026 (DB-IP updates the Lite databases monthly).
- **License:** Creative Commons Attribution 4.0 International (CC BY 4.0),
  <https://creativecommons.org/licenses/by/4.0/>. DB-IP's terms of service
  (<https://db-ip.com/tos.php>) say the paid-licence restrictions do not apply to these free
  downloads, which are under CC BY 4.0.
- **GeoNames:** DB-IP's terms of service say part of its data is sourced from GeoNames
  (<https://www.geonames.org>), under CC BY 3.0
  (<https://creativecommons.org/licenses/by/3.0/>), without saying which files. Vestige shows
  that attribution too.
- **No warranty:** DB-IP provides the data "as is". DB-IP describes the Lite editions as "a
  subset of the full database with reduced coverage and accuracy". Vestige labels every
  result "approximate, never proof".
- **Changes:** none. The `.mmdb` files are byte-for-byte what DB-IP published; their MD5 and
  SHA-1 match the values on DB-IP's download pages.

| File | Size | MD5 (DB-IP's page) | SHA-1 (DB-IP's page) | SHA-256 (pinned by our test) |
|---|---|---|---|---|
| `dbip-country-lite-2026-11.mmdb` | 8,515,063 bytes | `5974b336a7409ec854f67eacd52c2061` | `09eea8433fe3eed71984fd6aac9d8ab3d9ca51f0` | `145ce5dfb812d8de28547e6289bb5c5f8b3df2f1dea21d324d5b575e0431311f` |
| `dbip-asn-lite-2026-11.mmdb` | 9,648,279 bytes | `292c9c1123635127fff445342ddfa3a8` | `b8f3693d20560dcd0ccee556833ad2d362dec951` | `81565a450281c949fc83745f5ec9cfea70b035163b1152b055645884765d153d` |

`tests/unmodified.rs` fails if either file changes.

## How the dataset stays separate from Vestige's code

Vestige's code is licensed MIT OR Apache-2.0. This dataset is CC BY 4.0. It lives in this
data-only crate with its own license field and its own `cargo-deny` exception; Vestige's code
reads it through `maxminddb` (from bytes, never memory-mapped) in `vestige-connections`.

## Refreshing (by hand, before a release)

1. Download the two `.mmdb.gz` files from DB-IP's pages (accepting their terms), un-gzip them,
   check MD5 and SHA-1 against the page.
2. Replace the files in `data/`, update the file names in `src/lib.rs`, `EDITION`, the SHA-256
   constants, this table and `docs/data-sources.md`.
3. Run the tests.
