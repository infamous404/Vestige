# Privacy risk score

Vestige gives you a score from **0 (no exposure found)** to **100 (heavy exposure)**. It is
fully explainable: every point comes from a named finding, and the app shows a one-sentence
reason for each one, in French and English.

> Weights version 3 (2026-11-14): version 2 values plus live public profiles from the username
> check. The sensitive site categories below were approved by the owner on 2026-11-15. Tests
> check that this page and the code agree: change one without the other and the build fails.

## Principles

1. **Every point is explained.** Each point that reaches the score belongs to exactly one
   finding ("Your phone number was exposed in one breach (ExampleShop)…") and shows how many
   points it adds.
2. **Diminishing returns, then caps.** Inside each factor, the first finding counts fully and
   each additional one counts a little less. Each factor has a cap, and the total has a hard
   cap of 100.
3. **More exposure never lowers the score.** Adding a breach, an exposed data type, a more
   recent breach date or an exposed password can only keep the score the same or raise it.
   Property tests check this on thousands of random fake scans.
4. **Only a scan changes the score.** The score is computed from scan results and the scan
   date, and stored with the scan. Marking an action plan step "resolved" does not change it.
   The score changes only after a new scan (or a new check, such as re-checking a password)
   shows something different.
5. **One place for the numbers.** All weights live in `ScoringWeights::DEFAULT` in
   `crates/core/src/scoring/weights.rs`, with a version number stored alongside each score.
6. **Local and deterministic.** No AI and no cloud: the same scan always gives the same score.

## How it is computed

1. **Merge duplicates.** The same breach found for two of your emails, or by two providers,
   counts once (data types are combined; the most recent known date is kept).
2. **Turn findings into items**, grouped in five factors:
   - **Exposed data types**: one item per *kind* of data exposed in at least one breach
     (counted once, however many breaches exposed it). Your email address alone adds nothing
     here: the number of breaches already covers it. Breaches flagged "sensitive" (where being
     a member reveals something private) count as sensitive personal data.
   - **Exposed password**: one item per password found in Pwned Passwords.
   - **Recent breaches**: one item per breach, by its age on the scan date. A breach date with
     only a year is treated as mid-year (July).
   - **Number of breaches**: one item per breach.
   - **Public profiles**: one item per site where the username check *confirmed* a public
     profile (same site for two usernames counts once). Uncertain results add nothing.
   - **Unverified breaches** are never hidden. Every item that only unverified breaches back
     counts at **half weight** (see "Unverified breaches" below).
3. **Diminishing returns.** Items in a factor are sorted by base points, highest first. The
   1st counts at the factor's first percentage, the 2nd at the second, and so on.
4. **Factor cap**, then **hard cap of 100**. Points over a cap are not counted (the app says
   so).
5. **Rounding.** Points are kept to the hundredth (smaller fractions are dropped at each
   step, never added). The final score is rounded (halves round
   up). For the whole-point breakdown, points are distributed by largest remainder so the
   per-finding whole points always add up exactly to the score.

## Weights

<!-- BEGIN weights -->
**Exposed data types**: cap 40, diminishing returns 100%, 75%, 50%, 40%, 30%, 20%, then 10%.

| Data kind | Points | Includes |
|---|--:|---|
| Passwords | 14 | passwords, password hints, security answers, auth tokens |
| Financial data | 14 | card and bank numbers, credit status, transactions |
| Government ID | 14 | SIN/SSN, passport, driver's licence, other IDs |
| Sensitive personal data | 14 | health, sexual orientation, religion, ethnicity, private messages, biometrics, breaches flagged sensitive |
| Phone number | 7 | phone numbers |
| Home address | 7 | physical addresses |
| Date of birth | 7 | dates of birth |
| Name | 3 | names |
| Username | 3 | usernames, messenger IDs |
| IP address / location | 2 | IP addresses, geographic locations |

**Exposed password** (Pwned Passwords): cap 30, diminishing returns 100%, 50%, then 25%.

| Checked password | Points |
|---|--:|
| Seen at least once | 25 |
| Seen 1,000+ times (common) | 30 |

**Recent breaches** (per breach, by age on the scan date): cap 15, diminishing returns 100%, 50%, 25%, then 10%.

