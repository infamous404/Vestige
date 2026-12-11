# Editing the best-practices page

Every entry of the best-practices page lives in one data file:

**`crates/practices/best-practices.yaml`**

You can add, edit or delete entries by hand. No code changes are needed; the app picks up the
file at the next build. Check your changes with:

```bash
cargo xtask check-practices
```

It prints `N entries, all rules met`, or one line per problem. The same rules run in the tests
(`cargo test -p vestige-practices`), so CI refuses a file that breaks them.

## Fields

| Field | Required | What to write |
|---|---|---|
| `id` | yes | Unique, lower case letters, digits and dashes (`keepassxc`). Never reuse an old id for something else. |
| `category` | yes | One of `accounts` (passwords and accounts), `browser`, `messaging-email`, `cloud-files`, `office-creative`, `music-media`, `phone-family` (Android, phones and family), `tv`, `network` (network and DNS), `devices`, `debloat`, `checking-tools`, `rights` (your privacy rights), `learning`. Shown in this order; a category with no entries is hidden. |
| `name` | yes | The name as the project writes it. |
| `purpose` | yes, `en` and `fr` | What it is for, in one or two plain sentences. Never "best" / « meilleur ». |
| `licence` | yes | As written in the project's licence file (`GPL-3.0`), or what applies to a service or site. Read the real licence file. |
| `open_source` | yes | `yes`, `partly`, `no` or `not-applicable` (official sites, guides). |
| `maintenance` | yes, `en` and `fr` | Who maintains it and the latest release or update you saw, with its date. |
| `audit` | yes, `en` and `fr` | Public audits or certifications (firm, year, what was covered), or plainly that none was found. |
| `warning` | no, `en` and `fr` | Shown first, before anything else: risks, what is uploaded or shared, what can go wrong. |
| `changes_device` | no (yes for `debloat`) | `changes_device: true` when it needs ADB, root or administrator rights, or replaces the operating system. The card then starts with "This changes your device; make a backup first." Required for every debloat entry. |
| `platforms` | no | Where it runs: `[windows, macos, linux, android, ios, tv, web]` (`web`: a site or a browser extension). Used by the Platform filter. Leave it out for guides and official sites. |
| `replaces` | no | Well-known products it can replace, as their makers write them: `["Google Photos", "iCloud Photos"]`. Shown on the card ("Replaces: …") and found by the search. |
| `last_activity` | no | `YYYY-MM-DD`: the latest release or change you saw. Never after `last_verified`. Shown in Advanced. |
| `region` | no (yes for `rights`) | `en` and `fr`: the country or region an official source covers (`European Union (GDPR)`). Shown on the card. |
| `url` | yes | The page the "Open the page" button opens: `https://`, no tracking parameters (`utm_…`, `fbclid`…). |
| `url_fr` | no | The French page, when there is one. |
| `source` | yes, at least one | The official pages you read to check the facts (licence file, release page, audits page). |
| `last_verified` | yes | `YYYY-MM-DD`, the day you read those sources. |
| `draft` | no | `draft: true` keeps the entry **out of the app on your real data** while you review it. Delete the line to publish it. `cargo xtask check-practices` lists the drafts. |

French text uses typographic apostrophes (’) and a non-breaking space before a colon. If a
value contains `: ` (colon and space), put it in double quotes.

## Drafts

An entry with `draft: true` follows every rule like the others but is never shown on your real
data. Development builds and throwaway folders (`cargo xtask demo`) show drafts, each marked
"Draft: waiting for review", so you can read them on the real page. When you are happy with
one, delete its `draft: true` line (or delete the whole entry). The check prints, for example,
`5 draft(s), shown only in development builds and throwaway folders: firefox, …`. On
2026-12-11 the owner reviewed every draft: all were published except Chrome Safety Check,
which was removed, so the file has no draft now.

## Rules

- No entry without a source and a date. If you cannot verify something, leave the entry out.
- No affiliate links, no sponsors, no referral codes.
- Never "best" without criteria: the page's "How we choose" box gives the criteria.
- How we choose: a real open-source licence, an official link, active maintenance, a good
  reputation (audits, known projects, community) and no known security problem.
- Debloat entries and anything that needs ADB, root or administrator rights: `changes_device:
  true` and what can go wrong in `warning`; only well-known, maintained tools; never tell people
  to remove a specific app. Vestige never runs, installs or downloads anything listed.
- "Your privacy rights": official regulators or government pages only, each with its `region`.
- Closed-source tools only by the owner's explicit decision.

## Reviewed and left out (2026-12-11)

Candidates checked against "How we choose" and not added. Add one only after checking again.

| Candidate | Why it was left out |
|---|---|
| prune-debloater (`cyb3rl00m/prune-debloater`) | Debloaters must be well known: created 2026-11-19, about 500 stars, two open issues; by its own table most brands are "tested only with simulated devices". |
| CleanYourTV (`Gathin23/cleanyourtv`) | MIT and very popular, but created 2026-10-17 with no independent review; its main method has an AI coding assistant run commands on your computer and TV, and its README carries tracking links to a sponsor. Look again when it is older. |
| ArtCraft (getartcraft.com, `storytold/artcraft`) | The app is Apache-2.0, but it is a front end for cloud AI models (ArtCraft's own service, Grok, Midjourney, Sora): prompts and images leave the computer, and its services repository has no licence file. Not a privacy replacement. |
| Melo (`aarush-io/melo`) | Created 2026-11-13; an unofficial YouTube Music and Spotify client, and its README shows a live "listening now" count from the developer's server. |
| ytm-rs (`grapedjuice/ytm-rs`) | Created 2026-10-06; an unofficial YouTube Music client that can keep your Google sign-in to play your library. Look again when it is older. |
| SmartTube (`yuliskov/SmartTube`) | Known security problems: malware in builds in November 2025, and an open report (issue 5333) that its release signing key is reachable from GitHub. |
| privacy.sexy | No release since 2025-03-13. |
| Australia's OAIC rights page | Its site refused automated reading on 2026-12-11, so the page could not be checked. |

## Example entry

```yaml
- id: example-tool
  category: accounts
  name: Example Tool
  purpose:
    en: Keeps your passwords in an encrypted file on your computer.
    fr: Garde vos mots de passe dans un fichier chiffré sur votre ordinateur.
  licence: GPL-3.0
  open_source: yes
  maintenance:
    en: Community project. Version 1.2.0 was released on 2026-10-01.
    fr: Projet communautaire. La version 1.2.0 est sortie le 2026-10-01.
  audit:
    en: No independent security audit found.
    fr: Aucun audit de sécurité indépendant trouvé.
  url: https://example.org/
  url_fr: https://example.org/fr/
  source:
    - https://example.org/LICENSE
    - https://example.org/releases
  last_verified: 2026-11-17
```

## How links open

The window never opens a link by itself. "Open the page" first shows which site the link leads
to and that it leaves Vestige; only "Open in my browser" asks Vestige to hand that entry's
`url` (or `url_fr`) to your default browser. The window sends only the entry's `id`, so a link
that is not in this file can never be opened. Vestige itself makes no connection; your browser
does.
