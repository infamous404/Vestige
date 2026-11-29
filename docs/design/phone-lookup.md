# Phone number lookup: design

Status: **built** (2026-11-28). The owner's decisions changed three things from the design below:

- **Library: `rlibphonenumber` =2.2.17, not `phonenumber`.** `phonenumber` 0.3.10 brought
  `heapless` 0.7 (9 "unsound" advisories, RUSTSEC-2026-0574 to 0582) and `atomic-polyfill`
  ("unmaintained", RUSTSEC-2023-0089) through `postcard`'s default features, and `cargo deny`
  failed. `rlibphonenumber` passed `cargo deny` and `cargo audit` with no new warning. Its
  metadata is libphonenumber v9.0.44, so Google's files are pinned to **v9.0.44** (2026-11-20).
  - Shipped in the app (new): rlibphonenumber, dashmap 5.5.3, hashbrown 0.14.5, fast-cat,
    prost 0.14.6, strum 0.26.3, zeroes_itoa. Build time only (new): rlibphonenumber_macro,
    prost-build, prost-derive, prost-reflect, prost-types, protox, protox-parse, logos (0.15,
    0.16), logos-codegen, logos-derive, miette, miette-derive, beef, multimap, csv, csv-core,
    xml, uniprops-gen, strum_macros 0.26, unicode-width 0.1.
  - Its build code (read before use): `build/rust_build.rs` compiles two bundled `.proto` files
    with the pure-Rust `protox` (no `protoc`) and generates Unicode tables with `uniprops-gen`
    from its bundled `UnicodeData.txt`; the macro crate's build script copies two bundled files
    into Cargo's build folder. Nothing is downloaded, no other program runs, nothing is written
    outside Cargo's build folder.
  - It traces numbers through the `log` crate: Vestige installs no `log` logger and compiles
    every `log` macro out (`max_level_off`); a guard test checks both.
- **French names:** a reviewed table for Canada's 13 provinces and territories only, from the
  Government of Canada's "Reference data on Canadian Provinces and Territories" (Treasury Board
  of Canada Secretariat, open.canada.ca, Open Government Licence – Canada, read 2026-11-28).
  Joined names (`Nova Scotia/Prince Edward Island`) get each part's official name; city names
  stay as in the data.
- **Numbers without `+`** are read as +1, the field hint says "For other countries, start with
  + and the country code", and the detected country always shows (a number that is not valid
  shows the country of its calling code).
- Added: **"Check a number once, without saving it"** (Advanced), not saved, not in the history,
  no score change.

Confirmed while building:

- `rlibphonenumber` covers valid and possible number (`is_possible_with_reason`), every line
  type, the three formats and the region code.
- `1819|Quebec` is in `geocoding/en/1.txt` (v9.0.44), as are `1418`, `1514`, `1438`, `1367`,
  `1581` and `1873`.
- Plan step sources, read 2026-11-28 (both languages):
  - carrier PIN or port lock: Office of the Privacy Commissioner of Canada, "The SIM card swap
    scam" (2020-03-12), <https://www.priv.gc.ca/en/blog/20200312/> /
    <https://www.priv.gc.ca/fr/blogue/20200312/>;
  - sign-in codes from an app or a security key: Canadian Centre for Cyber Security,
    ITSAP.00.105 (2023-05-23), SMS codes only for low-risk logins because of SIM swapping;
  - National Do Not Call List (Canadian numbers): <https://lnnte-dncl.gc.ca/en/> (free, 31 days
    for telemarketers, exempt callers remain).
  - **Dropped:** "ask for an unlisted number": no official page could be read (the CRTC site
    refuses automated reading). US-specific steps (FCC, FTC) dropped for the same reason.
- Google's own example numbers for every region and type (1,128 numbers) read back with the
  same type and region (`crates/phone/tests/examples.rs`); regions that share a calling code
  read as the main region for numbers that belong to the whole plan (for example a Canadian
  toll-free number reads as US), as libphonenumber itself does.