| Breach age | Points |
|---|--:|
| Under 1 year | 10 |
| 1 to 2 years | 6 |
| 2 to 4 years | 3 |
| 4 to 8 years | 1 |
| 8 years or more | 0 |
| Date unknown | 0 |

**Number of breaches**: 6 points per breach, cap 20, diminishing returns 100%, 70%, 50%, 35%, 25%, 15%, then 10%.

**Public profiles** (confirmed results only): 2 points per profile, 6 for a sensitive site, cap 15, diminishing returns 100%, 80%, 60%, 40%, then 20%.

**Unverified breaches**: items backed only by unverified breaches count at 50% (marked ½ in the examples).

**Levels**: Low 0–29, Medium 30–59, High 60–100. Hard cap: 100. Weights version: 3.
<!-- END weights -->

Why these numbers:

- **Passwords, financial, government ID and sensitive personal data (14)** weigh the most.
  The first three directly enable account takeover, fraud and identity theft; sensitive data
  (health details, private messages, sexual orientation…) can cause serious harm such as
  blackmail or targeted scams.
- **Phone, home address and date of birth (7)** feed targeted scams, SIM swapping and
  identity checks.
- **Name and username (3), IP address or location (2)** add context for phishing, but are
  rarely harmful alone.
- **Exposed password (25, or 30 if seen 1,000+ times)** is the most actionable risk: a password
  in breach lists *will* be tried against your accounts. A common one alone puts you at Medium.
- **Recency** rewards fresh data, which is far more useful to scammers. Breaches 8+ years old
  add nothing here, though they still count in "Number of breaches".
- **Number of breaches** grows quickly at first, then flattens: being in 10 breaches is worse
  than 3, but not 3 times worse.
- **Public profiles (2, or 6 on a sensitive site)** are public by design, so each one adds
  little; together they let others link your accounts. A profile on a sensitive site (see
  below) reveals something private just by existing, hence 6.

## Public profiles and sensitive sites

The username check uses the WhatsMyName site list (CC BY-SA 4.0, final dataset of 2026-11-09).
Each site answers one of three ways, following the dataset's own rules:

- **Found**: the expected status code *and* the "account exists" text. Counts in the score.
- **Not found**: the expected status code *and* the "no such account" text.
- **Uncertain**: anything else (blocked, rate limited, unreachable, unexpected or ambiguous
  answer). Shown separately, **never counted as found and never as clean**, and adds no points.

A found profile is a lead to verify: someone else may use the same username.

**Sensitive site categories (approved by the owner on 2026-11-15):** a profile counts as sensitive (6
points instead of 2) when the site's category in the dataset is one of:

| Dataset category | Why | Sites checked |
|---|---|---|
| `dating` | Reveals relationship status and intentions. | 12 |
| `xx NSFW xx` (adult) | Reveals sexual interests; a common lever for blackmail. | 36 |
| `health` | Reveals health conditions or concerns. | 9 |
| `political` | Reveals political opinions. | 9 |

"Sites checked" counts the dataset entries Vestige visits: 632 by default, 653 if the user
turns on the sites that put the username in their address. The other 38 of the 691 entries
are never used (they need a POST request, extra headers, plain HTTP, or sit behind a
CAPTCHA-style wall; see `docs/providers.md`).

The dataset declares 21 categories (`archived`, `art`, `blog`, `business`, `coding`, `dating`,
`finance`, `gaming`, `health`, `hobby`, `images`, `misc`, `music`, `news`, `political`, `search`,
`shopping`, `social`, `tech`, `video`, `xx NSFW xx`); `search` has no sites. Considered and left
out:

- **Religion**: there is no religion category, and no site name in the dataset points to one, so
  nothing maps to it. Not added.
- **`finance`** (26 sites, 25 checked): it does not map cleanly to "financial situation". About
  half are creator tipping or donation pages (Patreon, Buy Me a Coffee, Liberapay, Donation
  Alerts, StreamElements...), a few are payment profiles (PayPal.Me, Venmo, Revolut), and the rest
  are trading or investing communities (eToro, TradingView, ADVFN, BiggerPockets...). Not added.
- `shopping`: not sensitive in itself.

The list lives in one place,
`vestige_core::profile::SENSITIVE_CATEGORIES`; changing it changes the score, so it needs a
weights version bump.

