# Vestige checkup: 2026-11-15

A read-only review of the whole project at commit `88a3c81` (step 5 done). No code was changed,
nothing was pushed, and no real scan was run. This page says what is proven, what is not, what is
wrong, and what to do next.

**How it was done:** read the code and docs; ran `cargo xtask ci`, the WebAssembly check,
`cargo deny check` and `cargo audit`; rebuilt the release app and installer from the current
commit; ran `cargo xtask netcheck --seconds 120`; searched every commit for secrets, real emails,
personal paths and image files; compared the UI preview (fake data) with the three reference
screenshots; checked licences on crates.io and on the providers' own pages.

## The short version

**Good:** the foundations are solid. 193 tests pass, the supply-chain checks pass, the git
history is clean, both languages are complete, and Vestige's own process made no connection
during the measurement.

**Wrong today (found in this review, all small to fix):**

| # | Problem | Where |
|---|---|---|
| 1 | Three Windows paths in the threat model are garbled (control characters where the backslashes were). My mistake in step 5. | `docs/threat-model.md` lines 102, 117-118, 122-123 |
| 2 | A username can appear in debug logs. For the 21 sites that put the username in the host name (`{account}.example.com`), the HTTP client logs the host. Debug level only (default in development builds, off in releases unless `VESTIGE_LOG=debug`). The docs say logs never contain a username. | `crates/providers/src/http.rs:226-245` |
| 3 | The Profiles details panel shows a made-up menu path for every site (`<site> → Settings → Privacy → Profile visibility`) and still says guides "will come in a later version". This breaks the step 5 rule "never invent menu paths", and the panel does not use the 15 verified cards. | `app/ui/src/pages/profiles.rs:481-520`, `profiles-step-*` texts |
| 4 | The WebView2 measurement changed: **two** Microsoft connections this run (one new), not one. The threat model's wording ("at least one") still holds, but the new address is not in it. | section 3 below |
| 5 | The walkthrough promises things that do not exist (a phone note, progress over time) and says "everything else stays here", which leaves out the username check. | `walkthrough-2-body`, `-3-body`, `-4-body` |
| 6 | Removing an email from the profile keeps its breach results on screen (and in the score) until the next scan, and keeps its cached lookup forever. Usernames are handled correctly; emails are not. | `commands.rs` `remove_email`, `latest_scan` |

**Missing for a public repository:** README, SECURITY.md, CONTRIBUTING.md, the licence texts of
the 684 bundled crates, screenshots. Details in section 5.

**Needs your decision:** "business mode" contradicts the scope statement in CLAUDE.md
("self-check only ... no bulk, batch, or multi-target mode, ever"). Section 6 proposes a version
that keeps the rule.

## 1. Status: what is proven

Four levels of proof, from strongest to weakest:

- **Native**: seen working in the real app on Windows.
- **Tests**: automated tests with fake data or a local mock server.
- **Preview**: looked at in the browser preview, where a stand-in replaces the backend.
- **Not tried**.

I cannot see the native window. Every native visual check so far is yours; mine are in the
preview.

| Area | Proof | Notes |
|---|---|---|
| Scoring (weights v3, explainable, capped) | Tests | Property tests and docs-match tests. Pure code, no I/O. |
| Breach lookup (XposedOrNot) | Tests + one live call | Mock server tests. One live call with a placeholder address in step 1. You reported scanning your own email in the development build; I did not see the result. |
| Password check (Pwned Passwords) | Tests + one live call | Same. Not confirmed that the password field was tried natively. |
| Encrypted database, key in Credential Manager | Native | Used at every start. One database/key mismatch happened on 2026-11-14; cause never proven; lock file and key read-back added since. The real-keychain test is not part of CI and was not run today. |
| Consent, walkthrough, themes, FR/EN switch | Preview (+ your native use) | No automated UI test exists (`vestige-ui` has 0 tests). |
| Dashboard: gauge, summary, key exposures, "Why this score" | Preview (+ your native use) | |
| Username check (WhatsMyName, 653 sites) | Tests + Preview | **Never run against real sites by me, and you have not reported running it.** Real-world accuracy of the archived list is unknown. |
| Action plan and the 15 cards | Tests + Preview | **Not tried natively with real results.** Card matching is tested with fake data only. |
| Offline mode | Tests | Not measured natively (no capture showing zero connections with offline on during a scan). |
| Demo mode | Tests + Preview | |
| Host allowlist | Tests | A refused request is proven never to leave (mock server). |
| Idle network behaviour | Native, measured today | Section 3. |
| Network behaviour **during a scan** | Not tried | Enforced by the allowlist and its tests, never measured on the wire. |
| Release executable | Native (starts, runs 120 s, closes) | Rebuilt today from `88a3c81`. |
| NSIS installer | Built only | `Vestige_0.1.0_x64-setup.exe`, 6.78 MiB, rebuilt today. Never installed, run or uninstalled. |
| GitHub Actions (CI, release) | Not tried | Never run. The Linux job in particular is unproven. |
| macOS, Linux | Not tried | The keychain code returns "unsupported" there. |
| History, PDF export, delete all data, HIBP key, CLI | Not built | Steps 6 and 7. |
| Accessibility | Source review only | No screen reader test, no native keyboard walk-through. |