- French "type and place" sentence changed to « C’est un numéro cellulaire. Lieu : Québec,
  Canada. »: « de Québec » read as the city, and province names take different articles
  (du Québec, de l’Ontario, de la Colombie-Britannique).
- Ascension Island (`AC`) and Tristan da Cunha (`TA`) have no name in the DB-IP table: the app
  shows the code.

Goal: you add **your own** phone number to "Your information" on Home (the reserved Phone type)
and see everything the number itself reveals. It is worked out **fully offline**: nothing is ever
sent, the Network ledger ("Requests sent") stays empty, and offline mode does not block it.

This is the same engine the later "Check something I received" hub (roadmap step 2) will use for
a number someone called you from. That hub is not part of this step.

## 1. Data source

Google's libphonenumber (Apache-2.0) has two kinds of data:

- **Core metadata** (`resources/PhoneNumberMetadata.xml`): number ranges per country. This is
  enough for valid or not, possible or not, line type and the three formats. Turning it into these
  answers takes a lot of rules and regular expressions, so we should not rewrite that ourselves.
- **Extra data, as plain text files** (`prefix|value`, one per line, Apache-2.0 header):
  - `resources/geocoding/<lang>/<country code>.txt`: area or city by prefix;
  - `resources/carrier/<lang>/<country code>.txt`: the carrier the range was **first given to**;
  - `resources/timezones/map_data.txt`: IANA time zones by prefix.

### What exists in Rust (read on 2026-11-28, crates.io and the projects' own pages)

