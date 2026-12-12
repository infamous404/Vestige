# Threat model

What Vestige protects, what leaves your computer, and what is outside Vestige's control.
Written to be honest rather than reassuring: if something is not proven, this page says so.

## What Vestige protects

- **Your profile** (email addresses, usernames) and **your results** are stored only on your
  computer, in an encrypted SQLite database (SQLCipher). The key is in Windows Credential
  Manager, never in a file.
- **Passwords you check** are never saved or logged. Only the first 5 characters of their SHA-1
  fingerprint leave the computer (Pwned Passwords k-anonymity, with padding).
- **Logs** never contain an email address, a username, a password or an API key (a test captures
  the logs of a username check to prove it for usernames). Emails and
  usernames are masked (`j•••@e•••.com`, `s•••`).
- **Error messages** shown in the window are fixed codes translated by the app. Network error
  text kept for the logs has the request's address removed, and the host name too (a test
  covers the host-name case, which matters for sites that put the username in it).
- **No temporary files**: SQLite keeps its temporary data in memory (tested), and the PDF is
  written straight to its final file. The PDF's properties hold a title, the language and
  "Vestige": no date, author, user or computer name (tested). The window is told the file's
  name only, not its full path (which contains your Windows user name).
- **The clipboard** is never read or written by Vestige; the window's request to read it is
  denied. What you copy yourself is yours to manage.
- **The window title** is always "Vestige".
- No account, no telemetry, no analytics, no crash reports, no update checks from Vestige.
- **The window is treated as untrusted.** Vestige's window is a web page drawn by WebView2
  (see below). It only gets what it must show:
  - Email addresses are shown **masked** and numbered ("Email 1") once added. The full address
    crosses to the window only at the moment you type it; after that the window names an
    address by a number (tested: no result, plan, history or status sent to the window
    contains a full address).
  - The window can only ask for what a person needs: at most 10 addresses and 10 usernames in
    the profile, one check at a time, and "resolved" marks only on steps of the current plan.
    (Usernames and the addresses of public profiles found are shown in full: they are public
    pages, and you need to recognise them.)
  - Raw answers of the lookup services, the database key, the cache key and saved lookups never
    reach the window.
  - A password you type exists in the page only inside its input field, until you start the
    check; the field is emptied at once and the page keeps no copy in its own state. The field
    is marked so the web engine neither fills it in nor offers to save it, and password saving
    and form autofill are turned off in WebView2.

## What is stored, and for how long

Everything below is in the encrypted database, on your computer only.

| What | Kept until |
|---|---|
| Your phone numbers (E.164 form, and whether you typed them without `+`) | You remove them. At most 10. Their facts (country, area, line type, original carrier, time zones) are worked out again on this computer at every Check and never stored. |
| Your email addresses and usernames | You remove them (after 10 seconds, during which **Undo** puts the item back; the window never holds the full address, so the removal is only sent when that time is over, or at once when you start a check or leave Home). Removing an email address also deletes its saved lookup and rebuilds the latest result (and score) without it; removing a username drops its sites from the latest result the same way. A removal waits while a check runs, so the check cannot save the item back. |
| The latest result, in full (masked email addresses, leak details, the addresses of public profiles found) | The next check replaces it. Only one full result exists at a time. |
| History: one entry per check, with the score, the level, the date, and the *names* of the leaks and sites found | 24 months, then deleted automatically. You can delete an entry or the whole history at any time. An entry never holds an email address (not even masked), a username, a profile address or anything about a password beyond "found / not found". |
| Saved leak lookups (used when the service cannot be reached) | 30 days after they were fetched, then deleted automatically. Stored under a keyed digest, never under the address. |
| "Resolved" marks of the action plan, settings | You delete all data. |
| A password you check | Never stored. |
| "Add to my plan" after the Password maker found a password in leaks | Only the number of times it was seen (setting `plan.password_step`), until you delete all data. Never the password, its hash or its prefix. |
| "Add to my plan" on a phone result | Only the step ids (setting `plan.phone_steps`, e.g. `pin,dncl`), until you delete all data. Never the number. |
| "Check a number once, without saving it" | Never stored: the facts and formats stay on the page until you leave it. Not in the history, the score, the PDF or the export. |
| "Check a name once" (one typed username, no profile needed) | Never stored. The result (site names, outcomes, masked username, public addresses of found sites) stays in memory until the next one-off check, "Delete all my data", or closing Vestige. Not in the history, the score, the PDF or the export. The username itself is dropped when the check ends. |
| The per-site list of a username check (site, outcome, reason, HTTP status) | Part of the latest result: replaced by the next check. Holds no username and no profile address. |
| Traffic: the live list (programs, servers, counts) | Never stored: memory only, until Stop, leaving My computer, demo mode, Delete all, closing Vestige or 60 minutes. |
| Traffic: a summary per day (opt-in, off by default) | 7, 30 or 90 days (your choice): program name, data on Linux, new connections, number of servers, countries. Never addresses, ports or times. Saved at Stop, Start again, leaving, the time limit and when Vestige closes. Turning it off deletes it. |
| Traffic: programs seen on the internet (opt-in, off by default) | Program names only, until you turn it off (which deletes them) or delete all data. |
| Packet capture (expert mode) | Never stored: counts and server names in memory only, while watching. No packet content, no capture file. |
| A generated password (Password maker) | Never stored, logged, added to the history, the PDF or the Requests sent page. Only the generator's options (length, character kinds) are saved, in the encrypted database. |

Retention is applied when Vestige starts and after each check.

**PDF export.** The report is built on your computer (no network) and written to your Downloads
folder (on a throwaway data folder: in that folder instead, never in your own folders). It is **not encrypted**: anyone who can read the file can read it. Email addresses are
masked and profile addresses are left out unless you tick the box to include them. Vestige does
not track or delete exported files.