**Your report that "the app closes by itself and opens again"** was never investigated. The
likely cause is the development build restarting when I edited backend code, but that is a guess.
Check it once with the installed release build.

### Claimed but not true, or not verified

| Claim | Where | Reality |
|---|---|---|
| "Logs never contain ... a username" | threat model, `docs/development.md`, `lib.rs` comment | False at debug level for 21 sites (problem 2). |
| "A phone number can be kept as a private note" | walkthrough | No such feature. |
| "You can follow your progress over time" | walkthrough | History is not built. |
| "Everything else stays here" | walkthrough step 3 | Written before the username check existed. |
| A menu path for every site | Profiles details panel | Invented (problem 3). |
| Have I Been Pwned is a current provider, "tried first when configured" | `docs/providers.md` table | Cannot happen in the app: no key screen, and its host is off the allowlist. |
| "WCAG AA contrast in both themes" | CLAUDE.md | Text passes, with one exception; some non-text items do not (section 4). Computed from the colour values, not measured on screen. |
| Secrets are zeroized in memory | CLAUDE.md rule | True for the Rust types. Not true for the copies of a checked password inside the web view and the IPC message, nor for a short-lived text copy of the database key (section 3). |
| Installer is 6.14 MiB | CLAUDE.md to-do | 6.78 MiB now. |
| "(the username trait arrives in step 4)" | `docs/providers.md` | Stale. |

## 2. Gaps

### Against the spec in CLAUDE.md

| Item | State |
|---|---|
| Emails, usernames, optional password | Done |
| Phone as a manual note | Missing (and promised in the walkthrough) |
| Score 0-100, every point explained, weights documented | Done |
| Report summary from rules and templates, no AI | Done |
| 10-15 cards, fr + en, `last_verified`, schema in CI | Done: 15 cards, 43 steps. 14 French steps and 1 English step are marked unverified. |
| Consent screen, walkthrough | Done (walkthrough text needs the fixes above) |
| Offline mode, demo mode | Done |
| Optional HIBP key | Not built (provider code exists, unreachable) |
| History, PDF export, "Delete all my data", full settings | Not built (step 6). The delete button is shown disabled. |
| CLI | Not built (step 7) |
| Logo and icons | Placeholder icon, text wordmark |
| macOS, Linux | Not started |
| CI: fmt, clippy, tests, audit, deny, schema, SBOM | Written, never run on GitHub |
| Release: installer + SHA-256 | Workflow written, never run; installer built locally |

### Against the reference dashboard

| Reference element | Vestige | Gap |
|---|---|---|
| Score gauge, level badge, 0/100 | Yes | None seen. |
| Report summary, key exposures, "View action plan" | Yes | None seen. |
| "N profiles found" on the dashboard | Yes | None seen. |
| Category pills with counts | Yes (All + 5 groups) | The reference also has an "All categories" drop-down; Vestige folds the list's 21 categories into 5 groups. Fine, but a choice to confirm. |
| Details panel: risks, then steps with paths | Layout yes | Content is the same generic text for every site, with an invented path (problem 3). The reference lists what each profile exposes (name, photo, email); Vestige only knows that a profile exists. |
| "Go to site" link | No, by design | The address is shown as text to copy. |
| Numbered, collapsible steps, "Resolved" tab | Yes | None seen. |
| Steps grouped ("Review 7 data leak alerts") | No | Vestige makes one step per breach and per profile. With 20 breaches the plan is 20+ steps long. Consider grouping. |
| "Exposed data" tags inside a step | No | The tag component exists but plan steps do not show which data each breach exposed. |
| A list of the breaches | No | Breaches are named only in the summary, the key exposures and the plan. There is no single place showing each breach with its date, data and "unverified" label. |