| | `phonenumber` (whisperfish) | `rlibphonenumber` (vloldik) | Bundle the data ourselves |
|---|---|---|---|
| Licence | Apache-2.0 | Apache-2.0 | Apache-2.0 (Google's files) |
| Latest | 0.3.10+9.0.33, 2026-07-02 | 2.2.17, 2026-11-23 | v9.0.44, 2026-11-20 |
| Age, use | since 2017, about 15.4 M downloads | since 2025-07, about 275 k downloads | — |
| Metadata | libphonenumber 9.0.33 (from the version string) | 9.0.44, updated by its own CI | whatever tag we pin |
| Geocoding, carrier, time zones | **no** (only the core XML is built in; `carrier.rs` is only a type) | **no** (no such module) | yes, if we write the lookup |
| Package size | 2.27 MB | 194 kB | about 7.3 MB of text (below) |
| Dependencies | always compiled: either, fnv, nom 7, once_cell, postcard, quick-xml (≤ 0.41), regex, regex-cache, serde, serde_derive, strum, thiserror 2 | dashmap 5, fast-cat, itoa, log, prost, rlibphonenumber_macro, rustc-hash, strum 0.26, thiserror 1, zeroes_itoa; build: prost-build, protox, uniprops-gen | none |

Also found, not recommended: `phonenumber-rs` (2026-07, about 5 k downloads, says it *extends*
geocoding to 40 more countries: that data is not Google's and has no stated source),
`libphonenumber` (oxidestack, 409 downloads, partial port), `phonelib` (MIT, no stated
libphonenumber data).

**No Rust crate ships the geocoding, carrier or time-zone data.** Whatever we pick for the core,
those three come from Google's files and a small lookup of our own.

### Recommendation

1. **Core: `phonenumber` =0.3.10+9.0.33**, with no other features. Reasons: oldest and most used,
   plain Rust (no protobuf compiler at build time), same licence. Its metadata is older (9.0.33,
   July 2026) than Google's latest; a number range opened since then may show as "not valid".
   Advanced shows the data date so this is honest. `rlibphonenumber` is newer and smaller but is
   16 months old, brings a protobuf toolchain into the build, and has one main author.
2. **Extra data: bundled unmodified in the same new crate**, `crates/phone`
   (`vestige-phone`, Apache-2.0 like the rest of the code, so no licence split is needed, unlike
   DB-IP and WhatsMyName). Files are pinned to **the same libphonenumber tag as the crate's
   metadata** (v9.0.33) so prefixes and ranges agree. A SHA-256 of every file is checked by a test.
   The lookup is std only: longest matching prefix, read from `include_str!` text.
3. Which files:
   - `geocoding/en/*.txt` (151 files, 6.54 MB at v9.0.44) and `geocoding/fr/*.txt` (13 files,
     20 kB);
   - `carrier/en/*.txt` (206 files, 658 kB);
   - `timezones/map_data.txt` (85 kB).
   About 7.3 MB added to the program before installer compression. Smaller choice the owner can
   pick: leave out carrier (-0.66 MB) or keep only some countries. I recommend all countries: a
   user anywhere gets the same honest answer.

### New dependencies (to approve)

- `phonenumber` =0.3.10+9.0.33.
- Brought in by it that are **not yet in `Cargo.lock`**: `postcard`, `regex-cache` (and its
  `lru-cache`, `linked-hash-map`, `oncemutex`), `strum` + `strum_macros`, plus postcard's own
  small dependencies. Already in the lock: either, fnv, nom 7.1.3, once_cell, quick-xml 0.41.0,
  regex, serde, serde_derive, thiserror 2. The exact list, licences and `cargo deny` / `cargo
  audit` results come in the build report, after a `cargo tree` on approval.
- No `unsafe`, no network, no new system library, Windows and Linux alike.

To confirm in the first build step (not checked from the README): the crate's call for "possible
number" (libphonenumber's `isPossibleNumber`). If it has none, "possible" is shown only as the
length check the metadata gives, and labelled so.

### Facts found in the data that shape the design

- **French place names do not exist for +1.** `geocoding/fr` has 13 files, none for North
  America (`fr/1.txt` does not exist). For a Canadian number the French view gets
  "Ontario" and "Toronto, ON" from the English file. Proposal: show place names as the data gives
  them (they are names, and we do not translate data ourselves), with the note « Nom du lieu tel
  qu’il figure dans les données ». Owner's choice (question 2): a small reviewed table of
  province and state names in French.
- **No carrier data for Canada or the mainland US.** `carrier/en/1.txt` covers only Caribbean and
  Pacific NANP ranges (numbers move freely between carriers there). For a Canadian number the
  carrier line says "Not in the data for this country". Many other countries have it (for
  example France, `carrier/en/33.txt`).
- **Area data is at two levels for +1**: `1418|Quebec` (province) and `1418226|Saint-Georges, QC`
  (city of the exchange). It is where the range was **given out**, not where the person lives.
- **Line type in Canada and the US is often "landline or mobile"**: the numbering plan does not
  separate them, and libphonenumber says so (`FIXED_LINE_OR_MOBILE`). We show exactly that.
- **Time zones** are IANA names (`1418|America/Toronto`). One number can have several.

### Refreshing the data (release checklist step)

To add to `docs/release-checklist.md`, next to the DB-IP refresh:

> **Phone data.** Check crates.io for a newer `phonenumber`. If there is one, read its change
> log, bump the exact pin, and note the libphonenumber version in its version string
> (`+9.0.xx`). Download the matching tag of `google/libphonenumber` (the release zip from
> GitHub, a developer step; the app never downloads it), copy `resources/geocoding/en`,
> `resources/geocoding/fr`, `resources/carrier/en` and `resources/timezones/map_data.txt`
> unmodified into `crates/phone/data/`, update `crates/phone/data/SOURCE.md` (tag, date, URL)
> and the SHA-256 list, run `cargo test -p vestige-phone`, `cargo deny check`, `cargo audit`.
> If the crate did not change, leave the data at the same tag (crate and data must match).

## 2. What Vestige shows

Only what the data supports. Everything is worked out in Rust; the window gets display data only.

| Field | Source | Simple | Advanced | Honest label |
|---|---|---|---|---|
| Valid | core | as part of the sentence | yes / no | "Valid number" / "Not a valid number in Vestige's data" |
| Possible | core | — | yes / no | "Possible length for this country" |
| International format | core | — | masked; "Show the full number" | `+1 514-555-0123` |
| National format | core | — | masked; same button | `(514) 555-0123` |
| E.164 | core | — | masked; same button | `+15145550123` |
| Country | core (region code) | yes | yes | country name from our own fr/en list of region codes (already needed: check the existing country names used by My computer first) |
| Area | geocoding | province or state level | most precise level | "Area where the number was given out (not where you live)" |
| Line type | core | yes | yes | Mobile, Landline, Landline or mobile, Toll-free, Premium rate, Shared cost, Internet phone (VoIP), Personal number, Pager, Voicemail, Unknown |
| Original carrier | carrier | — | yes, or "Not in the data for this country" | "Original carrier: the number may have moved to another one" |
| Time zones | timezones | — | yes, IANA names | "Time zone(s) of this number range" |
| Data date | `SOURCE.md` | — | yes | "Phone data: libphonenumber 9.0.33 (July 2026)" |
| What someone can learn | rules + Explainer | short (2 sentences) | full | see wording |
| Plan steps | rules | "Add to my plan" | same | official sources only |

Not shown, ever: anything about the person (the data has no names), a map, the full number in
Simple.

### "What someone can learn from this number"

Built by rules in `vestige-core` (no I/O) and worded through the `Explainer` (new
`Subject::PhoneReveals`, plus lines through `explain_lines`), so the PDF, the CLI and a later
local helper use the same text. Parts, in this order, each only when the data has it:

1. Type and place: "This is a mobile number from Quebec, Canada."
2. What it does not show: "The number itself does not show your name or address."
3. The real risk: "But many sites and lists link numbers to names. Anyone who has it can call or
   text you."
4. Mobile only: "A mobile number is also used to receive sign-in codes. Protect it at your
   carrier."

Simple shows parts 1 and 2 (the short version, like the short summary) and "Show more";
Advanced shows all.

### Plan steps

Offered with an "Add to my plan" button on the phone result (the same pattern the owner approved
for a leaked password), never added silently, and only for the type of number that needs them.
Each step must have an **official page read before it ships**; a step with no official page is
not built. Candidates (sources to find and read in the build step):

| Step | For | Official sources to look for |
|---|---|---|
| Ask your carrier for an account PIN or port-out protection | mobile, landline or mobile | Canadian Anti-Fraud Centre, CRTC; FCC for the US |
| Use an app or a security key for sign-in codes, not text messages, where you can | mobile, landline or mobile | Canadian Centre for Cyber Security |
| Ask for your number to be unlisted in the phone book | landline, landline or mobile | CRTC; the carrier's own page is not enough |
| Register on the National Do Not Call List | Canadian numbers | CRTC (lnnte-dncl.gc.ca); FCC/FTC list for US numbers |

Steps use stable keys (`phone:pin`, `phone:sms-codes`, `phone:unlisted`, `phone:dncl`) and the
existing remediation card format (fr/en, `last_verified`), validated by the schema test. The
setting that remembers an added step holds the step key only, never the number.

## 3. Home integration

- The number is an item of **Your information**: same list, masked, × button, same add field
  with **Phone** now offered in the type choice.
- Input: digits, spaces, `+`, `-`, `(`, `)`, `.`. Without a leading `+`, the number is read as
  North American (+1), and the field help says so ("Start with + and the country code if it is
  not a Canadian or US number"). Stored as E.164 only.
- **Check** does the phone first (instant, local), then emails, then saved usernames, as today.
  The check button's reason line: `home-why-empty` becomes "Add an email address, a username or
  a phone number first." Offline mode does not block the phone part. A profile with only a phone
  number can be checked offline.
- Results look like email results: one block per number under the result card, with the masked
  number as its title. Simple: type, country, area (province level), the short sentence, "Add to
  my plan". Advanced: every field of the table above, the carrier and time zones, "Show the full
  number" (fetches the three formats from Rust on click and hides them again on leaving Home).
- **Score: unchanged** (owner's default kept). Why: there is no leak data for a number, only
  facts that are the same for everyone with that kind of number; the score is built from what
  leaked (`docs/scoring.md`), and scoring a number would only punish someone for typing it in.
  Its plan steps can still be added. The "Why?" panel says "Phone numbers do not change the
  score: there is no leak data for them."
- History keeps nothing about phones (not even a count): the result is worked out again at every
  Check from the saved number.
- Demo mode: one fictional number (`+1 514-555-0123` style, a reserved fictional range) with a
  fixed result; never the real list.

### Sketches

Before a check, Simple (Advanced adds group headings and the one-off link, as today):

```
│   ┌ Your information ────────────────────────────────────────────┐   │
│   │ Vestige checks these for you. They stay on this computer.    │   │
│   │ Email 1 (n•••@e•••.com)  ×   sample_user  ×                  │   │
│   │ Phone 1 (+1 ••• •••-••23)  ×                                 │   │
│   │ (Email|Username|Phone)  [ +1 514 555 0123      ] [ Add ]     │   │
│   │ Start with + and the country code if it is not a Canadian    │   │
│   │ or US number.                                                │   │
│   │ [  Check  ]                                                  │   │
│   │ Phone numbers are read on this computer. Nothing is sent.    │   │
│   └──────────────────────────────────────────────────────────────┘   │
```

After a check, Simple:

```
│   ┌──────────────────────────────────────────────────────────────┐   │
│   │ Some of your information has leaked. A few steps help.       │   │
│   │ ◆ Medium risk     Why?                 [ Risk score gauge ]  │   │
│   └──────────────────────────────────────────────────────────────┘   │
│   ┃ Your next step: …                           [ Show me how ]      │
│   ┌ Phone 1 (+1 ••• •••-••23) ───────────────────────────────────┐   │
│   │ Landline or mobile · Canada · Quebec                         │   │
│   │ This is a landline or mobile number from Quebec, Canada.     │   │
│   │ The number itself does not show your name or address.        │   │
│   │ Show more                              [ Add to my plan ]    │   │
│   └──────────────────────────────────────────────────────────────┘   │
│   ┌ Your information … [ Check ] ┐                                    │
```

After a check, Advanced:

```
│   ┌ Phone 1 (+1 ••• •••-••23) ─────────────────── [ Show the full number ] ┐
│   │ Valid number: yes          Possible length: yes                        │
│   │ International  +1 ••• •••-••23                                         │
│   │ National       (•••) •••-••23                                          │
│   │ E.164          +1•••••••23                                             │
│   │ Country        Canada                                                  │
│   │ Area           Toronto, ON   (where the number was given out)          │
│   │ Line type      Landline or mobile (the data cannot tell for +1)        │
│   │ Original carrier  Not in the data for this country                     │
│   │ Time zone      America/Toronto                                         │
│   │ What someone can learn (4 short lines)                                 │
│   │ Phone data: libphonenumber 9.0.33 (July 2026)     [ Add to my plan ]   │
│   └────────────────────────────────────────────────────────────────────────┘
```

## 4. Privacy

- **Storage**: new table `profile_phones` (E.164, added time) in the encrypted database, schema
  v5; at most 10 numbers (`MAX_PROFILE_PHONES`, same as emails, error `ProfileFull`); removal by
  row id; deleted by "Delete all my data"; test that the number is not readable on disk (like
  `profile_emails_are_encrypted_on_disk`).
- **Masking**: country code and the last two digits only (`+1 ••• •••-••23`), numbered like
  emails ("Phone 1"). Same mask in the window, PDF, JSON export and CLI. The full formats reach
  the window only after "Show the full number" (Advanced), never stored in page state after
  leaving Home. The full number crosses into the window only when the user types it.
- **PDF and JSON**: masked number, country and line type. Area, carrier and time zones only with
  the existing "full details" tick box (an area can point to where someone lives). JSON export
  schema v1 gains an optional `phones` array (schema and `docs/export-format.md` updated).
- **CLI**: `vestige profile add-phone` / `remove-phone` (value from standard input only, like
  emails); `vestige check` and `vestige report` show the masked form; `--full` adds area,
  carrier and time zones.
- **Logs**: never the number, not even masked; `tracing::debug!("add_phone")` only. The phone
  type gets a redacting `Debug`.
- **Network**: no host added; the egress allowlists and `docs/egress.md` do not change; the
  ledger stays empty (test). `vestige-phone` has no HTTP dependency (guard test).
- **Not a lookup of other people**: one profile, your own numbers, capped; no batch input; the
  later "received" hub takes one number at a time and saves nothing.

## 5. Wording

Every text goes through the readability test (Simple texts) and the language rules test.

| Key | English | Français |
|---|---|---|
| `home-type-phone` (exists) | Phone | Téléphone |
| `home-add-phone` | Add a phone number | Ajouter un numéro de téléphone |
| `home-phone-help` | Start with + and the country code if it is not a Canadian or US number. | Commencez par + et l’indicatif du pays si ce n’est pas un numéro canadien ou américain. |
| `home-phone-sent` | Phone numbers are read on this computer. Nothing is sent. | Les numéros de téléphone sont lus sur cet ordinateur. Rien n’est envoyé. |
| `home-why-empty` (changed) | Add an email address, a username or a phone number first. | Ajoutez d’abord une adresse courriel, un nom d’utilisateur ou un numéro de téléphone. |
| `phone-item` | Phone { $n } ({ $masked }) | Téléphone { $n } ({ $masked }) |
| `phone-invalid` | This is not a phone number Vestige can read. | Vestige ne peut pas lire ce numéro de téléphone. |
| `phone-valid` / `phone-not-valid` | Valid number / Not a valid number in Vestige’s data | Numéro valide / Numéro non valide selon les données de Vestige |
| `phone-possible` | Possible length for this country | Longueur possible pour ce pays |
| `phone-format-international` / `-national` / `-e164` | International / National / E.164 | International / National / E.164 |
| `phone-show-full` / `phone-hide-full` | Show the full number / Hide the full number | Afficher le numéro complet / Masquer le numéro complet |
| `phone-country` | Country | Pays |
| `phone-area` | Area | Région |
| `phone-area-note` | Where the number was given out, not where you live. | Là où le numéro a été attribué, pas là où vous vivez. |
| `phone-area-data-name` (fr only shown) | — | Nom du lieu tel qu’il figure dans les données. |
| `phone-type` | Line type | Type de ligne |
| `phone-type-mobile` | Mobile | Cellulaire |
| `phone-type-fixed` | Landline | Ligne fixe |
| `phone-type-fixed-or-mobile` | Landline or mobile | Ligne fixe ou cellulaire |
| `phone-type-fixed-or-mobile-note` | The data cannot tell them apart for this country. | Les données ne font pas la différence pour ce pays. |
| `phone-type-toll-free` | Toll-free | Sans frais |
| `phone-type-premium` | Premium rate | Tarif majoré |
| `phone-type-shared-cost` | Shared cost | Coût partagé |
| `phone-type-voip` | Internet phone (VoIP) | Téléphone par Internet (VoIP) |
| `phone-type-personal` | Personal number | Numéro personnel |
| `phone-type-pager` | Pager | Téléavertisseur |
| `phone-type-voicemail` | Voicemail | Messagerie vocale |
| `phone-type-unknown` | Unknown | Inconnu |
| `phone-carrier` | Original carrier | Fournisseur d’origine |
| `phone-carrier-note` | The number may have moved to another one. | Le numéro a peut-être changé de fournisseur. |
| `phone-carrier-none` | Not in the data for this country | Absent des données pour ce pays |
| `phone-time-zones` | Time zones | Fuseaux horaires |
| `phone-data-date` | Phone data: libphonenumber { $version } ({ $date }) | Données téléphoniques : libphonenumber { $version } ({ $date }) |
| `phone-learn-title` | What someone can learn from this number | Ce qu’on peut apprendre avec ce numéro |
| `phone-learn-place` | This is a { $type } number from { $place }. | C’est un numéro { $type } de { $place }. |
| `phone-learn-no-name` | The number itself does not show your name or address. | Le numéro seul ne montre pas votre nom ni votre adresse. |
| `phone-learn-lists` | But many sites and lists link numbers to names. Anyone who has it can call or text you. | Mais beaucoup de sites et de listes relient les numéros aux noms. Qui l’a peut vous appeler ou vous écrire. |
| `phone-learn-codes` | A mobile number is also used to receive sign-in codes. Protect it at your carrier. | Un numéro cellulaire sert aussi à recevoir des codes de connexion. Protégez-le chez votre fournisseur. |
| `phone-no-score` | Phone numbers do not change the score: there is no leak data for them. | Les numéros de téléphone ne changent pas le score : il n’y a pas de données de fuite pour eux. |
| `phone-add-plan` / `phone-added` | Add to my plan / Added to your plan | Ajouter à mon plan / Ajouté à votre plan |

Grammar note for `phone-learn-place` in French: the type word changes form (« cellulaire »,
« de ligne fixe »); the build uses one full sentence per type rather than gluing words, so both
languages read naturally (Fluent selectors on `$type`).

## 6. Tests planned

- **Unit, `vestige-phone`**: longest-prefix lookup (exact, longer, none); every bundled file
  parses (`prefix|value`, comments skipped); SHA-256 of every data file pinned; the data tag
  matches the crate's `+9.0.xx`; parse with and without `+`; reserved fictional numbers and
  libphonenumber's own example numbers per type give the expected type, country, area,
  carrier-none for +1, carrier present for a French example, time zones; invalid input refused;
  masking keeps only the country code and the last two digits.
- **Unit, `vestige-core`**: the "what someone can learn" rules (which parts appear for each
  type); plan steps only for the types that need them; the score is identical with and without
  phones (property: adding phones never changes `score`).
- **Storage**: `profile_phones` encrypted on disk; schema v4 → v5 migration; cap of 10;
  duplicates refused; Delete all removes them.
- **Flow tests** (`flow_tests.rs`, mock runtime, throwaway folder): add, list masked, check,
  remove, cap; **the ledger is empty after a phone-only check, and no request reaches the mock
  server**; offline mode allows a phone-only check; demo mode uses the fictional number and
  touches no real data; the window payloads never contain the full number except
  `phone_full_formats` after the click; "Add to my plan" stores the step key only.
- **Guards** (`workspace_guard.rs`): `vestige-phone` has no HTTP or network crate; the full number
  never in a `tracing` call; Phone offered in `InfoKind::OFFERED`; the Home guards still hold
  (one Check, reason next to every disabled main button); the phone sentence and notes are not
  hidden behind `<AdvancedOnly>` in Simple.
- **Exports**: JSON schema test with and without phones; PDF text test (masked by default, area
  only with full details); CLI end-to-end (add from standard input, masked report, `--full`).
- **Text**: readability test covers every new Simple text (en ≤ 30, fr ≤ 35 overall); language
  rules test (no banned French terms, no missing or orphan keys, pseudo-locale).
- **Egress**: `egress_guard` and `egress_doc` unchanged (no new host).
- **Native**: new checklist item A30 (Windows and Linux): add a number, Check, Simple and
  Advanced, fr and en, "Show the full number", remove it, Requests sent still 0; `cargo xtask
  netcheck` re-measured.

## 7. Build order (after approval)

1. Add the crate and the data (one commit): `cargo tree`, licences, deny, audit, SOURCE.md,
   SHA-256 test.
2. Core rules, storage v5, commands, CLI, exports.
3. Home and texts, screenshots in the real window (Simple and Advanced, fr and en), checks,
   commit locally, stop for review.

## 8. Questions for the owner

1. Approve `phonenumber` =0.3.10+9.0.33 and the bundled Google data (all countries, about
   7.3 MB), or the smaller choice without carrier data?
2. French place names for +1: show the data's English names with a note (recommended), or add
   a small reviewed French table of province and state names?
3. Numbers without `+`: read as +1 (recommended, the field says so), or always ask for the
   country code?