**Delete all my data** (Settings) removes the database with everything above, and both keys in
Windows Credential Manager (`database-key.Vestige`, `cache-hmac-key.Vestige`) or, on Linux, the
Secret Service. WebView2 keeps its
own folder (`EBWebView`) open while the window exists, so it cannot be deleted at that moment;
it is deleted when Vestige closes and, if that fails, the next time Vestige starts, before the
window is created (this happens at every close and every start, not only after "Delete all my
data"). Vestige then starts as on first use, with a new, empty database and new keys. Uninstalling with "delete application data" removes the data folder
but not the Credential Manager entries: use "Delete all my data" first.

## What leaves your computer, and to whom

Only when you start a check, and never in offline mode:

| Check | Sent to | What they receive |
|---|---|---|
| Home, "Check": email addresses | XposedOrNot (`api.xposedornot.com`) | Each email address you added, and your IP address. |
| Password maker, "Is my password safe?" (or `vestige check --password-stdin`), optional | Pwned Passwords (`api.pwnedpasswords.com`) | A 5-character hash prefix and your IP address. Never the password. |
| Home, "Check": saved usernames, or "Check a name once" (Advanced) | Each website in the WhatsMyName list, directly | A request for that username's public profile page, and your IP address. |

The username check is the one with the widest reach: **each site sees a request for your
username coming from your IP address**, 632 sites by default (653 if you turn on the sites
that put the username in their address). Vestige shows a notice and
asks for confirmation before the first one, uses public pages only (no login, no POST requests,
no CAPTCHA solving, no spoofed browser identity), and spaces its requests out. Offline mode
turns it off.

Requests use an honest user-agent (`Vestige/<version> (open-source privacy self-check)`) with no
personal data, HTTPS only, and no redirects.

**Measured (2026-11-18, one run of the 632 default sites with a made-up handle nobody owns):** done in about 100 seconds; 325 sites answered "not found" as the
list expects, 21 were skipped (username in the host name), and 307 gave no clear answer: 122
refused the request (99 of them with 403: they block automated checks, and Vestige never
pretends to be a browser), 48 redirected (Vestige does not follow redirects), 120 answered in a
way the archived list no longer recognises (the site changed), 14 could not be reached and 3
asked to slow down. These counts depend on the network and change over time. Every site now shows its
outcome and a plain reason in the app, so an unclear answer is never silent and never counts as
found or clean.

### What the services can learn about you

Beyond the content of each request, a service sees how and when you ask. Tested on
2026-11-16 against a local stand-in server (`app/src-tauri/src/flow_tests.rs`,
`crates/providers/tests/http_client.rs`): a request carries the address or path, and three
headers only (`Host`, `Accept: */*`, the user-agent above; plus `Add-Padding` for the password
check). No cookie is stored or sent back, and there is no referrer, language or other header.
What we cannot remove:

- **Your IP address**, in every request. Vestige has no proxy or relay of its own.
- **Your addresses are linkable to each other.** One check sends your email addresses to
  XposedOrNot one after the other, from the same IP address, about one second apart.
  XposedOrNot can tell they belong together. A profile holds at most 10 addresses and 10
  usernames.
- **Your usernames are linkable too**: a website checked for two of your usernames sees both
  requests from the same IP address.
- **Vestige is recognisable.** The user-agent says "Vestige" and its version (we never pretend
  to be a browser), and the username check asks the sites of a known list. A website, or a
  network that carries many of them, can tell that a Vestige user checked that username.
- **The password check is repeatable.** The same password always sends the same 5-character
  prefix. Pwned Passwords sees the prefix and your IP address. The prefix is shared by every
  password whose fingerprint starts the same way (one fingerprint in about a million), and
  the padding hides how many known passwords were returned.
- **Timing.** Services see when you run a check.
- **Your DNS resolver and your network see host names**, never the rest of an address.
  Vestige uses the DNS of your system; it has no encrypted DNS of its own. For most sites the
  username is in the encrypted part of the request. But 21 sites of the list put it in the
  host name (`<username>.example.com`), where your DNS resolver (usually your internet
  provider) and anyone watching the network would read it, in the DNS question and in the TLS
  handshake. **Those 21 sites are skipped by default** (632 sites are checked instead of 653),
  and the default client's allowlist cannot reach such a host at all (tested). You can turn
  them on in Settings, under a warning that says the above. With them on, a VPN that uses its
  own DNS gives the most privacy: the VPN then sees those names instead of your provider.

To hide your IP address from the lookup services and the websites, use a VPN or Tor for the
whole computer: Vestige has no proxy setting yet. That moves the trust to the VPN or the exit
node; it does not remove it. No delay is added between addresses to blur the link between
them: it would not hide it.

For a few sites, the site list asks for an `Accept` or `Accept-Language` header; Vestige sends
the value written in the list (the same for every user), never one taken from your system.

### How this is enforced

- **Runtime allowlist.** Every request goes through one client (`PoliteClient`), which refuses
  any host not on its list *before* anything is sent. The lookup client allows exactly
  `api.xposedornot.com` and `api.pwnedpasswords.com`. The username-check client allows exactly
  the hosts of the bundled site list, and is only used by the "Check my usernames" and "Check this username" commands the user
  starts. (Have I Been Pwned's breach API is in the code for a future "own API key" option but
  is not on the allowlist; adding it needs the owner's approval.) Tests:
  `crates/providers/tests/egress.rs`.
- **CI guard** (`xtask/tests/egress_guard.rs`): fails if any crate other than
  `vestige-providers` gains a network library or a Tauri network plugin, if an HTTP client is
  built anywhere else, if raw sockets appear, if the UI uses `fetch`, beacons or web sockets, if
  an unknown host name appears in the code, if the CSP allows a remote origin, or if the
  username-check client is used outside its command.
- **CSP**: the page itself may only talk to Vestige's own process (`ipc.localhost`).
- **The list is published and checked.** `docs/egress.md` lists every host Vestige can
  contact. It is generated from the allowlists in the code, and a test fails when the file and
  the code differ (`crates/providers/tests/egress_doc.rs`).

### The Requests sent page

The **Requests sent** page shows every request Vestige's own process sent since it was
opened: host, time, purpose, the kind of personal data it carried (an email address, 5
characters of a password fingerprint, or a username), and sizes. It is recorded inside the one
client that sends requests, so a request cannot be sent without being listed; retries are
listed too, and requests that never left (offline mode, a refused host) are not. Tested with a
stand-in server: one entry per request received by the server.

- **No personal data in it.** An entry holds no address, username, password, path or query.
  A site that puts the username in its host name is listed as `*.example.com` (tested).
- **This session only.** The ledger is kept in memory (10,000 entries at most; older ones are
  dropped and the page says how many). Closing Vestige, "Clear the list" or "Delete all my
  data" erases it. Nothing of it is written to disk.
- **Sizes are approximate.** "Sent" is the size of the request as text (address and headers)
  before encryption and compression, not what a network tool would count on the wire.
  "Received" is the size of the answer's body.
- **It covers Vestige only.** Connections made by WebView2 itself are not Vestige's requests
  and cannot be seen from inside Vestige; they are not on the page, and the page says so.
  For those, see the measurements below (`cargo xtask netcheck`).
- The page also lists the hosts Vestige is able to contact: the lookup services, the hosts of
  the username check, and the opt-in sites with their on/off state.

## The window's web engine (WebView2)

Vestige draws its window with **Microsoft Edge WebView2**, a component of Windows. WebView2 is
Microsoft's software, not Vestige's, and it can contact Microsoft on its own.

What we measured on 2026-11-14 (release build, Windows, WebView2, fresh WebView2 profile,
two minutes after launch, every TCP connection of the app's processes recorded and Chromium's
network log enabled):

| | Without restrictions | With Vestige's WebView2 flags |
|---|---|---|
| Vestige's own process | No connections | No connections |
| `edge.microsoft.com` (component updates) | Yes, after about 60 s | **None** |
| `config.edge.skype.com` (Microsoft feature configuration) | Yes | **None** |
| `ecs.nel.measure.office.net` (error report about the above) | Yes | **None** |
| `wpad` lookup on the local network (proxy auto-detection) | Yes | **None** |
| One connection from the WebView2 main process to a Microsoft Outlook/Office 365 server | Yes | **Still there** |

The flags Vestige passes to WebView2 (in `app/src-tauri/tauri.conf.json`, checked by a test):
`--disable-background-networking --disable-component-update --disable-domain-reliability
--no-proxy-server --no-pings --disable-sync --disable-crash-reporter --metrics-recording-only`,
plus Tauri's default `--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection`.

**The remaining connection (first measurement):** an encrypted (TLS) connection to an address in Microsoft's
Outlook/Office 365 front-end pool (the same servers as `outlook.office365.com` and
`substrate.office.com`; the server's certificate covers `outlook.com`, `*.office.com`,
`*.office365.com` and `*.live.com`). It is made by WebView2 itself, outside Chromium's network
stack, a few seconds to about 40 seconds after launch. We could not identify which Microsoft
service it is or what it sends: that would need a packet capture with administrator rights. No
Vestige data is given to WebView2 to send: the page only talks to Vestige's own process
(`ipc.localhost`, `tauri.localhost`), and lookups are made by Vestige's process, not by the page.

**Measurements of 2026-11-15, after steps 5 and 6** (`cargo xtask netcheck --seconds 120`, release build
with the flags). Three runs the same day. Addresses are given as Microsoft's
address ranges, not the exact server, because the server Microsoft picks depends on where the
measuring PC is:

| Run | Vestige's own process | Chromium's network log | WebView2 process |
|---|---|---|---|
| Morning | 0 connections | 0 hosts besides `tauri.localhost` / `ipc.localhost` | 1 connection: a Microsoft address in `52.96.0.0/12`, port 443, at +116.5 s (Outlook/Office 365 pool) |
| Afternoon | 0 connections | 0 hosts besides `tauri.localhost` / `ipc.localhost` | 2 connections: a Microsoft address in `40.96.0.0/12`, port 443, at +32.4 s (certificate for `outlook.com`, `*.live.com`, `*.office.com`) and a Microsoft address in `52.96.0.0/12`, port 443, at +32.1 s (certificate for `odc.officeapps.live.com`, `*.officeapps.live.com`) |
| Evening, after step 6 | 0 connections | 0 hosts besides `tauri.localhost` / `ipc.localhost` | 1 connection: a Microsoft address in `52.96.0.0/12`, port 443, at +58.5 s (Outlook/Office 365 address range; certificate not read) |

**It varies from run to run.** Across all runs so far: one or two connections, to Microsoft
Outlook/Office servers, between about 4 and 117 seconds after launch, and none at all in one
45-second run. A short measurement can miss them. The `officeapps.live.com` address was seen for
the first time in the afternoon run. Both are opened by the WebView2 process outside Chromium's
network stack, so we see the address and the server's certificate but not what is sent.

**An untested guess (2026-11-14), now unlikely:** these connections may come from other Microsoft
software on the measuring PC (for example Office or Outlook components) that loads into every
WebView2 window. See the investigation of 2026-12-06 below: no such component was loaded.

Measurement entries below keep the page names of their date (My connections is now My computer,
Network ledger is now Requests sent).

**Investigation of 2026-12-06** (owner's request: what triggers them, and can a setting stop
them). Release build, throwaway data folder, `cargo xtask netcheck --seconds 120`, which now
also records which WebView2 process opened each connection (`--type=` on its command line):

- **Which process.** The connection comes from the **main WebView2 process** (the one with no
  `--type=`), not from its network process. That is why Chromium's network log never names it:
  it does not go through Chromium's network stack.
- **What is loaded in that process.** Its module list, taken during a run, holds Edge's own
  files (`msedge.dll`, `msedge_elf.dll`) and Windows libraries, including `WINHTTP.dll`; no
  Office, Outlook or account-broker module. So the earlier guess (Office components loading
  into WebView2) looks wrong; the connection is made by Edge's own code in that process.
- **What Microsoft documents.** WebView2's data-privacy, policy, browser-features and
  environment-options pages (read 2026-12-06) mention no Outlook, Office or sign-in servers.
  Single sign-on with the Windows account is off by default and Vestige also turns it off
  (`AllowSingleSignOnUsingOSPrimaryAccount = false`). The only other documented switches that
  could matter are SmartScreen (already off through the flags), the Experimentation and
  Configuration Service (a machine-wide policy in the registry, outside Vestige's reach) and
  tracking prevention (`EnableTrackingPrevention`, an environment option).
- **Tracking prevention off: tried, not kept** (owner's decision: keep it only if it reduces
  connections). Release build with `EnableTrackingPrevention = false` added, three runs, against
  three runs of the same build without it, same day, same throwaway setup. WebView2
  connections per 120-second run: **with tracking prevention on (unchanged): 1, 0, 1**
  (Microsoft addresses in `40.96.0.0/12`, at +9.6 s and later, from the main WebView2 process);
  **with it off: 1, 0, 0** (one connection to a Microsoft address in `52.96.0.0/14`, at
  +21.1 s, from the main WebView2 process). Vestige's own process: 0 in all six runs; all 8
  flags present. The same connection still happens with the option off, and one connection
  fewer in three runs is within the usual run-to-run variation (0 to 3 per run since
  2026-11-14), so it does not stop the connection. The option was removed again.
- **Final build of 2026-12-06** (after the review fixes, tracking prevention unchanged), one
  more run: Vestige 0 connections, WebView2 0, all 8 flags present.
- **Still unknown:** what the connection sends (it is encrypted, and only its address and
  certificate are visible). Finding out would need a TLS-intercepting proxy, which Vestige's
  measurements do not use.

**Measurement of 2026-11-16, after the window hardening** (`cargo xtask netcheck --seconds 120`,
release build, throwaway data folder, private WebView2 profile, custom crash reporting on):

| Vestige's own process | Chromium's network log | WebView2 process |
|---|---|---|
| 0 connections | 0 hosts besides `tauri.localhost` / `ipc.localhost` | 1 connection: a Microsoft address in `40.96.0.0/12`, port 443, at +48.0 s (Outlook/Office 365 address range; certificate not read) |

A second run the same day, after the privacy audit fixes, gave the same picture: Vestige 0
connections, Chromium's log 0 outside hosts, WebView2 1 connection (a Microsoft address in `40.96.0.0/12`, port 443,
at +58.4 s).

A third run that evening, after the username-in-host sites became opt-in, showed **no**
WebView2 connection at all in 120 seconds (Vestige 0, Chromium's log 0 outside hosts). That is
the run-to-run variation described above, not a change: nothing in that step touches the
window. Do not read it as "the connection is gone".

**Measurement of 2026-11-17, after the password generator** (`cargo xtask release --no-bundle`,
then `cargo xtask netcheck --seconds 60`, throwaway data folder): Vestige 0 connections,
Chromium's log 0 hosts besides `tauri.localhost` / `ipc.localhost`, WebView2 0 connections in
60 seconds; all 8 flags present, profile inside the throwaway folder and deleted at exit, real
data folder unchanged. 60 seconds is shorter than the earlier 120-second runs and can miss the
Microsoft connection described above. The generator itself was not used during the run (the
measurement starts no action); it makes no network request by design (flow test: Network
ledger stays empty).

**Measurement of 2026-11-17, after My connections review 1** (`cargo xtask release
--no-bundle`, then `cargo xtask netcheck --seconds 90`, throwaway data folder): Vestige 0
connections; Chromium's log 0 hosts besides `tauri.localhost` / `ipc.localhost`; WebView2 1
connection, a Microsoft address in `52.96.0.0/12`, port 443, at +32.8 s (the Outlook/Office 365
range described above); all 8 flags present, profile deleted at exit, real data folder
unchanged. My connections was not opened during the run (the measurement starts no action);
it reads local tables only and makes no request by design (flow test: Network ledger empty).

**Measurement of 2026-11-17, after My connections review 2** (`cargo xtask release`, then
`cargo xtask netcheck --seconds 90`, throwaway data folder): Vestige 0 connections; Chromium's
log 0 hosts besides `tauri.localhost` / `ipc.localhost`; WebView2 1 connection, a Microsoft
address in `40.96.0.0/12`, port 443, at +10.2 s (the Outlook/Office 365 range described
above); all 8 flags present, profile deleted at exit, real data folder unchanged. The page was
not opened during the run; the country lookups are local by design (bundled database, no
request; flow test: Network ledger empty).

**Measurement of 2026-11-17, after the best-practices page** (`cargo xtask release
--no-bundle`, then `cargo xtask netcheck --seconds 90`, throwaway data folder): Vestige 0
connections; Chromium's log 0 hosts besides `tauri.localhost` / `ipc.localhost`; WebView2 0
connections in 90 seconds; all 8 flags present, profile deleted at exit, real data folder
unchanged. No link was opened during the run (links open only on the user's click, in the
user's browser).

**Measurement of 2026-11-18, after release readiness (step 4)** (`cargo xtask release
--no-bundle`, then `cargo xtask netcheck --seconds 90`, throwaway data folder): Vestige 0
connections; Chromium's log 0 hosts besides `tauri.localhost` / `ipc.localhost`; WebView2 0
connections in 90 seconds; all 8 flags present, profile deleted at exit, real data folder
unchanged. The JSON export is built and written on this computer only (flow test: the
Network ledger does not grow).

**Measurement of 2026-11-18, after the username-check and Wi-Fi fixes**
(`cargo xtask release --no-bundle --auditable`, then `cargo xtask netcheck --seconds 90`,
throwaway data folder): Vestige 0 connections; Chromium's log 0 hosts besides
`tauri.localhost` / `ipc.localhost`; WebView2 1 connection, to a Microsoft address in
`40.96.0.0/12` (the Outlook / Office 365 front door already described above), about 10 seconds
after start; all 8 flags present, profile deleted at exit, real data folder unchanged. No check
was started during the run. The embedded dependency list (`--auditable`) changes nothing on the
network.

**Measurement of 2026-11-18, after the Simple and Advanced views** (`cargo xtask release
--no-bundle`, then `cargo xtask netcheck --seconds 90`, throwaway data folder): Vestige 0
connections; Chromium's log 0 hosts besides `tauri.localhost` / `ipc.localhost`; WebView2 1
connection, to a Microsoft address in `40.96.0.0/12` (the same front door), about 15 seconds
after start; all 8 flags present, profile deleted at exit, real data folder unchanged. The
display choice is a local setting: switching views sends nothing (flow test: the Network ledger
does not grow).

**Measurement of 2026-11-18, final pre-push audit** (`cargo xtask release --no-bundle`, then
`cargo xtask netcheck --seconds 90`, throwaway data folder): Vestige 0 connections; Chromium's
log 0 hosts besides `tauri.localhost` / `ipc.localhost`; WebView2 1 connection, to a Microsoft
365 address in `52.96.0.0/14` (the same kind of Office front door as above), about 8 seconds
after start; all 8 flags present, profile deleted at exit, real data folder unchanged. Built
files (executable, WebAssembly) and the 15 SBOM files scanned: nothing found.

**Measurement of 2026-11-19, after the new logo and the docs clean-up** (`cargo xtask release`,
then `cargo xtask netcheck`, 120 s, throwaway data folder): Vestige 0 connections; Chromium's
log 0 hosts besides `tauri.localhost` / `ipc.localhost`; WebView2 1 connection, to a Microsoft
address in `52.96.0.0/14` (the same Office front door as above), about 59 seconds after start;
all 8 flags present, real data folder unchanged. This time the profile folder was still there
right after the app closed (WebView2 had not released it yet); it is deleted at the next start.
No check was started during the run. Built files (executable, installer, WebAssembly) scanned:
nothing found.

**Measurement of 2026-12-11 (night), version 1.0.0 with the refreshed data** (`cargo xtask
release`, installer test passed, then `cargo xtask netcheck`, 120 s, throwaway data folder):
Vestige 0 connections; WebView2 1, to the Office front door (`52.96.0.0/14`, see above);
Chromium's log 0 hosts besides `tauri.localhost` / `ipc.localhost`. All 8 flags present,
profile folder deleted at exit, real data folder unchanged. Built files (executable,
installer, WebAssembly) scanned: nothing found.

**Measurement of 2026-12-11 (evening), after Learn was published and the My computer
Dashboard** (`cargo xtask release --no-bundle`, then `cargo xtask netcheck`, 120 s, throwaway
data folder): Vestige 0 connections; WebView2 0; Chromium's log 0 hosts besides
`tauri.localhost` / `ipc.localhost`. All 8 flags present, profile folder deleted at exit, real
data folder unchanged. Built files scanned: nothing found. The world map is bundled in the
WebAssembly (no request); the Npcap link opens only after the two-step notice.

**Measurement of 2026-12-11, after the one-screen first run and the Learn catalogue**
(`cargo xtask release --no-bundle`, then `cargo xtask netcheck`, 120 s, throwaway data folder):
Vestige 0 connections; WebView2 1, to the Office front door (`52.96.0.0/14`, see above);
Chromium's log 0 hosts besides `tauri.localhost` / `ipc.localhost`. All 8 flags present, real
data folder unchanged. Built files scanned: nothing found. Learn lists links only; nothing is
fetched, and a link opens only after the two-step "leaves Vestige" notice (checked in the window).

**Measurement of 2026-12-06 (night), after packet capture (expert mode)** (`cargo xtask
release --no-bundle`, then `cargo xtask netcheck`, 120 s, throwaway data folder): Vestige 0
connections; WebView2 0; Chromium's log 0 hosts besides `tauri.localhost` / `ipc.localhost`. All
8 flags present, real data folder unchanged. Built files scanned: nothing found. Window test in
demo mode only (made-up packets, no capture library on this computer): servers named, data per
program on Windows, the Packet capture card, both languages; the screenshot script refused to
take a picture while demo mode was off.

**Measurement of 2026-12-06 (evening), after the Windows firewall reader, the Traffic opt-ins
and expert-mode detection** (`cargo xtask release --no-bundle`, then `cargo xtask netcheck`,
120 s, throwaway data folder): Vestige 0 connections; Chromium's log 0 hosts besides
`tauri.localhost` / `ipc.localhost`; WebView2 1 connection, to a Microsoft address in
`40.96.0.0/12` (the Office front door already listed under "Still open"). All 8 flags present,
profile deleted at exit, real data folder unchanged. Built files scanned: nothing found. Window
test with both opt-ins on (throwaway folder, real watching never screenshotted): a day row
appeared after Stop, programs seen in the first watch were no longer "first time" in the
second, and turning both off removed Past days. CPU while watching: Vestige 0.65 % of one
core, with the window about 3.5 %.

**Measurement of 2026-12-06, after Traffic and Firewall phases 1 to 4**
(`cargo xtask release --no-bundle`, then `cargo xtask netcheck`, 120 s, throwaway data folder,
nothing watched): Vestige 0 connections; Chromium's log 0 hosts besides `tauri.localhost` /
`ipc.localhost`; WebView2 0 connections in this run. All 8 flags present, profile deleted at
exit, real data folder unchanged. Built files scanned: nothing found. `vestige-app.exe`:
52,166 KiB. Watching itself sends nothing: Requests sent stayed at "nothing yet" through the
window test, and the flow test `traffic_reads_only_while_watching_and_sends_nothing` proves it.

**Measurement of 2026-12-05, after the owner's decisions** (leak wording, Clean a file
labels, full usernames on found profiles, Menu button; `cargo xtask release --no-bundle`,
then `cargo xtask netcheck`, 120 s, throwaway data folder, no file opened): Vestige 0
connections; Chromium's log 0 hosts besides `tauri.localhost` / `ipc.localhost`; WebView2 0
connections in this run. All 8 flags present, profile deleted at exit, real data folder
unchanged. Built files scanned: nothing found. `vestige-app.exe`: 51,829 KiB.

**Measurement of 2026-12-02, after the polish pass** (`cargo xtask release --no-bundle`, then
`cargo xtask netcheck`, 120 s, throwaway data folder, no file opened): Vestige 0 connections;
Chromium's log 0 hosts besides `tauri.localhost` / `ipc.localhost`; WebView2 1 connection, to a
Microsoft address in `52.96.0.0/14` (the Office front door), about 82 seconds after start. All
8 flags present, profile deleted at exit, real data folder unchanged. Built files scanned:
nothing found. `vestige-app.exe`: 51,813 KiB.

**Measurement of 2026-12-02, after Clean a file phase 3** (`cargo xtask release --no-bundle`,
then `cargo xtask netcheck`, 120 s, throwaway data folder, no file opened): Vestige 0
connections; Chromium's log 0 hosts besides `tauri.localhost` / `ipc.localhost`; WebView2 1
connection, to a Microsoft address in `40.96.0.0/12` (the Office front door, as in earlier
runs), about 23 seconds after start. All 8 flags present, profile deleted at exit, real data
folder unchanged. Built files scanned: nothing found. `vestige-app.exe`: 51,793 KiB.

**Measurements of 2026-11-30, after Clean a file** (`cargo xtask release --no-bundle`, then
`cargo xtask netcheck` twice, 120 s each, throwaway data folder, no file opened): Vestige 0
connections both times; Chromium's log 0 hosts besides `tauri.localhost` / `ipc.localhost` both
times; all 8 flags present; real data folder unchanged. WebView2's own processes: first run 3
connections, to Microsoft addresses in `20.190.0.0/16`, `52.110.0.0/16` and `52.96.0.0/12`,
at about 75 s; second run 1 connection, to the Microsoft front door in `52.96.0.0/12` already
documented above. They do not appear in Chromium's network log, so they come from the WebView2
runtime itself (outside Vestige's control, see "The window's web engine"); earlier runs showed
0 or 1. Built files scanned: nothing found. `vestige-app.exe`: 51,714 KiB.

**Measurement of 2026-11-28, after phone numbers** (`cargo xtask release --no-bundle`, then
`cargo xtask netcheck`, 120 s, throwaway data folder): Vestige 0 connections; WebView2 0
connections during this run; Chromium's log 0 hosts besides `tauri.localhost` /
`ipc.localhost`. All 8 flags present, real data folder unchanged. No check was started (the
phone check sends nothing; the flow test proves it with a mock server and the ledger). Built
files scanned: nothing found. `vestige-app.exe` grew from 42,544 KiB to 50,258 KiB with the
phone data and metadata.

**Measurement of 2026-11-28, after the rough-edge fixes** (`cargo xtask release --no-bundle`,
then `cargo xtask netcheck`, 120 s, throwaway data folder): Vestige 0 connections; WebView2 0
connections during this run (its Office front-door connection did not occur in these 120 s);
Chromium's log 0 hosts besides `tauri.localhost` / `ipc.localhost`. All 8 flags present, real
data folder unchanged. No check was started. Built files scanned: nothing found.

**Measurement of 2026-11-28, after UI v3 batch 3** (`cargo xtask release --no-bundle`, then
`cargo xtask netcheck`, 120 s, throwaway data folder): Vestige 0 connections; Chromium's log 0
hosts besides `tauri.localhost` / `ipc.localhost`; WebView2 1 connection, to a Microsoft address
in `52.96.0.0/14` (the same Office front door), about 97 seconds after start. All 8 flags
present, real data folder unchanged. No check was started. Built files scanned: nothing found.

**Measurement of 2026-11-28, after the new Home** (`cargo xtask release --no-bundle`, then
`cargo xtask netcheck`, 120 s, throwaway data folder): Vestige 0 connections; Chromium's log 0
hosts besides `tauri.localhost` / `ipc.localhost`; WebView2 1 connection, to a Microsoft address
in `52.96.0.0/14` (the same Office front door), about 116 seconds after start. All 8 flags
present, profile deleted at exit, real data folder unchanged. No check was started (the password
check on the Password maker uses the existing Pwned Passwords host only, covered by the flow
test). Built files (executable, WebAssembly) scanned: nothing found.

**Measurement of 2026-11-22, after UI v3 batch 1** (`cargo xtask release --no-bundle`, then
`cargo xtask netcheck`, 120 s, throwaway data folder): Vestige 0 connections; Chromium's log 0
hosts besides `tauri.localhost` / `ipc.localhost`; WebView2 1 connection, to a Microsoft address
in `52.96.0.0/14` (the same Office front door), about 87 seconds after start; the address in
`20.190.128.0/18` seen in the previous run did not come back. All 8 flags present, profile
deleted at exit, real data folder unchanged. No check was started. Built files (executable,
WebAssembly) scanned: nothing found.

**Measurement of 2026-11-21, after "My computer reads nothing until asked"** (`cargo xtask
release --no-bundle`, then `cargo xtask netcheck`, 120 s, throwaway data folder): Vestige 0
connections; Chromium's log 0 hosts besides `tauri.localhost` / `ipc.localhost`; WebView2 2
connections, about 98 seconds after start, to a Microsoft address in `40.96.0.0/12` (Office
front door, as in earlier runs) and to a Microsoft address in `20.190.128.0/18`, not seen in
earlier runs; neither is in Chromium's log, so they come from WebView2's own services, not from
the page. This change only touched the window's code and My computer; to be watched in the
next measurements. All 8 flags present, profile deleted at exit, real data folder unchanged.
No check was started. Built files (executable, WebAssembly) scanned: nothing found.

**Measurement of 2026-11-21, after the French readability pass** (`cargo xtask release
--no-bundle`, then `cargo xtask netcheck`, 120 s, throwaway data folder): Vestige 0 connections;
Chromium's log 0 hosts besides `tauri.localhost` / `ipc.localhost`; WebView2 1 connection, to a
Microsoft address in `52.96.0.0/14` (the same Office front door), about 88 seconds after start;
all 8 flags present, profile deleted at exit, real data folder unchanged. No check was started.
Built files (executable, WebAssembly) scanned: nothing found.

**Measurement of 2026-11-21, after the Simple texts rewrite** (`cargo xtask release
--no-bundle`, then `cargo xtask netcheck`, 120 s, throwaway data folder): Vestige 0 connections;
Chromium's log 0 hosts besides `tauri.localhost` / `ipc.localhost`; WebView2 0 connections in this
run; all 8 flags present, profile deleted at exit, real data folder unchanged. No check was started.
Built files (executable, WebAssembly) scanned: nothing found.

**Measurement of 2026-11-21, after Simple mode v2 batch B** (`cargo xtask release
--no-bundle`, then `cargo xtask netcheck`, 120 s, throwaway data folder): Vestige 0 connections;
Chromium's log 0 hosts besides `tauri.localhost` / `ipc.localhost`; WebView2 1 connection, to a
Microsoft address in `52.96.0.0/14` (the same Office front door), about 13 seconds after start;
all 8 flags present, profile deleted at exit, real data folder unchanged. No check was started.
Built files (executable, WebAssembly) scanned: nothing found.

**Measurement of 2026-11-21, after Simple mode v2 batch A** (`cargo xtask release
--no-bundle`, then `cargo xtask netcheck`, 120 s, throwaway data folder): Vestige 0 connections;
Chromium's log 0 hosts besides `tauri.localhost` / `ipc.localhost`; WebView2 0 connections in this
run (the earlier runs saw one to Microsoft's Office front door; it does not happen every time);
all 8 flags present, profile deleted at exit, real data folder unchanged. No check was started.
Built files (executable, WebAssembly) scanned: nothing found.

**Measurement of 2026-11-21, after the best-practices drafts and docs** (`cargo xtask release
--no-bundle`, then `cargo xtask netcheck`, 120 s, throwaway data folder): Vestige 0 connections;
Chromium's log 0 hosts besides `tauri.localhost` / `ipc.localhost`; WebView2 1 connection, to a
Microsoft address in `52.96.0.0/14` (the same Office front door), about 7 seconds after start;
all 8 flags present, profile deleted at exit, real data folder unchanged. Built files scanned:
nothing found.

**Measurement of 2026-11-20, after the Linux keyring and clipboard** (Windows build; the
clipboard code moved to its own crate, unchanged on Windows) (`cargo xtask release --no-bundle`,
then `cargo xtask netcheck`, 120 s, throwaway data folder): Vestige 0 connections; Chromium's log
0 hosts besides `tauri.localhost` / `ipc.localhost`; WebView2 1 connection, to a Microsoft
address in `52.96.0.0/14` (the same Office front door), about 73 seconds after start; all 8
flags present, profile deleted at exit, real data folder unchanged. Built files (executable,
WebAssembly) scanned: nothing found. The Linux build is not measured by this tool.

**Measurement of 2026-11-19, after the CI test fix** (tests-only resolver; the app's runtime is
unchanged) (`cargo xtask release --no-bundle`, then `cargo xtask netcheck`, 120 s, throwaway data
folder): Vestige 0 connections; Chromium's log 0 hosts besides `tauri.localhost` /
`ipc.localhost`; WebView2 1 connection, to a Microsoft address in `52.96.0.0/14` (the same Office
front door), about 10 seconds after start; all 8 flags present, profile deleted at exit, real
data folder unchanged.

**Measurement of 2026-11-18, after the Dashboard merge and the My connections three states**
(`cargo xtask release --no-bundle`, then `cargo xtask netcheck --seconds 90`, throwaway data
folder): Vestige 0 connections; WebView2 0 connections in 90 seconds; Chromium's log 0 hosts
besides `tauri.localhost` / `ipc.localhost`; all 8 flags present, profile deleted at exit, real
data folder unchanged.

A fourth run, after the Network ledger page was added, also showed no WebView2 connection in
120 seconds (Vestige 0, Chromium's log 0 outside hosts). Two quiet runs in a row are still
within the variation seen so far (one earlier 45-second run was quiet too).

The first run confirmed, from the command lines of the WebView2 processes: the profile folder is
inside the (throwaway) data folder in every WebView2 process, all eight of Vestige's flags
arrived, and the profile folder was deleted when the app closed. The hardening did not remove
the remaining Microsoft connection, and did not add any.

So the accurate statement is: **Vestige's own process only contacts the lookup services above,
and only when you start a check. The WebView2 runtime is Microsoft's and makes at least one
connection to Microsoft that Vestige cannot turn off.** Other WebView2 behaviour may depend on
Windows settings, policies, installed Microsoft software and the WebView2 version; we will
measure again when those change. Not yet measured: the connections during a real check (the
allowlist and its tests enforce them; no capture has confirmed it on the wire).

Microsoft's WebView2 runtime itself is updated by Windows (Microsoft Edge Update), separately
from Vestige.

**The installer** (not the app): if WebView2 is missing, Tauri's installer downloads Microsoft's
WebView2 bootstrapper and runs it (Tauri's default install mode). Windows 11 includes WebView2,
so this does not happen there; it can on Windows 10.

### How the window is locked down

Set in `app/src-tauri/src/window.rs`, `app/webview2` and `app/src-tauri/tauri.conf.json`, and
checked against the Tauri 2.12 / wry 0.57 source and Microsoft's WebView2 documentation on
2026-11-16. "Tested" means an automated test; "measured" means seen on the running release
build; anything else is set as documented but **not verified by us on the running app**.

| What | How | Status |
|---|---|---|
| Private browsing profile | WebView2 InPrivate mode | set |
| Profile folder inside Vestige's data folder | explicit user data folder | measured |
| Profile folder deleted | at exit (about 2 s of retries) and at every start, before the window exists | measured (exit), tested (start) |
| Only the app's own pages can be opened | navigation handler: `tauri.localhost` only | tested |
| No new windows, no downloads | handlers refuse all | set |
| Camera, microphone, location, notifications, clipboard reading, etc. | every permission request denied, plus a `Permissions-Policy` header that turns the features off | set |
| No password saving, no form autofill | WebView2 settings | set |
| No browser extensions, no single sign-on with the Windows account | WebView2 environment options | set |
| Crash reports not sent to Microsoft | WebView2 "custom crash reporting" (see below) | set |
| Developer tools | not compiled into release builds (Tauri) | by construction |
| Reload, print, save, view-source shortcuts (release builds) | WebView2 "browser accelerator keys" off, and the page ignores those keys | set |
| Browser context menu (release builds) | suppressed outside text fields | set |
| Strict content security policy | no remote origin, no inline script or style, no frames, workers or plugins | tested |
| JavaScript prototypes frozen | Tauri `freezePrototype` | tested |
| The page can call Vestige's own commands only | no Tauri API permission at all, no remote access; unused Tauri commands are removed from the build | tested |

**External links.** The window never navigates to a link. A link opens in your default
browser only from the best-practices page, after two clicks (see "The best-practices page");
other addresses (help pages, public profiles) are shown as text for you to copy.

**Crash reports.** By default, WebView2 sends crash dumps of its own processes to Microsoft,
subject to the Windows diagnostic data setting. Vestige creates its WebView2 environment with
custom crash reporting turned on; Microsoft's documentation says that Windows then does not
send crash data to Microsoft. We did not cause a crash to verify it. Crash dumps stay in the
`EBWebView` folder, which Vestige deletes at exit and at start. If the custom environment
cannot be created, Vestige falls back to the standard one (same flags and folder, default
crash reporting) and logs a warning.

**Diagnostic data.** Microsoft's documentation says WebView2 collects *required* diagnostic
data regardless of settings, and more (optional browser diagnostic data) when the Windows
diagnostic data setting allows it. Vestige cannot change that. On Windows, Vestige shows a
one-time notice saying so, with an optional tip: Windows Settings > Privacy & security >
Diagnostics & feedback, turn off optional diagnostic data. The notice's French menu names have
not been checked on a French Windows.

**The flags are not a guarantee.** Microsoft documents browser flags as a development aid that
"might be removed or altered at any time"; of ours, only `no-proxy-server` and the
`msSmartScreenProtection` feature appear in its documentation. The others are Chromium
switches we keep because the measurements above show what they remove and no harm. That is
why we measure again after every step and after WebView2 updates.

**What stays out of reach.** The web engine itself is Microsoft's code: Vestige limits what
the page can do and what it is given, but cannot audit WebView2 or wipe its memory.

### Where WebView2 keeps its data

Confirmed on 2026-11-15, and again on 2026-11-16, by reading the command lines of the WebView2
processes started by the release build: the profile and cache are in the `EBWebView` folder
inside Vestige's own data folder (`%LOCALAPPDATA%\ca.vestige.desktop\EBWebView` for the
installed app), and it runs as an embedded WebView (`--embedded-browser-webview=1`). It does
not use an Edge, Brave or any other browser profile. Only the program files are shared: the
WebView2 runtime that comes with Windows. The folder is deleted when Vestige closes and
before each start; the window runs in private mode and keeps nothing between sessions
(settings such as theme and language are in Vestige's encrypted database, not in the browser
profile).

To check it yourself: open Task Manager, Details tab, add the "Command line" column, find the
`msedgewebview2.exe` process whose command line contains `--webview-exe-name=vestige-app.exe`,
and read its `--user-data-dir`.

### How to measure again (after every step)

```powershell
cargo xtask release --no-bundle       # release build, production CSP, no machine paths
cargo xtask netcheck --seconds 120     # writes target\tmp\netcheck\report.md
```

`netcheck` starts the release build with a **throwaway data folder** (in `target\tmp\netcheck`,
deleted afterwards): the database, the WebView2 profile and the keys of that run are all there
or in memory, and your real data and Credential Manager entries are never opened. It compares
your real data folder before and after and fails if anything changed. With Chromium's network
log on, it records every TCP connection of the app and its WebView2 child processes every
250 ms, closes the app like the close button does, and reports remote addresses, which process
opened them, the host names in the network log, where WebView2 kept its profile, which flags
reached it, and whether the profile was deleted at exit. It starts no lookup: it measures what
the app does on its own. (This rule exists because an earlier measurement, on 2026-11-15, ran
the new build on the real database and migrated it. Since 2026-11-16 no test, demo or
measurement can open the real data: see `docs/development.md`.) Limits: a
connection that opens and closes within 250 ms can be missed, and connections made outside
Chromium's network stack show an address but no host name.

## The password generator

- Made in Vestige's process with the operating system's secure random generator
  (`getrandom`, which calls `ProcessPrng` on Windows), with unbiased selection: a random byte
  is used only below the largest multiple of the alphabet size that fits in a byte, so every
  character has exactly the same chance (tested over all 256 byte values). "At least one of each
  kind" draws again until the rule is met, so every qualifying password stays equally likely
  and the strength shown (bits) is exact, computed from the real options.
- No network at all. Nothing is saved but the options.
- The password is handed to the window once. The page keeps it in its state only, and clears
  it when the user leaves the page, makes a new one, or after 5 minutes. The backend wipes its
  own copies (`zeroize`). Copies made by the IPC layer and the web engine (JavaScript strings,
  the rendered text) cannot be wiped with certainty; see "Memory of the window" below.
- **Copy** goes through the backend, not the page: the WinRT clipboard API (safe calls in the
  `windows` crate, no plugin). Each copy asks Windows to keep it out of clipboard history
  (Win+V) and out of cloud clipboard sync, and carries a private marker. After 30 seconds, and
  when Vestige closes, the clipboard is cleared only if it still holds Vestige's copy. The copy
  is not flushed, so it does not outlive Vestige. The copy command accepts only text the
  generator could have made (length 8 to 128, its characters only).
- **How Vestige knows the clipboard still holds its copy.** Each copy carries a private
  clipboard format, `Vestige.GeneratedPassword`. Before clearing, Vestige asks Windows only
  whether that format is on the clipboard (`DataPackageView.Contains`), which looks at the
  list of formats on offer; it never asks for any data, so it never reads, logs or keeps what
  another app copied. If that format is present, Vestige empties the clipboard; if anything
  else was copied since, the format is gone and the clipboard is left alone.
  Why not the clipboard sequence number (the usual way to tell whether the clipboard
  changed): the only call that gives it, `GetClipboardSequenceNumber`, is an `unsafe` function
  in the `windows` crate, and the project keeps `unsafe` to the files the owner approved
  (`app/webview2`, 2026-11-17; `crates/capture/src/pcap.rs` for expert mode, 2026-12-06). The marker gives the same answer without reading content.
  Microsoft's API is built so that asking about a format transfers no data; this is on the
  native checklist (A15) and not yet confirmed on a running system.
- Not verified yet on the running app: that Windows clipboard history and cloud sync honour
  the request, that the 30-second clear works natively, and that the format check transfers
  no data (the flow tests use a stand-in clipboard). Other clipboard managers may ignore the request and keep a copy; the page says
  so.
- **Linux** (`crates/clipboard`, through `arboard`, X11 and Wayland, pure Rust, no libX11 or
  libwayland): the copy carries the `x-kde-passwordManagerHint` type that KDE's Klipper and
  other clipboard managers use to skip passwords (others may ignore it). Linux clipboards are
  served by the program that copied: on X11 (and GNOME on Wayland, through XWayland, the default
  on Ubuntu 24.04) clearing lets go of the clipboard, and arboard does that only while Vestige
  still owns it, so a later copy by another program stays and nothing is read. On Wayland
  compositors with the data-control protocol (KDE, wlroots), clearing lists the offered types
  only (no content) and clears when they are text with the password hint: a password copied
  afterwards by another password manager has the same types and would be cleared too. The copy
  disappears when Vestige closes. Not verified on a running Linux system yet (native checklist
  A26).

## The OS keychain on Linux

The database key and the cache key are kept in the desktop's Secret Service (GNOME Keyring,
KWallet) through `dbus-secret-service-keyring-store`, under the service names `Vestige`
(installed app) and `Vestige-dev` (development builds); throwaway folders keep keys in memory
only. The connection to the keyring always uses an encrypted session (Diffie-Hellman and AES,
pure Rust), never a plain one, so the key does not cross the session bus in clear text. The
keyring is unlocked with the user's login, like any other secret it holds: anyone who can use
the unlocked session can read it, as on Windows. If no keyring service is running (a minimal
desktop, an SSH session), Vestige refuses to open its data and says why, in the app and the CLI
(exit 5): there is no key file and no fallback. Not verified on a running Linux system yet
(native checklist A26).

## My computer: Connections and Wi-Fi

- **When it reads: only when asked** (owner's rule, 2026-11-21). Opening the app or the page
  reads nothing: no process list, no connections, no Wi-Fi state, no country lookup (the
  bundled country database is opened on the first look, not at start). The page explains what
  it looks at and reads once after "Look at my computer"; Refresh reads again only on a click;
  leaving the page stops reading. Two opt-ins: "Remember my choice" (saved, off by default, can
  be turned off in Settings) reads as soon as the page opens, and the Advanced auto-refresh
  (page state only, off by default) reads every 30 seconds while the page is open. Guarded by
  `my_computer_reads_nothing_until_asked` in `xtask/tests/workspace_guard.rs` (the window can
  read only through one function that needs proof of a click or an opt-in) and by the flow test
  of the same name (counts reads: none from start-up, a check, a username check or any other
  page).
- **What it reads:** the operating system's own connection tables, at that moment.
  - Windows: the IP Helper TCP and UDP tables through `netstat2`, and process names and
    folders through `sysinfo`. These two crates keep the `unsafe` Windows calls inside them;
    Vestige's code has none.
  - Linux: `/proc/net/{tcp,tcp6,udp,udp6}` and `/proc/<pid>/{fd,comm,exe}` with the standard
    library.
  - No administrator or root rights are asked for. Without them, a program's folder is
    readable only for the user's own programs (Windows: non-elevated). On Linux, connections
    of other users' programs and system services get no program at all; the page counts them
    as unidentified and says why.
- **What it never does:** no network request, no reverse DNS, no online lookup of any
  address. The country and network owner come from the DB-IP Lite databases bundled in the
  app (`crates/dbip-data`, CC BY 4.0, read from bytes with `maxminddb`, never memory-mapped):
  a lookup is a search in those bytes on this computer. Only internet addresses are looked up;
  private and local addresses never are. The app never downloads or updates the databases;
  they are refreshed by hand before a release (`docs/data-sources.md`). Nothing is saved
  to the database, the history, the PDF or a log; the backend logs only the command name.
  The snapshot goes to the window and is dropped when the user leaves the page. The Network
  ledger stays empty for this feature (flow test).
- **What the window gets:** program names, remote addresses and ports, listening ports,
  process numbers, and program folders with the user's home folder replaced by
  `%USERPROFILE%` or `~`, so the user name does not appear on screen or in a screenshot.
  Local addresses of this computer are not sent to the window.
- **The reviewed list** (`crates/connections/known-programs.yaml`): each entry names an
  official source and a `last_verified` date, checked by tests. A match is by process name
  only, which anyone can copy. Where the list gives the usual folder and the real folder is
  readable and different, the program is shown as "take a look", not as known. When the folder
  cannot be read, the page says only the name was checked. Not being on the list is never
  called harmful.
  Windows' own "System" process (process 4) is not on the list, because no Microsoft page
  documents it that the list could cite; it stays "take a look" with a calm note that Windows
  file and printer sharing listens on ports 139 and 445.
- **"Where does it go?"** counts the internet connections by country and by network operator,
  with how many addresses the database could place. It is never saved and makes no judgement:
  no country is "good" or "bad". The page says the country is approximate and never proof
  (where an address is located or registered, not who owns or controls the server), and shows
  the DB-IP and GeoNames attributions.
- **Wi-Fi card:** protection type, encryption and signal bars only.
  - Windows: WinRT `NetworkInformation`. The internet connection profile first; if it is not
    Wi-Fi (a VPN, or a cable, reports itself as the internet connection), the Wi-Fi adapter's
    own connected profile from `GetConnectionProfiles`, and the card then says another
    connection carries the internet traffic. Of a profile only `IsWlanConnectionProfile`,
    `GetNetworkConnectivityLevel`, `NetworkSecuritySettings` and `GetSignalBars` are read (safe
    calls in the `windows` crate; no location consent is involved).
  - Linux: signal bars only, from `/proc/net/wireless`. The protection type would need
    NetworkManager over D-Bus (a dependency not approved).
  - The network name (SSID), the access point's hardware address, the channel and the location
    are never read; a test fails if the Wi-Fi code mentions the calls that return them.
- **Three states (2026-11-18):** "Known" (on the reviewed list), "Not on Vestige's list yet"
  (neutral: most programs are normal), "Take a look" only for a real anomaly (a listed name in
  another folder than the documented one, a name one edit away from or looking like a system
  program's name, a program running from a temporary or Downloads folder). Matching is on the
  name the operating system reports, plus the folder where the list documents one; it cannot
  prove who made a program (the publisher is not read: that needs `unsafe` Win32 calls or a new
  dependency, see `docs/design/ux-review.md`). The list is owner-editable
  (`cargo xtask check-programs`, `docs/known-programs-editing.md`).
- **Limits stated in the app:** a snapshot can miss short connections; UDP sockets in the
  operating system's temporary port range are left out of the listening ports (programs open
  them for their own outgoing traffic); Vestige shows what the system reports, never what is
  sent, and never closes or blocks a program.
- **Demo mode and tests** use made-up connections with documentation addresses only; tests
  never read the real table (a live check exists as an ignored test that prints counts only).

### Traffic (My computer, 2026-12-05)

Design: `docs/design/traffic.md`. What it reads, and what it never does:

- **Nothing before "Start watching"** (a click only; guard test
  `traffic_reads_nothing_before_start_watching`, flow test
  `traffic_reads_only_while_watching_and_sends_nothing`, which counts reads). Then one reading
  every 2 seconds: the same connection table as the Connections tab, plus byte counters. Watching
  stops on Stop, when My computer is left, when demo mode is turned on, on "Delete all my
  data", and after 60 minutes.
- **Windows**: the network adapters' total counters (`sysinfo`'s `network` feature, no new
  crate). No bytes per program: Windows gives them only to administrators (TCP extended
  statistics), and its per-app usage call (`GetAttributedNetworkUsageAsync`) did not split
  desktop programs on the test computer (spike, design section 1.1). Activity comes from open
  and new connections.
- **Linux**: bytes per TCP connection from the kernel's `sock_diag` interface (`tcp_info`: bytes
  sent, received), through `netlink-sys` =0.8.8, `netlink-packet-core` =0.7.0 and
  `netlink-packet-sock-diag` =0.4.2 (owner's approval, 2026-12-05; already in `Cargo.lock`); the
  adapters' totals from `/proc/net/dev`. Without root, other users' connections give no counters.
  **Not yet confirmed on a real Linux machine** (the owner's Linux VM session).
- **Memory only by default.** The watch lives in the backend's memory (bounded: 200 programs,
  2,000 servers, one hour of readings) and is dropped at stop; the window keeps only what it
  shows. Nothing is exported, put in history or logged (logs: the start, the stop, counts).
- **Two opt-ins, both off by default** (Settings → Privacy and data; Advanced, and visible in
  Simple while on; 2026-12-06). *Save a summary per day*: at Stop, on leaving the page and at
  the time limit, one row per program and day (program name, bytes on Linux, new connections,
  number of servers, countries), never an address, port, folder or time of day; kept 7, 30 or
  90 days (UTC days, like Past checks), pruned at start and after each save. *Remember
  programs seen on the internet*: program names only, so "first time" means first time ever
  seen; the first watch with an empty memory only fills it. Both are encrypted in the
  database (schema v6, tables `traffic_days` and `traffic_known`; storage test checks the
  file on disk), never saved in demo mode, never in exports, history, the PDF or logs;
  turning a switch off deletes what it kept, and "Delete all my data" removes the tables with
  the database (flow test `traffic_opt_ins_are_off_by_default_save_summaries_only_and_off_deletes`).
  Trade-off said in Settings: anyone who can open the Vestige data could see which programs
  are used. A fake program with a known name still gets the temporary-folder and imitation
  checks ("Take a look" wins over "known").
- **No network request.** No HTTP client is involved (guard test); Requests sent does not
  change (flow test). No reverse DNS: servers show by address and the bundled DB-IP data only.
- **The computer's total** is the busiest adapter's count, so a VPN's tunnel and the real
  adapter are not added together; it is "about", like every byte figure (connections that
  open and close between two readings are missed, UDP is not counted per program).

### Firewall (My computer, read-only, 2026-12-05)

- Nothing is read before "Look at my firewall" (a click; guard test
  `firewall_reads_only_after_a_click_and_never_writes`); nothing is ever changed, no program is
  started, no file is written.
- **Linux**: configuration files only (`/etc/ufw/ufw.conf`, `/etc/firewalld/firewalld.conf` and
  the default zone's file, whether `/etc/nftables.conf` exists and starts with the system).
  ufw's rules and nftables' live rules need admin rights; the page says so.
- **Windows** (2026-12-06): the registry, read-only, through `windows-registry` =0.6.1 (owner's
  approval; already compiled through `reqwest`, so `cargo tree` added no crate to the lock;
  `cargo deny` and `cargo audit` pass). Keys are opened with read access only
  (`LOCAL_MACHINE.open`, `KEY_READ`); nothing is ever written. Read: the three network
  profiles (`EnableFirewall`, default inbound and outbound action; a missing value means
  Windows' documented default: inbound blocked, outbound allowed) and the rule list, from
  `SYSTEM\CurrentControlSet\Services\SharedAccess\Parameters\FirewallPolicy` and, when
  present, the group-policy copy under `SOFTWARE\Policies\Microsoft\WindowsFirewall`, which
  wins. On the test computer (standard user, counts only): all three profiles and every rule
  were readable without admin rights; no policy key was present. A key that refuses access is
  reported as "needs admin rights", never guessed. Limits: rule names that point into system
  files (`@…dll,-123`) are not resolved (that needs an `unsafe` Shell call), so those rules show
  their program and ports with "Rule without a readable name"; Windows' own rules cannot be
  told apart reliably from programs' rules, so the page says Windows adds many of them itself.
  Program paths are shown with the home folder masked (`%USERPROFILE%`).

### Traffic expert mode: packet capture (2026-12-06)

- **Detection** (Settings, Advanced): whether the person installed a capture library, by
  checking that a file exists: `<Windows folder>\System32\Npcap\wpcap.dll` on Windows (the
  Windows folder read from the registry, not from an environment variable; Npcap's own folder
  only, never the old WinPcap location), `libpcap.so.1` or `libpcap.so.0.8` in the usual system
  library folders on Linux. Detection loads, opens and installs nothing.
- **The opt-in** (setting `traffic.capture`, off by default) is refused when no library is
  found. On its own it starts nothing: capture runs only while the person watches Traffic
  (a click), never in demo mode.
- **Loading** (`crates/capture`, through `libloading`): only the detected absolute path, only
  the file names above, Windows search limited to the DLL's folder and System32 (never the
  current folder or `PATH`). Loading runs the library's own start-up code: that is what the
  person opts into. The library is unloaded when watching ends (Stop, leaving, demo mode,
  Delete all, the time limit, a failed reading; at most half a second later).
- **`unsafe`**: the calls into the library are `unsafe` Rust, kept to `crates/capture/src/pcap.rs`
  (at most 8 blocks, each with a SAFETY comment; guard test with a text scan of every source
  file). A bug in the library itself, or a library replaced by someone with admin rights, runs
  inside Vestige's process: the same trust the person gives the library by installing it.
- **What is read**: one adapter on Windows, Linux's `any`; not promiscuous; at most 600 bytes
  per packet kept by the library. Vestige parses headers (addresses, ports, protocol, length)
  and DNS answers (UDP from port 53), with its own parsers that refuse malformed input
  (tested with truncated, oversized and random packets). It keeps bytes per TCP connection,
  totals and names (at most 20,000 connections and 4,000 names), in memory only. No packet
  content is kept or shown; no capture file is written; nothing is logged or sent. The
  library's error text is dropped (it can name the adapter).
- **Who sees it**: the window gets the server names next to the addresses it already shows,
  and counts. Names come from DNS answers the computer received and can be wrong (a network
  that forges answers can show a false name); they are never used for any decision.
- **Rights**: capture usually needs admin rights (Npcap's "Restrict Npcap driver's access to
  Administrators only" install option, root or capture rights on Linux). Vestige runs without
  them and never asks; a refused open is shown as such.
- **Not verified**: the real library has not been loaded yet (no Npcap on the development
  computer); the window was tested with made-up packets in demo mode. libpcap is on the Linux
  VM session list.

## The best-practices page

- Text only, from the data file `crates/practices/best-practices.yaml` (validated by tests and
  `cargo xtask check-practices`). The page loads no remote image, font or script (the CSP
  allows none) and Vestige makes no connection for it.
- **Links open only after two clicks:** "Open the page" shows the site the link leads to and
  that it leaves Vestige; "Open in my browser" sends the entry's **id** (never a URL) to the
  backend, which takes the link from the data file, checks it again (`https://`, no user name,
  no tracking parameters, URL characters only) and hands it as one argument to the system's
  opener (`%SystemRoot%\explorer.exe` on Windows, `xdg-open` on Linux), never through a shell.
  The browser then connects under its own settings; that traffic is the browser's, not
  Vestige's, and is not on the Requests sent page.
- My computer's **Get more detail** card (Advanced) uses the same two steps for one fixed
  page, Npcap's official download page (`vestige_core::traffic::NPCAP_URL`): the window sends
  the id `npcap`, never an address. Vestige never downloads, installs or bundles Npcap or
  libpcap; on Linux it only shows the package commands to copy.
- This is the only place in Vestige's code that starts another program; a test fails if any
  other file does (`xtask/tests/workspace_guard.rs`).

## Phone numbers

Your own phone numbers are read **entirely on this computer**, from data bundled in the program:
the libphonenumber metadata inside the `rlibphonenumber` crate (validity, line type, region,
formats) and Google's geocoding, carrier and time-zone files in `crates/phone-data`
(libphonenumber 9.0.45, unmodified, SHA-256 checked). Nothing is sent: the phone crates have no
network crate (guard test), the flow test checks that no request reaches the mock server and
that the Requests sent page stays empty, and offline mode does not block it.

- **Stored** encrypted (E.164 only), shown masked everywhere (`+1 ••• ••• ••23`): Home, the PDF,
  the JSON export and the command-line tool. The full number reaches the window only when you
  type it, or after "Show the full number" (Advanced), for that one number.
- **Not in the score or the history:** there is no leak data for numbers.
- **Exports:** masked number, country and line type. Area, original carrier and time zones only
  with "full details", because an area can point to where someone lives.
- **Logs:** never the number. `rlibphonenumber` traces numbers through the `log` crate; Vestige
  installs no `log` logger, and builds with every `log` macro compiled out
  (`max_level_off`), both checked by a guard test.
- **Honest limits shown in the app:** the area is where the number was given out, not where you
  live; the original carrier may no longer be the carrier; for Canada and the US the data
  cannot tell landline from mobile, and has no carrier data; a field the data does not have
  says "Not in the data for this country". The data is from 2026-11-20 and refreshed before
  each release.
- **Plan steps** (only with "Add to my plan"): each is based on an official page read on
  2026-11-28 and shown as text on My plan (Office of the Privacy Commissioner of Canada,
  Canadian Centre for Cyber Security, National Do Not Call List); Vestige never opens them.

## Clean a file

Photos and documents are read **on this computer**: `crates/clean` has no network crate (guard
test), the flow test checks that no request is made and the Requests sent page stays empty. Files
are opened read-only; the only write is the clean copy, in the original's folder, created as a
temporary file and then linked (or, on file systems without links, renamed) under a name that
does not exist yet, so an existing file is never replaced. The copy is read again; if anything
removable is left, it is deleted and the page says so.

- Paths stay in Rust: drops arrive through Tauri's window event, "Choose files" opens the system
  dialog from Rust. The window gets names and findings only, and has no Tauri permission.
- Nothing is stored: the list lives in memory and is cleared when the page closes. Not in the
  history, the score, the plan, exports or logs (logs give counts only).
- Every reader is bounded (sizes, counts, depth, ZIP limits) and tested on broken files.
- What is not removed, and the page says so: what the picture shows, colour profiles, PDF pages,
  notes, forms and attachments, tracked changes (kept, with a neutral "Author" and no date),
  a video's timed metadata track, other copies of the file and its name.
- Videos and HEIC photos are never read whole: only their boxes (the movie header and HEIC
  `meta` up to 64 MiB, items up to 16 MiB); the copy is the original copied byte for byte,
  then patched in place.
- Windows' "downloaded from" mark: the copy keeps the internet zone (so Windows still warns)
  but not the web addresses.

## The command-line tool

`vestige` (see `docs/cli.md`) uses the same shared code as the app (`vestige-session`), the same
data folder and keys, the same lock and the same network clients and allowlists, so it can
contact exactly the hosts in `docs/egress.md`, and only during `vestige check`. Other commands
send nothing. It works on the user's own profile only (same caps), and values (addresses,
usernames, a password) are read from standard input, never from the command line, so they stay
out of shell history and process lists. Output is masked by default; `--full` prints a warning
in the output and on standard error. Error messages never repeat what was typed. After a check,
standard error lists the requests sent (host and purpose). Not measured with `netcheck` (it
measures the app's window); the tests run every command against a local mock server only.

## Outside Vestige's control

- Your network, operating system, other software on your computer, and anyone with access to
  your unlocked Windows account (who could also read Credential Manager).
- What XposedOrNot, Have I Been Pwned, Pwned Passwords and the websites in the username check
  do with the requests they receive. See their privacy policies.
- Websites logging the username check requests. Usernames are public by nature, but the check
  links them to your IP address at that moment.
- **A system proxy.** Vestige's lookups follow the proxy configured in Windows (or the
  `HTTPS_PROXY` variable). A proxy sees which hosts Vestige contacts; the content stays encrypted
  to it unless the next point applies.
- **Certificates trusted by Windows.** Vestige trusts the Windows certificate store and does not
  pin certificates. A root certificate installed on the computer (corporate inspection, some
  antivirus products, malware) lets its owner read the lookups, including the email addresses.
- **Memory of the window.** A password you type exists in the web view (the input field, then
  the message passed to Vestige's process), and so does an email address at the moment you
  add it. Vestige wipes its own copies, empties the field at once and keeps neither in the
  page's state, but it cannot wipe the web view's memory. The same holds for a generated
  password while it is shown, and for clipboard tools other than Windows' own history.
- **WebView2's own diagnostic data and updates** (see "How the window is locked down").
- **A crash of Vestige itself.** Vestige makes no crash report. But if its own process crashes
  hard, Windows Error Reporting may create a report and send it to Microsoft according to
  your Windows settings, and that report can contain memory of the process. Vestige does not
  turn this off: it would need another `unsafe` Windows call, and the project keeps those to
  the files the owner approved (decided 2026-11-16). To limit it yourself, set Windows
  diagnostic data to "required only". The message of an
  internal error goes to the terminal only, if there is one, and is not saved.
- **Someone who can already change your Windows account** (environment variables, registry
  policies) can make WebView2 start with other options, for example a debugging port. Vestige
  does not defend against that: such a person can also read Credential Manager.
- **Traces Windows keeps by itself**: the exported PDF in your Downloads folder, "recent
  files" lists once you open it, and the record that the program ran.