## 3. Security and privacy review

### Network measurement (re-run today)

`cargo xtask netcheck --seconds 120`, release build of `88a3c81`, fresh WebView2 profile,
WebView2:

| | Result |
|---|---|
| Vestige's own process | **0** remote connections |
| Chromium's network log | **0** hosts besides Vestige's own `tauri.localhost` / `ipc.localhost` |
| WebView2 process | **2** remote connections |

| Address | First seen | Server certificate | Seen before? |
|---|---|---|---|
| A Microsoft address in `40.96.0.0/12`, port 443 | +32.4 s | `outlook.com` (also `*.live.com`, `*.office.com`) | Same family as before (Outlook / Office 365) |
| A Microsoft address in `52.96.0.0/12`, port 443 | +32.1 s | `odc.officeapps.live.com` (also `*.officeapps.live.com`) | **New** |

Both are Microsoft servers, both opened by the WebView2 process outside Chromium's network
stack, 0.3 s apart. What they send is unknown (that needs a packet capture with administrator
rights). Earlier runs showed one connection, at times between 4 and 117 s, and none in one short
run. So the behaviour varies from run to run.

One thing worth testing before drawing conclusions: these may come from other Microsoft software on the
measuring PC (for example Office or Outlook components, if installed, that load into every
WebView2 window) and not from WebView2 itself. That is a
guess, not a finding. A run on a clean Windows install would tell. See the installer test plan
in section 5.

**Not measured:** connections during a real scan. That needs you to run a scan while a capture
is on; I did not, per your instruction.

### Findings

Ordered by importance. "Fix" means a suggestion; nothing was changed.

| # | Finding | Severity | Suggested fix |
|---|---|---|---|
| S1 | Username in debug logs for sites that put it in the host name (problem 2). | Medium (breaks a stated rule; debug level only) | Log the site name or a masked host; add a test that captures logs during a username check and fails if the username appears. |
| S2 | Removing an email keeps its results and its cached lookup (problem 6). The cache has no clean-up at all: expired entries stay as a fallback of any age. | Medium (data minimisation) | On removal, drop that email's part of the saved result and its cache entry. |
| S3 | Every scan is saved in the `scans` table and never pruned, with no screen to see or delete them yet. Saved results hold masked emails but full profile addresses (which contain the username). All encrypted. | Low until step 6 | History screen with delete; "Delete all my data". |
| S4 | A checked password exists in places Rust cannot wipe: the input field and WebAssembly memory in the web view, and the IPC message Tauri decodes. | Low, inherent to a web-view UI | Say so in the threat model. Clear the field right after sending (check it is done). |
| S5 | `PRAGMA key`: the hex text of the database key is built with `hex::encode`, whose temporary string is not wiped (the final string is). | Low | Encode into a `Zeroizing` buffer. |
| S6 | If the keychain **and** the system random generator both fail, the cache key falls back to a fixed value. | Low (very unlikely) | Disable the cache for the session instead of using a known key. |
| S7 | The HTTP client honours the system proxy (`system-proxy` feature) and trusts the Windows certificate store (no pinning). A corporate proxy or an installed root certificate can see lookups. Normal behaviour, but not written down. | Low, documentation | Add both to "Outside Vestige's control"; decide whether the proxy should be honoured. |
| S8 | The installer downloads Microsoft's WebView2 bootstrapper if WebView2 is missing (Tauri's default install mode). Not the case on Windows 11, where it is built in. Not in the threat model. | Low, documentation | Document it, or pick another install mode. |
| S9 | The uninstaller can delete the data folder (a checkbox) but not the two keys in Credential Manager. | Low | "Delete all my data" (step 6) plus a line in the README. |
| S10 | A failed "offline mode" save is silent, and the switch may stay looking "on". Other settings and page loads also swallow errors. | Low | Show the error; reset the switch from the saved state. |
| S11 | `run_scan` checks that consent exists, not that it is the current version (the status screen checks the version). | Low | Use the same check in both places. |
| S12 | The WhatsMyName data file contains a public Disqus API key inside one site's address. It is upstream data, unmodified. A secret scanner may flag it after a push. | Info | Mention it in the data crate's README. |