## Unverified breaches

Some breaches are not verified by the provider (for example a list of unknown origin). They
are always shown, labelled "unverified" (fr: « non vérifiée »), and one rule applies to them:
**every item that only unverified breaches back counts at half weight** (`unverified_percent`,
50%).

| Factor | Rule for unverified breaches |
|---|---|
| Number of breaches | Each unverified breach counts at half its base points (3 instead of 6). |
| Recent breaches | Each unverified breach counts at half its age points (5 instead of 10 if under a year old). |
| Exposed data types | A data kind seen **only** in unverified breaches counts at half (7 → 3.5). As soon as one verified breach exposes the same kind, it counts in full. |
| Exposed password, public profiles | Not affected (they do not come from breaches). |

If two providers report the same breach and either one marks it verified, it counts as
verified. A provider confirming a breach later can only raise the score, never lower it.

## Levels

| Level | Score | Meaning |
|---|---|---|
| Low | 0–29 | Little exposure, or old exposure of low-risk data. |
| Medium | 30–59 | Real exposure worth acting on (for example recent contact details, or a leaked password). |
| High | 60–100 | Several serious exposures together. Follow the action plan first. |

## Worked examples

All examples use fake data and the scan date 2026-11-15. "Base" is the points before
diminishing returns, "Weight" the percentage applied.

### 1. Nothing found

<!-- BEGIN example:clean -->
No findings: every factor is 0.

**Score: 0 (Low)**. Exact total 0. Example id: `clean`.
<!-- END example:clean -->

### 2. One old breach

A 2014 breach that exposed an email and a (hashed) password.

<!-- BEGIN example:old-breach -->
| Factor | Finding | Base | Weight | Points |
|---|---|--:|--:|--:|
| Exposed data types | Passwords (OldPhotoSite) | 14 | 100% | 14 |
| Exposed data types | *subtotal (cap 40)* | | | **14** |
| Number of breaches | OldPhotoSite (2014-05) | 6 | 100% | 6 |
| Number of breaches | *subtotal (cap 20)* | | | **6** |

**Score: 20 (Low)**. Exact total 20. Example id: `old-breach`.
<!-- END example:old-breach -->

### 3. One recent leak of contact details

A breach from August 2026 with name, home address, date of birth and phone number. The
password check found nothing.

<!-- BEGIN example:recent-leak -->
| Factor | Finding | Base | Weight | Points |
|---|---|--:|--:|--:|
| Exposed data types | Phone number (SampleTravel) | 7 | 100% | 7 |
| Exposed data types | Home address (SampleTravel) | 7 | 75% | 5.25 |
| Exposed data types | Date of birth (SampleTravel) | 7 | 50% | 3.5 |
| Exposed data types | Name (SampleTravel) | 3 | 40% | 1.2 |
| Exposed data types | *subtotal (cap 40)* | | | **16.95** |
| Recent breaches | SampleTravel (2026-08-02): under 1 year | 10 | 100% | 10 |
| Recent breaches | *subtotal (cap 15)* | | | **10** |
| Number of breaches | SampleTravel (2026-08-02) | 6 | 100% | 6 |
| Number of breaches | *subtotal (cap 20)* | | | **6** |

**Score: 33 (Medium)**. Exact total 32.95. Example id: `recent-leak`.
<!-- END example:recent-leak -->

### 4. Typical: three breaches and a leaked password

Three breaches of different ages, one of them unverified (DemoForum), and a reused password
seen 3,120 times in breach lists. The unverified breach and the data only it exposed
(username, IP address) count at half weight, marked ½.

