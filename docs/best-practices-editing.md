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
| `category` | yes | One of `accounts`, `browser`, `network`, `messaging-email`, `devices`, `phone-family`, `checking-tools`, `rights-canada`, `learning`, `debloat`. A category with no entries is hidden. |
| `name` | yes | The name as the project writes it. |
| `purpose` | yes, `en` and `fr` | What it is for, in one or two plain sentences. Never "best" / « meilleur ». |
| `licence` | yes | As written in the project's licence file (`GPL-3.0`), or what applies to a service or site. Read the real licence file. |
| `open_source` | yes | `yes`, `partly`, `no` or `not-applicable` (official sites, guides). |
| `maintenance` | yes, `en` and `fr` | Who maintains it and the latest release or update you saw, with its date. |
| `audit` | yes, `en` and `fr` | Public audits or certifications (firm, year, what was covered), or plainly that none was found. |
| `warning` | no, `en` and `fr` | Shown first, before anything else: risks, what is uploaded or shared, what can go wrong. |
| `url` | yes | The page the "Open the page" button opens: `https://`, no tracking parameters (`utm_…`, `fbclid`…). |
| `url_fr` | no | The French page, when there is one. |
| `source` | yes, at least one | The official pages you read to check the facts (licence file, release page, audits page). |
| `last_verified` | yes | `YYYY-MM-DD`, the day you read those sources. |
| `draft` | no | `draft: true` keeps the entry **out of the app** while you review it. Delete the line to publish it. `cargo xtask check-practices` lists the drafts. |

French text uses typographic apostrophes (’) and a non-breaking space before a colon. If a
value contains `: ` (colon and space), put it in double quotes.

## Drafts

An entry with `draft: true` follows every rule like the others but is never shown in the app.
Use it to prepare entries and review them later: when you are happy with one, delete its
`draft: true` line (or delete the whole entry). The check prints, for example,
`5 draft(s), hidden in the app until draft: true is removed: firefox, …`.

## Rules

- No entry without a source and a date. If you cannot verify something, leave the entry out.
- No affiliate links, no sponsors, no referral codes.
- Never "best" without criteria: the page's "How we choose" box gives the criteria.
- Debloat entries: say what can go wrong in `warning`; never tell people to remove a specific
  app. Vestige never runs, installs or downloads anything listed.
- Closed-source tools only by the owner's explicit decision.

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