### What holds up

- **Secrets in git:** none in any of the 12 commits. No real email, no personal name or path, no
  API key pattern. The only images ever committed are the app icons and the font. The reference
  screenshots were never committed and are gitignored. Commits use a GitHub no-reply address.
- **Allowlist:** lookups can reach two hosts; the username client can reach only the list's
  hosts; a refused request never leaves. HIBP's API host stays off the list. 9 tests.
- **CI guard:** network code only in `vestige-providers`, no `fetch` in the UI, no unknown host
  names, CSP checked.
- **CSP:** `default-src 'self'` plus IPC; no remote origin, no inline script or style;
  `object-src 'none'`, `base-uri 'none'`, `form-action 'none'`. Capabilities: `core:default`
  only. No shell, HTTP, updater or opener plugin. No external link in the UI.
- **Storage:** SQLCipher with a random 256-bit key in Credential Manager, `secure_delete` on,
  one instance at a time, no silent re-keying.
- **Emails in logs:** masked by the type itself (`j•••@e•••.com`); checked.
- **Dependencies:** `cargo deny check` passes (advisories, bans, licences, sources).
  `cargo audit`: 684 crates, 0 vulnerabilities, 3 allowed warnings (`paste` and
  `proc-macro-error` unmaintained, build-time only; `glib` unsound, Linux only).
- **Code hygiene:** `unsafe` forbidden; clippy rejects `unwrap` in shipped code (one allowed
  `expect` on literal constants, covered by a test); no
  TODO left behind.

### Licences

| Item | Licence | State |
|---|---|---|
| Vestige code | MIT OR Apache-2.0 | Both texts present. |
| Inter font | SIL OFL 1.1 | Text shipped next to the font; credited in notices and Settings. |
| WhatsMyName list | CC BY-SA 4.0 | Own data-only crate, unmodified, SHA-256 tested, credited in the app. |
| XposedOrNot data | Their terms | Attribution shown. **Commercial use needs a licence from them**: matters for any business mode. |
| Pwned Passwords | HIBP terms | Attribution shown (not required for Pwned Passwords, per their terms read today). |
| 684 Rust crates | MIT, Apache-2.0, BSD, MPL-2.0 and others | Allowed list enforced by cargo-deny. **Their licence texts are not shipped** (section 5). |

## 4. Quality

**French and English.** Both files define the same 328 messages; the UI uses no key that is
missing; no English text is hard-coded in a page. French typography rules are tested (spaces,
apostrophes, number format). The only untranslated content is deliberate: 14 French card steps
show English menu labels and say so. No native French reviewer other than you has read the text.

**Keyboard and accessibility basics** (from the source, not tested with a screen reader):

- Present: skip link, `main`/`nav`/`header` landmarks, `lang` attribute follows the language,
  labels on every input, `aria-current` on navigation, `aria-pressed` on toggles,
  `aria-expanded` on collapsible steps, live regions for status and errors, a visible focus
  ring, reduced-motion support. Every clickable thing is a real button.
- Colour contrast, computed from the colour values:
  - All text pairs pass AA (4.5:1) in both themes, **except** white text on the hovered filled
    button in the dark theme (3.9:1).
  - Below 3:1 for non-text items: input and outlined-control borders in both themes (about
    1.8:1), the gauge arc in the dark theme (2.2:1), the amber icon/border colour in the light
    theme (2.3:1). The score is also a number, so the gauge is not the only signal; the input
    borders are the one to fix.
- Not done: a native keyboard-only walk-through, Narrator or NVDA, Windows high-contrast mode,
  200 % zoom.

**Empty and error states.**

- Present: no scan yet, no usernames, no steps, nothing found, provider down, rate limited (with
  and without saved results), offline, username check stopped or cancelled, uncertain sites
  grouped by reason, six storage error screens with "Start fresh".
- Missing: a message when the profile or the latest results fail to load (the page just looks
  empty); a message when a setting fails to save; the History page is a one-line placeholder.

