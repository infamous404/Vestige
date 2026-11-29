# JSON export format (`vestige-export`, schema version 1)

Settings → **Export as JSON** writes the latest result to your Downloads folder as
`Vestige-export-<date>.json` (never replacing an existing file). The file is made on this
computer; nothing is sent anywhere. Machine-readable schema:
[`schema/vestige-export-v1.schema.json`](schema/vestige-export-v1.schema.json) (JSON Schema
2020-12); a test validates every export against it (`crates/report/tests/json_export.rs`).

**Privacy.** Email addresses and usernames are always masked (`j•••@e•••.com`, `s•••`). A
checked password is never in the file, only whether it was found and how often. Public profile
addresses (which contain the username) are included only when you tick "Include my full email
addresses and the addresses of my profiles"; even then, email addresses stay masked in the
JSON file. The file is not encrypted: treat it like the PDF report.

## Top level

| Field | Type | Meaning |
|---|---|---|
| `format` | `"vestige-export"` | Always this value. |
| `schema_version` | `1` | Changes only when a field is removed or changes meaning. Added fields keep the version. |
| `app_version` | string | Vestige version that wrote the file. |
| `exported_on` | `YYYY-MM-DD` or null | Day of the export (no time of day). |
| `demo` | boolean | `true`: made-up example data (demo mode), never yours. |
| `score` | object | `value` 0–100, `level` (`low`, `medium`, `high`), `weights_version` (scoring weights, see `docs/scoring.md`), `as_of` (date the score was computed for). |
| `checks` | object | `breaches_checked_at`, `usernames_checked_at`: Unix seconds, or null if that check never ran. |
| `emails` | array | Per address: `label` (`Email 1`…), `masked`, `breaches` (count), `status` (`checked`, `saved_result` = an earlier saved lookup was used, `not_checked`). |
| `password` | object or null | null when no password was entered; else `checked`, `found`, `times_seen`. |
| `findings` | array | Every scored finding (below). |
| `breaches` | array | Each breach once: `id`, `title`, `date` (`YYYY`, `YYYY-MM` or `YYYY-MM-DD`, or null), `verified`, `data` (kinds of data exposed; unknown provider labels as `{"other": "…"}`). |
| `profiles` | object or null | Latest username check: `dataset`, `checked_at`, `planned`, `checked`, `uncertain` (count of results that could not be confirmed either way), `found` (each: `site`, `category`, `sensitive`, masked `username`, and `url` only with full details). |
| `phones` | array | The user's own phone numbers, worked out offline: `label` (`Phone 1`…), `masked` (`+1 ••• ••• ••23`), `valid`, `country_code`, `region` (ISO code or null), `line_type` (`fixed`, `mobile`, `fixed-or-mobile`, `toll-free`, `premium`, `shared-cost`, `voip`, `personal`, `pager`, `uan`, `voicemail`, `unknown`); with full details also `area` (English name as in the data, or null), `original_carrier` (or null) and `time_zones`. Added after the first schema; older files have none. |
| `plan` | array | Action plan steps in order: `key` (stable), `kind` (`phone` for a phone step: key `phone:pin`, `phone:app-codes` or `phone:dncl`), `resolved`. |

## Findings, stable IDs and confidence

Each finding has an `id` that names *what* was found, not when, so the same finding has the
same ID in every scan. IDs use only `a-z`, `0-9`, `-` and `/`, and never contain an email
address, a username or a profile address.

| ID | Finding |
|---|---|
| `password` | A password you checked is in breach lists. |
| `data/<kind>` | A kind of data exposed in breaches. Kinds: `passwords`, `financial`, `government-id`, `sensitive`, `phone`, `address`, `birth-date`, `name`, `username`, `location`. |
| `breach/<breach-id>` | One of your addresses is listed in this breach. |
| `recent/<breach-id>` | The same breach, scored for how recent it is. |
| `profile/<site>` | A public profile with one of your usernames. |

`<breach-id>` is the provider's breach identifier and `<site>` the site's name, lower-cased
with other characters turned into `-`.

- `factor`: `exposed_data`, `exposed_password`, `recency`, `breach_count`, `public_profiles`
  (see `docs/scoring.md`).
- `confidence`: `confirmed` (a verified breach, a password match, or a confirmed public profile)
  or `unverified` (backed only by breaches the provider has not verified; counted at half
  weight). Uncertain username results are not findings: they are counted in
  `profiles.uncertain`.
- `points`: whole points this finding adds; the points of all findings add up to `score.value`.

## Example (demo mode: made-up data, shortened)

Taken from a real export of the demo example; arrays are cut after a few items.

```json
{
  "format": "vestige-export",
  "schema_version": 1,
  "app_version": "0.1.0",
  "exported_on": "2026-11-18",
  "demo": true,
  "score": { "value": 90, "level": "high", "weights_version": 3, "as_of": "2026-11-15" },
  "checks": { "breaches_checked_at": 1794744000, "usernames_checked_at": 1794744000 },
  "emails": [
    { "label": "Email 1", "masked": "s•••@e•••.com", "breaches": 3, "status": "checked" }
  ],
  "password": { "checked": true, "found": true, "times_seen": 3120 },
  "findings": [
    { "id": "data/passwords", "factor": "exposed_data", "confidence": "confirmed", "points": 14 },
    { "id": "data/phone", "factor": "exposed_data", "confidence": "confirmed", "points": 5 }
  ],
  "breaches": [
    { "id": "exampleshop", "title": "ExampleShop", "date": "2025-03-14", "verified": true,
      "data": ["email_addresses", "passwords", "names", "phone_numbers"] }
  ],
  "profiles": {
    "dataset": "WhatsMyName 2026-11-09", "checked_at": 1794744000, "planned": 632,
    "checked": 632, "uncertain": 2,
    "found": [
      { "site": "ExampleDating", "category": "dating", "sensitive": true, "username": "s•••" }
    ]
  },
  "plan": [
    { "key": "password:leaked", "kind": "leaked_password", "resolved": false },
    { "key": "breach:ExampleShop", "kind": "breached_account", "resolved": false }
  ]
}
```
