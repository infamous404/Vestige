# App-wide UX review (2026-11-18)

Status (2026-11-18): **owner approved items 1–8 and the bug fixes; built** (native item A23).
Items 9–11 moved to Later in CLAUDE.md. "I know this program" moved to Later; publisher
reading moved to v1.1 with signature verification.

How it was done: every page walked in the browser preview (fake data, demo mode and empty
state), in Simple and Advanced, English, French and the pseudo-locale, at 1100 px and 900 px;
plus a read of every page's code and messages. Not done: the native window (owner's checklist).

## Ranked proposals

Value = how much it helps a first-time, non-technical user, against effort.

| # | Proposal | Why | Effort |
|---|---|---|---|
| 1 | **Sidebar groups**: *Check* (Dashboard, Action plan, History) · *Your computer* (My connections) · *Tools* (Password generator) · *Learn* (Best practices) · *Transparency* (Network ledger) · Settings at the bottom | Nine flat entries read as a technical menu; groups say what each part is for | Small |
| 2 | **"Start here" checklist** on the Dashboard until done: 1. add an email, 2. run New scan, 3. check a username, 4. open your top action, 5. look at My connections. Ticks itself from local state; can be dismissed | New users see an empty dashboard and five buttons; one guided path removes the dead end | Medium |
| 3 | **One main action per page** (filled button), everything else outlined: Dashboard → New scan; username card → Check this username; plan → Mark as resolved on the open card; connections → Refresh; generator → Copy | Several filled buttons compete today (Dashboard: New scan and Check this username) | Small |
| 4 | **Trust indicator in the top bar**: "Vestige sent 0 requests this session" (from the Network ledger, counts only), opens the ledger on click | Makes the privacy promise visible at all times; uses data already in memory | Small |
| 5 | **Shorter "Is this normal?" in Simple**: the counts line plus one sentence; the explanations (not on the list, accepting connections) move under a "Why?" disclosure in Simple, shown in full in Advanced | The summary is now five sentences in Simple; the counts already answer the question | Small |
| 6 | **Empty states with a next step** on every page (History: "Run New scan to start your history" with the button; Action plan: same; Ledger: "Nothing was sent this session") | Several pages show a sentence but no way forward | Small |
| 7 | **Consistent words**: "check" for lookups (not "scan" in one place and "check" in another): "New scan" → "Check my exposure", "Check my usernames", "Check this username"; French « Vérifier » throughout | "Scan" sounds like antivirus; mixed verbs confuse | Small, text only |
| 8 | **Profile card collapses after the first check** (shows "2 emails, 1 username · Edit") | The Dashboard grew with the merge; inputs are needed rarely after setup | Small |
| 9 | **Settings split into sections** with a short page index: Appearance · Privacy and data · Exports · About | Settings is one long column | Small |
| 10 | **Action plan progress** ("3 of 9 done") with a bar, also on the top-3 card | Motivation and a sense of completion | Small |
| 11 | **Keyboard shortcut help** (`?` opens a short list) | Power users; low value for most | Small |

## Bugs and rough edges found

- The browser-preview "Technical details" button on the old Profiles page duplicated the global
  switch (removed with the merge).
- My connections' page button duplicated the global switch (removed).
- The "Profiles found" box on the Dashboard was empty until a check ran (removed with the merge;
  results now appear only after a check).
- The username site list resets its filter when the language changes (the list is rebuilt).
  Minor; fix with the list state lifted out of the view.
- The username check button wraps on two lines at 900 px in French ("Vérifier ce nom
  d'utilisateur"). Minor CSS (`white-space: nowrap` or a shorter label).
- "Why this score" button text says "Show" / "Hide" only in Simple now; Advanced shows the panel
  directly. Intended, but the Advanced view has no way to fold it: consider a fold link.

## My connections: publisher and "I know this program"

**Reading the publisher (owner's question 4c).** The publisher is in the program file's version
resource (`CompanyName`) and, more reliably, in its digital signature. Both are read on Windows
through Win32 functions (`GetFileVersionInfoW`, `WinVerifyTrust`) that the `windows` crate
exposes only as `unsafe` calls, so they are not allowed outside `app/webview2`. A safe
alternative is a pure-Rust reader of the executable format (for example the `pelite` or `object`
crates, MIT/Apache-licensed) that parses the version resource from the file bytes, with no
`unsafe` in Vestige. That is a **new dependency**, so it is not added; it needs your approval
after a licence and maintenance check. Limits to state in the app: `CompanyName` is written by
whoever built the file and can be faked; only a verified signature proves the publisher, and
checking signatures without `unsafe` has no mature pure-Rust option today. Linux has no
equivalent field: the package manager knows the package, which would need a new integration.

**"I know this program" (owner's question 4d), proposed only.**
- A button on a "Not on Vestige's list yet" row: "I know this program". It remembers the program
  name (only the name, lower case: no path, address, port or time) in the encrypted database,
  per computer. The row then shows "Known to you" in green.
- Off by default (the button is only offered, never automatic); a list in Settings to remove
  names; included in "Delete all my data"; not in exports, history or logs.
- **Privacy trade-off:** a saved list of program names says which software you use (a VPN,
  a chat app, a game). It stays on this computer, encrypted, but anyone who can open your
  Vestige data could read it. Also a security trade-off: a fake program with the same name
  would show as "Known to you", so the temporary-folder and imitation checks must still win
  over it (they would).