**Tests.** 193 pass, 1 ignored (real keychain). Strong on core, providers and storage. None for
the UI crate.

## 5. Release readiness

| Item | State | To do |
|---|---|---|
| README | **Missing** | What it is and is not (scope statement), screenshots with demo data, install, build, a privacy summary linking to the threat model, attributions, known limits, licence. In French and English. |
| SECURITY.md | **Missing** | How to report a problem privately, what is in scope, no bounty. |
| CONTRIBUTING.md | Missing | The hard rules: Rust only, fake data only, card verification rules, no new host without approval. |
| Third-party licences | Partial | `THIRD-PARTY-NOTICES.md` covers the font, the site list and the data sources. The installer also ships 684 compiled crates whose licences (MIT, Apache-2.0, BSD...) require their notices to travel with the binary. Generate the full list with `cargo-about` (Rust, MIT OR Apache-2.0) and show it in About. |
| XposedOrNot attribution | In the app | Add to the README, with the commercial-use note. |
| WhatsMyName attribution | In the app and notices | Add to the README. |
| Inter attribution | In the app and notices | Add to the README. |
| Screenshots | None | Take them in demo mode (`#scan=typical`, `#open-all`), both themes, both languages. Never real data. |
| Logo and icon | Placeholder | Finish in the logo session before the first release. |
| Signing | Unsigned | Windows SmartScreen will warn. Explain it in the README and publish SHA-256 sums; decide on signing later (section 6). |
| Updates | None, by design | No update check exists. The README must say how to learn about new versions. |

### Installer test plan

**Windows Sandbox** needs Windows Pro, Enterprise or Education. Other options: a free virtual
machine with a Windows 11 evaluation image, or another PC. A second Windows user account is a
weaker fallback: it shares the installed software and WebView2 with the first.

Whichever clean machine is used, with fake data only (`@example.com` addresses or demo mode):

1. Copy the installer and `SHA256SUMS.txt` in; check the hash. Today's local build:
   `0b47eed65645a8db6051e199d84ee6cdf46d96f4cd7f2ef4f76022e9f22f2ecc` (it changes with every
   build).
2. Run the installer as a normal user (no admin prompt expected). Note the SmartScreen warning.
   Try both installer languages.
3. Check where it installed, the Start menu entry, and the entry in "Installed apps".
4. First start: consent screen, walkthrough, dark and light themes, French and English, fonts.
5. Check the data folder (`ca.vestige.desktop` under the local app data folder) and the two
   entries in Credential Manager.
6. Demo mode: dashboard, Profiles, Action plan. Offline mode: confirm a scan makes no request.
7. Close and reopen: settings kept. Start it twice: the second window says it is already open.
8. Leave it open 30 minutes: does it close by itself?
9. Measure connections on this clean machine (Resource Monitor, or copy the `xtask` binary in).
   This is the run that tells whether the Microsoft connections come from WebView2 or from
   other software on the measuring PC.
10. Uninstall, once with and once without "delete application data". List what is left: files,
    registry, Credential Manager entries.
11. Install over an existing install (upgrade path).

### Before the first push

Nothing in the history has to be rewritten. In order:

1. Fix problems 1 to 6 from the top of this page.
2. Write README, SECURITY.md and CONTRIBUTING.md.
3. Add the full third-party licence list.
4. Read CLAUDE.md as a stranger would: it is tracked, so it becomes public.
5. Pin the GitHub Actions to commit hashes and pin the tool versions in the release workflow.
6. Push to a **private** repository first, let CI run, fix what breaks (the Linux job is the
   likely one), and only then decide about going public.
7. Run a secret scanner on the repository once more at that moment.

The installer test and signing can wait for the first release; they do not block a source push.

## 6. Options (evaluated, not built)

"Fits" means: Rust only, no accounts, no unnecessary network, self-check only.

### Phone exposure

| | |
|---|---|
| What | When a breach exposed a phone number, add a plan step: protect the number against SIM swap and port-out with your carrier, use an authenticator app instead of text messages, expect scam texts. Canadian resources where they exist. |
| Value | High. A phone number is a takeover path, and Vestige already receives this data kind from XposedOrNot (the "Typical" example lists it as a key exposure). |
| Privacy | None: no number is entered, no new request. |
| Effort | Small for the rule and the text. Carrier-specific steps are card work (one official page per carrier, verified, dated). |
| Licence | Our own words. |
| Fits | Yes. It is a step from a real finding. |

