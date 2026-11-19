# Data providers

Everything Vestige sends over the network goes through `crates/providers`. This page explains
the rules and how to add a new source.

## Current providers

| Provider | Trait | What leaves your computer | Limits we enforce | Notes |
|---|---|---|---|---|
| XposedOrNot (`xposedornot`) | `EmailBreachProvider` | Your email address (HTTPS) | 1 req/s, 20 req/h | Free, no key. Results must be shown with attribution to XposedOrNot. |
| Have I Been Pwned (`hibp`) | `EmailBreachProvider` | Nothing today | 1 req / 6 s | **Not enabled (postponed to v1.5).** The provider code and its tests exist, but the app has no key screen and `haveibeenpwned.com` is off the allowlist, so it cannot be contacted. If enabled later: your email address and your own API key, over HTTPS. |
| Pwned Passwords (`pwnedpasswords`) | `PasswordProvider` | The first **5** hex characters of the password's SHA-1 | 5 req/s | k-anonymity with `Add-Padding`. Never cached. |

Email lookups go through `EmailBreachService`: cached for 24 h (keyed by an HMAC of the
email, so the cache never stores the address itself), then each provider in order until one
succeeds.

## Username check (WhatsMyName)

`vestige-providers::profiles` checks the user's own usernames against the bundled WhatsMyName
site list (`crates/wmn-data`, CC BY-SA 4.0, final dataset of 2026-11-09, never downloaded at
runtime). It only runs when the user presses "Check my usernames" or "Check this username",
after a one-time notice, and never in offline mode.

**What leaves the computer:** for each username and site, one HTTPS GET to the site's public
profile page (or public profile API), from the user's IP address. Nothing else: no cookies, no
login, no request body.

**Which dataset entries are used** (653 of 691 are usable; **632 are checked by default**;
counts checked by tests). Of the 653, 21 put the username in the host name
(`<username>.example.com`), where the DNS resolver and the network can read it: they are
skipped unless the user turns them on in Settings (`SiteList::without_username_in_host`; the
default client's allowlist has no rule for such hosts).

| Left out | Count | Why |
|---|---|---|
| `valid: false` | 1 | Marked broken in the dataset. |
| POST requests (`post_body`) | 23 | Not a public page view. |
| Extra headers (cookies, anti-abuse tokens, referer, origin, host...) | 4 | Beyond a plain public page request. A dataset `User-Agent` is ignored, never spoofed; `Accept` and `Accept-Language` are sent as listed. |
| Plain `http://` | 6 | HTTPS only. |
| CAPTCHA / proof-of-work walls (`captcha`, `anubis`, `ddos-guard`) | 4 | We never try to get through them. |

**URLs:** the username is percent-encoded (it can never add a path, query or host); for sites
that put it in a subdomain it must be a valid DNS label, otherwise the site is "not applicable"
for that username. `strip_bad_char` is applied first. The request host must equal the site's.

**Classification** (the dataset's own rules): *found* = expected status **and** "exists" text;
*not found* = expected status **and** "missing" text; anything else is *uncertain*, with a reason
(blocked or anti-bot page, rate limited, unreachable, unexpected, ambiguous). Uncertain results
are never shown as found or clean and add no points. Redirects are not followed (the dataset's
codes assume this).

**Politeness:** 6 checks at a time, at most one request every 2 s and 60 an hour per host,
10 s timeout, one attempt per site (no retries), 2 MiB body cap, honest user-agent. Cancel stops
at once; checks done so far are saved and marked incomplete. Usernames appear masked (`s•••`)
in logs; the stored result keeps the public profile URL (the user needs it to verify the
profile) and an opaque keyed reference instead of the username.

Tests run against a local mock server only (`crates/providers/tests/profiles.rs`), never real
sites.

## Rules every provider must follow

1. **Use `PoliteClient`**, never your own `reqwest::Client`. It handles rate limits, retries,
   timeouts, the response size cap, HTTPS-only, no redirects, and offline mode.
2. **Public data only.** No logins, no password-reset probing, no scraping behind auth, no
   attempts to get around a site's rate limits or terms.
3. **Send the minimum.** If an API supports k-anonymity or hashing, use it.
4. **Never log or put personal data in errors.** Use `ProviderError::from_json` for parse
   errors (it does not echo the body). Do not format URLs into messages: they may contain the
   email.
5. **Register a `RateRule`** for the production host in `new()` that stays under the provider's
   documented limits, with margin.
6. **Fake data only in tests.** Fixtures use `example.com` / `.test` domains and made-up breach
   names. Tests run against `wiremock`, never the live API.
7. **Attribution.** Fill in `ProviderInfo` accurately; the UI shows `name` next to results.
8. **Allowlisted hosts only.** `PoliteClient` refuses any host not in its `Egress` list before
   sending (`LOOKUP_HOSTS` for lookups; the dataset's hosts for the username check). A new host
   needs the owner's approval: add it to the list, to `docs/threat-model.md`, and to the CI guard
   (`xtask/tests/egress_guard.rs`), which fails on unknown host names in the code.

## Adding a provider

1. Pick the capability trait in `src/traits.rs` (`EmailBreachProvider`, `PasswordProvider`;
   the username check lives in `src/profiles.rs`). If none fits, add a new trait there.
2. Add a stable id to `vestige_core::ProviderId` (e.g. `pub const MYSOURCE`). Ids are stored in
   the database: never rename one.
3. Create `src/sources/my_source.rs` with:
   - `DEFAULT_BASE_URL`, `RATE_RULE`, a `static INFO: ProviderInfo`
   - `new(client)` (registers the rate rule) and `with_base_url(client, url)` (for tests)
   - a pure `parse_*` function mapping the response to core models, with unit tests on fixtures
4. Export it from `src/sources/mod.rs`.
5. Add fixtures in `tests/fixtures/` (fake data) and a wiremock test in `tests/sources.rs` that
   checks exactly what is sent.
6. Update the table above, `docs/threat-model.md` (what leaves the machine), and the
   attribution strings in both locales.
7. Run `cargo xtask ci`.

## Manual check against live APIs

`cargo run -p vestige-providers --example live_check -- you@your-domain.example`, with your
own address only. Never in CI.