<!-- BEGIN example:typical -->
| Factor | Finding | Base | Weight | Points |
|---|---|--:|--:|--:|
| Exposed data types | Passwords (ExampleShop) | 14 | 100% | 14 |
| Exposed data types | Phone number (ExampleShop) | 7 | 75% | 5.25 |
| Exposed data types | Home address (SampleTravel) | 7 | 50% | 3.5 |
| Exposed data types | Date of birth (SampleTravel) | 7 | 40% | 2.8 |
| Exposed data types | Name (SampleTravel, ExampleShop) | 3 | 30% | 0.9 |
| Exposed data types | Username (DemoForum (unverified)) ½ | 1.5 | 20% | 0.3 |
| Exposed data types | IP address / location (DemoForum (unverified)) ½ | 1 | 10% | 0.1 |
| Exposed data types | *subtotal (cap 40)* | | | **26.85** |
| Exposed password | Password seen 3,120 times (common) | 30 | 100% | 30 |
| Exposed password | *subtotal (cap 30)* | | | **30** |
| Recent breaches | SampleTravel (2026-08-02): under 1 year | 10 | 100% | 10 |
| Recent breaches | ExampleShop (2025-03-14): 1–2 years | 6 | 50% | 3 |
| Recent breaches | DemoForum (unverified) (2019): 4–8 years ½ | 0.5 | 25% | 0.12 |
| Recent breaches | *subtotal (cap 15)* | | | **13.12** |
| Number of breaches | SampleTravel (2026-08-02) | 6 | 100% | 6 |
| Number of breaches | ExampleShop (2025-03-14) | 6 | 70% | 4.2 |
| Number of breaches | DemoForum (unverified) (2019) ½ | 3 | 50% | 1.5 |
| Number of breaches | *subtotal (cap 20)* | | | **11.7** |
| Public profiles | ExampleDating (sensitive) | 6 | 100% | 6 |
| Public profiles | ExampleSocial | 2 | 80% | 1.6 |
| Public profiles | SampleCode | 2 | 60% | 1.2 |
| Public profiles | *subtotal (cap 15)* | | | **8.8** |

**Score: 90 (High)**. Exact total 90.47. Example id: `typical`.
<!-- END example:typical -->

What the dashboard says for this example:

<!-- BEGIN reasons:typical:en-CA -->
Risk score: 90/100 (High)

- **Exposed data types** (+26.85)
  - +14 – A password, password hint or security answer linked to your email leaked in one breach (ExampleShop). Attackers try leaked passwords on other sites.
  - +5.25 – Your phone number was exposed in one breach (ExampleShop). Expect scam calls and texts.
  - +3.5 – Your home address was exposed in one breach (SampleTravel). It makes scams more convincing and can enable mail fraud.
  - +2.8 – Your date of birth was exposed in one breach (SampleTravel). It is often used to verify identity.
  - +0.9 – Your name was exposed in 2 breaches (SampleTravel, ExampleShop). It makes phishing emails more personal and believable.
  - +0.3 – A username of yours was exposed in one breach (DemoForum (unverified)). It can link your accounts across sites. This finding only comes from unverified breaches, so it counts at half weight.
  - +0.1 – Your internet address or location was exposed in one breach (DemoForum (unverified)). It reveals roughly where you are. This finding only comes from unverified breaches, so it counts at half weight.
- **Exposed password** (+30)
  - +30 – A password you checked appears 3,120 times in known breach lists: it is one of the first passwords attackers try. Stop using it everywhere.
- **Recent breaches** (+13.12)
  - +10 – The SampleTravel breach (2026-08-02) is less than a year old. Fresh data is the most useful to scammers.
  - +3 – The ExampleShop breach (2025-03-14) is 1 to 2 years old. The data is still fresh enough to be used.
  - +0.12 – The DemoForum (unverified) breach (2019) is 4 to 8 years old. Older data matters less, but it still circulates. This breach is not verified, so it counts at half weight.
- **Number of breaches** (+11.7)
  - +6 – Your email is in the SampleTravel breach (2026-08-02).
  - +4.2 – Your email is in the ExampleShop breach (2025-03-14).
  - +1.5 – Your email is in the DemoForum (unverified) breach (2019). This breach is not verified, so it counts at half weight.
- **Public profiles** (+8.8)
  - +6 – A public profile on ExampleDating may reveal sensitive information about you.
  - +1.6 – A public profile matching your username was found on ExampleSocial.
  - +1.2 – A public profile matching your username was found on SampleCode.
<!-- END reasons:typical:en-CA -->

<!-- BEGIN reasons:typical:fr-CA -->
Score de risque : 90/100 (Élevé)