A **local phone parser** is not needed for this, because Vestige never looks a number up. If the
"phone as a private note" feature is built, two crates exist, both Apache-2.0 ports of Google's
library: `phonenumber` 0.3.10 and `rlibphonenumber` 2.2.16. Value low; add only with the note
feature. No phone-lookup API and no PhoneInfoga-style tool: agreed, they break the rules.

### "General habits" in the action plan

| | |
|---|---|
| What | A short list: app permissions, cookies, tracker blocking through browser settings or an ad blocker. |
| Value | Medium. Gives people with a clean result something useful. |
| Privacy | None (static text). |
| Effort | Small to medium. Any menu path needs a source and a date, like the cards. |
| Licence | Our own words; naming a tool is not using its code. No affiliate links. |
| Fits | Only if kept apart from the findings. The rule "steps come only from real findings" means this must be a separate, clearly labelled block: not numbered with the findings, not counted in "x of y resolved", no effect on the score. |

It overlaps with the "Privacy best practices" page already on the later list. Build the content
once: the page holds the detail, the plan shows a short list.

### Business mode

**This contradicts CLAUDE.md as written** ("One 'my profile' per install; no bulk, batch, or
multi-target mode, ever"). Nothing should be built until you reword the scope statement. Two
parts, very different in risk:

| | Own-domain email security check | Staff exposure summaries |
|---|---|---|
| What | For a domain the user owns: SPF, DMARC, DKIM, possibly MTA-STS, DNSSEC, CAA; a score and plain-language fixes. | A roll-up for a small team. |
| Value | High for small businesses, and a strong signal to an employer. | Medium to high. |
| Privacy | New kind of traffic: DNS questions about that domain go to the computer's resolver. Public records, low sensitivity, but it must go in the threat model, and the host allowlist does not cover DNS. | Depends entirely on the design. |
| Design that fits | One "my domain", with an ownership checkbox. DKIM cannot be listed from DNS: test only the selectors the user gives, and never say "missing". | **Each person runs Vestige on their own computer and exports a redacted summary** (score and counts; no email, username, address or password). An admin screen only imports those files. The person's own export is the consent. An admin typing in staff emails stays forbidden: that is the bulk lookup the project exists to refuse. |
| Effort | Medium. `hickory-resolver` 0.26 (MIT OR Apache-2.0) and `mail-auth` 0.15 (Apache-2.0 OR MIT) exist. | Medium to large; needs the export from step 6 first. |
| Blocker | None. Already on the later list. | **XposedOrNot's terms require a licence for commercial use of their data.** Read their terms, or ask them, before presenting Vestige as a business tool. |

### Offline Pwned Passwords filter

| | |
|---|---|
| Licence | Clear. HIBP's Terms of Use (read today, last updated 27 October 2026) allow Pwned Passwords, including the downloadable hash sets, for any lawful purpose, commercial included, with no attribution required. |
| The catch | The full set is on the order of a billion hashes (not re-counted today). Even a compact filter would be over a gigabyte, against a 7 MiB installer, and building it means downloading the whole set. |
| Gain | Small: today's check already reveals only 5 characters of a hash, with padding. The real gain is a password check that works in offline mode. |
| Realistic version | A small filter of the most common leaked passwords (1 to 10 million entries, roughly 1 to 12 MiB), built by our own `xtask` from the official data, pinned by SHA-256, with a stated false-positive rate. The `xorf` crate (MIT) provides the filter type. No code from AGPL projects. |
| Wording rule | A miss must never read as "this password is safe", only "not among the N most common". |
| Effort | Medium (builder, reproducibility, how often to refresh). |
| Fits | Yes. Suggested for v1.5. |

### The rest

| Option | Value | Privacy | Effort | Licence | Fits | When |
|---|---|---|---|---|---|---|
| **MCP server** (opt-in, read-only, redacted) | Low for users, good for an employer | The AI client that receives the data is outside Vestige's control: strict redaction, off by default | Medium. Also needs a design for reading the database while the app holds its lock | `rmcp` 3.10: Apache-2.0 | Yes, as a separate local binary with no listening port | v2 |
| **Dormant account finder** | Medium to high: deletion links for hundreds of sites, not 15 | None if the data is bundled | Medium | JustDeleteMe data: MIT according to its forks; **not confirmed on the original repository today** | Yes, but its entries are community data: show them as "not verified by Vestige", never as verified steps. Reading the user's mailbox to find accounts is out | v1.5 |
| **Alias suggestions** | Medium | None | Small | Our own words | Yes; named services follow the "curated tools" rules | v1.5 |
| **Canadian extras** (Law 25, PIPEDA, fraud resources) | High for the target audience, and French-first | None | Medium: every statement needs an official source and a date; "not legal advice" | Our own words | Yes | v1.5 |
| **Code signing** | High for ordinary users: removes the SmartScreen warning | None for users | Medium (CI, identity checks) | Not checked today: SignPath's open-source terms and Azure's eligibility must be read when you decide | Yes | Before the first public release |
| **CEF vs WebView2** | Removes Microsoft's background connections | Better, if measured so | Large: ships Chromium (a far bigger installer), on an alpha Tauri line, and Chromium security updates become our job with no update channel | Not checked today | Open question, already approved as a time-boxed test | After step 6. Do the clean-machine WebView2 measurement first: it is cheaper and may change the answer |
| **Replacement for the WhatsMyName list** | High over time: the archived list will decay | Same as today | Medium: other lists use other formats | Sherlock is MIT as a project; its data file and Maigret's list were **not confirmed today**; no maintained WhatsMyName fork identified | Yes, in a data-only crate, pinned and filtered by the same rules | After measuring how accurate the current list really is |

## 7. Roadmap

### Must do before the first push

1. Fix the six problems at the top (threat model paths and new measurement, username in debug
   logs with a test, invented path in the Profiles panel, walkthrough text, email removal).
2. Correct the smaller false statements listed in section 1 (providers table, stale notes).
3. README (fr + en), SECURITY.md, CONTRIBUTING.md.
4. Full third-party licence list, shown in About.
5. Pin CI actions and tools; first push to a private repository; get CI green.

### Should do for v1

6. Step 6: history, PDF export, "Delete all my data" (database, WebView2 folder, keychain),
   settings. `krilla` (MIT OR Apache-2.0) and `printpdf` (MIT) are Rust options for the PDF.
7. Step 7: the CLI.
8. A native test pass with a written checklist, on your own data: scan, password, username
   check, action plan, offline, demo, both languages, both themes.
9. Measure the network during a real scan, and on a clean machine.
10. Sample the username check on your own usernames: how many found are really yours, how many
    uncertain.
11. A breach list (date, exposed data tags, verified or not); group plan steps when there are
    many.
12. Use the verified cards in the Profiles panel.
13. Error messages for failed loads and failed saves.
14. Accessibility pass: input border contrast, hover contrast, keyboard walk-through, one screen
    reader.
15. Security hardening from section 3 (S4 to S11), and the threat model additions.
16. Tests for the UI crate.
17. Logo and icons; demo screenshots.
18. Installer test on a clean machine; decide on signing.
19. Decide: HIBP own-key option, yes or no.

### v1.5

Phone-exposure step, general habits block and the best-practices page, Canadian extras, alias
suggestions, dormant accounts, offline common-password filter, own-domain email security check,
site list refresh, macOS and Linux.

### v2

Team roll-up from exported summaries (after the scope decision and the XposedOrNot licence
question), MCP server, the CEF decision, reproducible builds.

### What makes the biggest difference

**For users:**

1. An installer that is tested and does not scare them (signing, README).
2. "Delete all my data", history and PDF export: the promises already made in the app.
3. Username results they can trust: accuracy measured, cards used in the panel.
4. Canadian, French-first guidance.

**For an employer reviewing the project:**

1. The measured threat model, `netcheck`, the allowlist and the CI egress guard. This is the
   strongest part of the project: put it at the top of the README.
2. A green CI badge with audit, deny and SBOM, on pinned actions.
3. SECURITY.md and an honest "known limitations" section. This page can be its source.
4. Findings fixed with tests, for example the log test for S1: it shows the review loop works.
5. The own-domain email security check: it shows defensive skills beyond a personal tool.
6. A signed release with checksums.
