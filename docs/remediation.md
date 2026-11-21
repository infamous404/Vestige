# Remediation cards and the action plan

## The action plan

Built by `vestige_core::plan::build_plan` from the latest scan result, **only from real
findings** (no placeholder steps), in this order:

1. **A checked password found in breach lists**: always step 1, whatever the score.
2. Accounts at breached services whose **passwords** leaked (most recent first).
3. **Use a password manager** (only if a password leaked somewhere).
4. **Turn on two-step verification** (only if something leaked).
5. The other breached services (most recent first).
6. Confirmed public profiles from the username check (sensitive sites first). Uncertain results
   never become steps.

Each step has a stable key (`password:leaked`, `breach:<id>`, `profile:<site>:<ref>`), so a
"resolved" mark sticks to the same finding across scans. Resolved marks are stored locally in the
encrypted database (`plan_resolved` table) and **never change the score**, which is computed from
scan results alone (tested in `vestige-storage` and `vestige-core`). In demo mode, marks are kept
in memory only.

Opening the plan or a card makes no network call. Help-page addresses are shown as text for the
user to copy.

## Cards

One YAML file per platform in `crates/remediation/guides/`, embedded in the app at build time.
Format: `crates/remediation/schema/guide.schema.json`. Every card has:

- `domains` (matched against breach domains) and `wmn_sites` (WhatsMyName site names, matched
  against confirmed profiles);
- `sources`: the official help pages the steps were checked against, with their language and the
  date they were read;
- `actions`: steps with an English and a French title, text and (when documented) menu path, a
  `verified` flag **per language**, and the sources they rely on;
- `last_verified`: the date of the most recently read source.

### Verification rules

- **Never invent a menu path.** Every path is copied from the platform's official help page, in
  each language from that language's page.
- `verified.en` / `verified.fr` is true only if the step was read on an official page **in that
  language** (CI checks that a verified step cites a source in that language).
- When no official French page exists, the French step shows the English page's labels and is
  marked unverified; the app says so («&nbsp;Non vérifié&nbsp;»). No label is translated by us.
- When an official page could not be read (for example a bot check), the step is unverified in
  both languages and the YAML says where its path came from.
- Menus change often: every card in the app says so and shows the date and the sources.
- Our own explanatory text (the `body`) is written by us, never copied from the help pages.

### Checks (CI)

- `xtask/tests/guides_schema.rs`: every card validates against the JSON schema (both languages,
  a `last_verified` date, HTTPS sources, a source for every step); card site names exist in the
  bundled WhatsMyName list.
- `vestige-remediation` tests: ids match file names, `last_verified` equals the newest source
  date, verified steps cite a source in that language, no domain is in two cards, 10 to 15 cards.

### The 15 platforms (chosen 2026-11-15, approved by the owner)

Chosen from the data: platforms in both XposedOrNot's public breach catalog and the sites the
username check visits, ranked by breach size, plus the biggest breaches whose platforms are not
in WhatsMyName.

| Card | Breach (XposedOrNot) | Username check | French pages |
|---|---|---|---|
| Wattpad | 268M, 2020 | yes | yes |
| Adobe | 152M, 2013 | Adobe Community | yes |
| MyFitnessPal | 144M, 2018 | yes (health: sensitive) | no (unverified in French) |
| Dailymotion | 85M, 2016 | yes | yes |
| Tumblr | 74M, 2013 | yes | yes (2FA and privacy pages found 2026-11-21) |
| SoundCloud | 30M, 2025 | yes | yes |
| Gravatar | 25M, 2020 | yes | no |
| Trello | 15M, 2024 | yes | no |
| Instagram | 6.2M, 2026 | yes | yes (fr_CA) |
| Chess.com | 4.7M, 2026 | yes | no |
| LinkedIn | 286M, 2012 + 2021 scrape | no | yes |
| Deezer | 244M, 2019 | no | yes |
| X (Twitter) | 214M, 2021 scrape + 2022 | no | yes (2FA unverified) |
| Canva | 137M, 2019 | no | yes (fr_ca) |
| Dropbox | 69M, 2012 | no | yes (fr-fr) |

### Adding or updating a card

1. Read the official help pages (English and French) yourself; record each URL, its language and
   today's date in `sources`.
2. Copy menu labels exactly as written. Mark anything not read in a language as unverified.
3. Set `last_verified` to the newest source date, then run `cargo test -p vestige-remediation -p
   xtask`.