- **Types de données exposées** (+26,85)
  - +14 – Des mots de passe, indices ou réponses de sécurité associés à votre courriel ont été exposés dans une fuite (ExampleShop). Les fraudeurs essaient les mots de passe fuités sur d’autres sites.
  - +5,25 – Votre numéro de téléphone a été exposé dans une fuite (ExampleShop). Attendez-vous à des appels et à des textos frauduleux.
  - +3,5 – Votre adresse postale a été exposée dans une fuite (SampleTravel). Elle rend les arnaques plus crédibles et facilite la fraude postale.
  - +2,8 – Votre date de naissance a été exposée dans une fuite (SampleTravel). Elle sert souvent à confirmer l’identité.
  - +0,9 – Votre nom a été exposé dans 2 fuites (SampleTravel, ExampleShop). Il rend les courriels d’hameçonnage plus personnels et crédibles.
  - +0,3 – Un de vos noms d’utilisateur a été exposé dans une fuite (DemoForum (non vérifiée)). Il peut relier vos comptes d’un site à l’autre. Ce constat ne provient que de fuites non vérifiées : il compte pour la moitié des points.
  - +0,1 – Votre adresse Internet ou votre localisation a été exposée dans une fuite (DemoForum (non vérifiée)). Elle révèle approximativement où vous êtes. Ce constat ne provient que de fuites non vérifiées : il compte pour la moitié des points.
- **Mot de passe exposé** (+30)
  - +30 – Un mot de passe que vous avez vérifié apparaît 3 120 fois dans des listes de fuites connues : c’est l’un des premiers que les fraudeurs essaient. Cessez de l’utiliser partout.
- **Fuites récentes** (+13,12)
  - +10 – La fuite SampleTravel (2026-08-02) date de moins d’un an. Les données récentes sont les plus utiles aux fraudeurs.
  - +3 – La fuite ExampleShop (2025-03-14) date d’un à deux ans. Les données sont encore assez récentes pour être exploitées.
  - +0,12 – La fuite DemoForum (non vérifiée) (2019) date de quatre à huit ans. Les données anciennes comptent moins, mais elles circulent encore. Cette fuite n’est pas vérifiée : elle compte pour la moitié des points.
- **Nombre de fuites** (+11,7)
  - +6 – Votre courriel figure dans la fuite SampleTravel (2026-08-02).
  - +4,2 – Votre courriel figure dans la fuite ExampleShop (2025-03-14).
  - +1,5 – Votre courriel figure dans la fuite DemoForum (non vérifiée) (2019). Cette fuite n’est pas vérifiée : elle compte pour la moitié des points.
- **Profils publics** (+8,8)
  - +6 – Un profil public sur ExampleDating pourrait révéler des renseignements sensibles à votre sujet.
  - +1,6 – Un profil public correspondant à votre nom d’utilisateur a été trouvé sur ExampleSocial.
  - +1,2 – Un profil public correspondant à votre nom d’utilisateur a été trouvé sur SampleCode.
<!-- END reasons:typical:fr-CA -->

### 5. Heavy exposure (hits every cap)

Twelve breaches exposing every kind of data, several from the last year, and a very common
password. Every factor reaches its cap, and the hard cap trims the last factor.

<!-- BEGIN example:heavy -->
| Factor | Findings | Before cap | Cap | Points |
|---|--:|--:|--:|--:|
| Exposed data types | 10 | 42.1 | 40 | **40** |
| Exposed password | 1 | 30 | 30 | **30** |
| Recent breaches | 9 | 19.5 | 15 | **15** |
| Number of breaches | 12 | 21.3 | 20 | **15** |
| Public profiles | 5 | 13.2 | 15 | **0** |

Total before the hard cap: 118.2. Capped at 100.

**Score: 100 (High)**. Exact total 100. Example id: `heavy`.
<!-- END example:heavy -->

## Changing the weights

1. Edit `ScoringWeights::DEFAULT` and bump `version`.
2. Run `cargo test -p vestige-core -p vestige-i18n`. The docs tests fail and write the updated
   blocks to `target/tmp/`.
3. Run `cargo xtask sync-blocks docs/scoring.md target/tmp/scoring_docs_expected.md
   target/tmp/scoring_reasons_expected.md` to update the generated blocks on this page.
4. Update the prose ("Why these numbers"), and note the change in the CLAUDE.md decisions log.

## Still provisional

- Nothing right now.
