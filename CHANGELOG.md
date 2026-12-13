# Changelog

All notable changes to Vestige. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and versions follow [Semantic Versioning](https://semver.org/). 1.0.0 is the first release.

## [1.0.0] — 2026-12-11 (first release)

Older sections below use the page names of their time (My connections is now My computer,
Network ledger is now Requests sent, Dashboard is now Home).

### Release workflow
- Build-provenance attestations are made only once the repository is public (GitHub refuses
  them on private repositories); build tools are built once per system and cached.
- The release carries five files: the three installers and packages, `vestige-sbom.zip` (the
  CycloneDX SBOM of the app's crates) and one `SHA256SUMS.txt` for the other four, each with
  an attestation. Its text, in English and French, is made from the READMEs and this file.

### One download per system
- Release files have fixed names: `Vestige-Setup-x64.exe`, `vestige_amd64.deb`,
  `Vestige-x86_64.AppImage`, so the download buttons at the top of both READMEs
  (`releases/latest/download/<file>`) always get the latest version. Three-step install notes
  per system (fr/en); the AppImage needs `libfuse2t64` on Ubuntu 24.04 and later. The Windows
  installer ends with "Run Vestige" ticked (Tauri's finish page).

### Data refreshed for 1.0.0
- DB-IP Lite country and ASN databases: December 2026 edition (was November).
- libphonenumber data v9.0.45 (was v9.0.44), with `rlibphonenumber` 2.2.18 (same code and
  dependencies as 2.2.17, newer metadata only).
- WhatsMyName: re-checked; the archived project's final dataset is unchanged.
- `serde` 1.0.230 (1.0.229 was yanked).

### Learn published, My computer dashboard
- Learn: the reviewed catalogue is published (71 entries); Chrome Safety Check removed. The
  search and filters sit on one aligned row, topic tiles have one height, and every card shows
  name, badges, description, what it replaces, warnings, details (Advanced), then a button
  sized to its text.
- My computer opens on a **Dashboard**: a top bar (Start or Stop, time watching, one plain
  sentence, "Detail level: Basic / Detailed"), a two-way chart (received above, sent below,
  for the whole computer), and "Worth a look". Advanced adds every program with filters,
  **Where it goes** (countries on a bundled world map from Natural Earth, public domain, no
  internet), **Services** (from server ports) and **What happened** (first time on the
  internet, new country, worth a look).
- Advanced: a **Get more detail** card explains what Npcap (Windows) or libpcap (Linux) adds,
  how to install it yourself (Npcap's official site through the two-step "leaves Vestige"
  link; the exact Linux package commands to copy) and that Vestige never installs, downloads
  or bundles it. With the library and the opt-in, the same cards fill with more data.
- Nothing new is read: watching still starts only from a click, stays in memory and sends
  nothing.

### First run, universal texts, Learn catalogue
- First run is one welcome screen: what Vestige does, the language and the agreement, then
  Home. Home's empty state says to add an email, username or phone number.
- Learn: **Your privacy rights** replaces the Canada-only section, with official sources
  labelled by region (EU, France, UK, California, Canada, Quebec). Canadian tips are labelled.
- Learn: a much larger catalogue of open-source tools and replacements (drafts for review),
  new topics, platforms, "Replaces", search in both views and Advanced filters by topic,
  platform and open source. Tools that change a device carry a backup warning.
  (Published after the owner's review; see the section above.)

### Final audit and release preparation
- Removing an item from Your information shows **Removed. Undo** for 10 seconds (keyboard and
  screen-reader friendly); the remove buttons are greyed out while a check runs.
- Fixes from an independent review: a removal or Delete all during a running check can no
  longer bring data back; removing a username drops its sites from the saved result at once;
  a file that crashes a parser no longer blocks Clean a file; the usernames "." and ".." are
  never requested; exports from a throwaway folder stay out of Downloads; the first-run
  password is kept when adding the email fails; phone plan steps go with the last number;
  Office files are refused above 256 MB once unpacked; a clean copy never replaces a file,
  even on drives without hard links; Linux looks for the 64-bit libpcap first.
- WebView2: the Microsoft connection seen in some runs comes from WebView2's main process, not
  from its network process; turning tracking prevention off did not stop it (measured, not
  kept). Details in the threat model.
- Traffic's daily summary is also saved on **Start again** and when Vestige closes.
- Release: one merged `SHA256SUMS.txt` for every installer and package; build tools pinned
  (trunk 0.22.1, tauri-cli 2.12.4, no third-party prebuilt binaries); the installer test
  checks that the real data folder is unchanged.
- Docs: README with a Download section (checksums, SmartScreen), PRIVACY, SECURITY, threat
  model, native checklist (a final pass with today's names), release checklist to 1.0.0.


### Traffic and Firewall on My computer
- New **Traffic** tab: after "Start watching", which programs use the internet, to which
  servers and countries, and how busy they are, every 2 seconds. A "Watching" indicator on the
  page and in the top bar; Stop, leaving My computer, demo mode or 60 minutes end it ("Start
  again"). Memory only; no request is sent.
- Simple: one sentence on what is happening, the computer's total with a bar chart, the
  programs in use and the ones worth a look. Advanced: search, filters, sort, each program's
  servers (country, network, first and last seen) and its activity over the last 2 minutes.
- Windows shows activity (open and new connections); bytes per program need admin rights.
  Linux counts bytes per program (TCP), not yet confirmed on a real Linux machine.
- New **Firewall** tab, read-only: the firewall's state and rules in plain words. Linux: ufw,
  firewalld and nftables settings; what needs admin rights is said. Windows: on or off per
  network type and the allowed programs, read from the registry without admin rights.
- Two Traffic opt-ins, off by default: **save a summary per day** (7, 30 or 90 days; program
  name, data on Linux, new connections, number of servers, countries; never addresses or times)
  shown in a new **Past days** card, and **remember programs seen on the internet** ("first
  time" then means first time ever). Encrypted; turning one off deletes what it kept.
- **Expert mode** (Advanced settings): says whether Npcap or libpcap is installed and offers a
  separate opt-in with a plain notice of what capture sees. With it on, watching Traffic also
  reads packet headers through the person's own library (loaded only then, unloaded at Stop):
  data per program on Windows, a name next to each server (from DNS answers), and a "Packet
  capture" card with counts. Memory only; no packet content is kept; nothing is saved or sent.
  Usually needs admin rights, which Vestige never asks for. Not yet tried with a real
  library.
- Demo mode shows **Demo: made-up data** in the top bar, and Traffic's demo includes made-up
  packets read by the same code.

### Owner's decisions after the polish pass
- English says "leak" everywhere ("Number of leaks", "Leak data: XposedOrNot").
- Clean a file: the labels Vestige writes (GPS position, thumbnail, end of file, parts...)
  are translated; raw field names read from the file stay as they are.
- Found profiles show the username in full, like the profile list (exports stay masked).
- Narrow windows (under 720 px): the menu folds behind a "Menu" button.

### Polish and quality pass
- Sizes in the local units everywhere: o, ko, Mo, Go in French; B, kB, MB, GB in English.
- Simple: no text under 16 px any more (top bar, gauge, tags, credits). The gauge caption
  stays inside the ring in French. Past checks shows the first and last dates.
- One name per thing: "Requests sent" everywhere (no "Network ledger" left), "Risk score".
  Home says "The password you checked" instead of "This password".
- French: a count of 0 is no longer shown as 1 ("Nettoyer 1 fichier" on an empty list).
- Linux: Requests sent and Delete all no longer name WebView2; Clean a file no longer shows
  the Windows-only download note.
- Clean a file: the window no longer freezes while many or big files are read or cleaned;
  files appear one by one; the page fetches the list only when it changed.
- A PDF or JSON export that fails half-way (disk full) leaves no partial file.
- pin-project-lite 0.2.19 (0.2.17 was yanked).

### Clean a file
- Videos and iPhone photos: MP4, MOV and HEIC. Place, camera, software, names and dates are
  removed in place; the video and image data are not touched (the copy has the same size).
- Tracked changes in Word and OpenDocument files are kept, but their names become "Author"
  and their dates are removed.
- New page: drop photos or documents (or a folder), or choose them, and see what they reveal:
  place, dates, camera, names, programs, hidden thumbnails, comments, older versions, and where
  Windows says you downloaded them. Simple shows plain sentences; Advanced every field.
- "Clean" writes a new copy next to each file (`-clean` / `-nettoye`), losslessly, and checks it
  again. JPEG, PNG, WebP, PDF, Word, Excel, PowerPoint and OpenDocument. Nothing is sent.
- Honest limits on the page: what the picture shows, PDF pages and attachments, tracked changes.

### Phone numbers
- Add your own phone number to Your information: Check shows what the number itself reveals
  (valid or not, formats, country, area, line type, original carrier, time zones, and what
  someone can learn from it), for every country in Google's libphonenumber data, fully offline.
  Nothing is sent; it does not change the score.
- "Add to my plan" offers steps based on official pages (carrier PIN or port lock, sign-in codes
  from an app, the National Do Not Call List for Canadian numbers).
- Advanced: every field, "Show the full number", and "Check a number once, without saving it".
- Numbers are stored encrypted and masked everywhere (Home, PDF, JSON, command-line tool).

### Rough edges fixed (UI v3)
- Home's main action (Check, or Show me how after a result) is visible without scrolling at
  the default window size.
- Long explanations show as short lines; Learn shows its topics first; the Past checks chart
  says it shows the risk score; shorter French names in the sidebar.

### Batch 3 and polish (UI v3)
- The risk score and the report summary show in both views, labelled "Risk score" with the
  level under the number. Simple starts with a short summary and "Show the full summary".
- Password maker: when a checked password is in a leak, **Add to my plan** adds the step to
  change it everywhere (only a count is saved, never the password).
- Section tabs: My computer (Connections, Wi-Fi: in Advanced each has its own button), Password
  maker (Make a password, Is my password safe?), Settings (General, Privacy and data, Reports,
  About). Learn shows topic tiles in both views.
- Cleaner states: loading, empty and error look the same everywhere; one demo notice style.

### Home, redone (UI v3)
- One Home for both views: the result, the level, Why? and your next step, then **Your
  information**, the one place for what Vestige checks (email addresses and usernames; a phone
  type is reserved for later), with one **Check** button. When Check cannot run, the reason is
  written next to it.
- The separate "Check a username" card is gone; Advanced has "Check a name once, without saving
  it" inside Your information.
- The password check moved to the Password maker: **Is my password safe?** Same privacy: only 5
  characters of a scrambled fingerprint leave the computer; the answer is never saved and does
  not change the score.
- The page is centred with one width for every page; long addresses wrap instead of being cut
  off; a narrow window (or 200 % zoom) puts the sidebar above the page.

### One layout for both views (UI v3, first part)
- Simple and Advanced are now the same app: the same page names, the same sidebar order and
  the same page header (name and one line on what the page is for). Simple only hides details;
  Past checks and Requests sent stay in Advanced's sidebar (Simple reaches them from Home and
  the top bar).
- "Start here" is removed; the theme moved from the top bar to Settings in both views; the
  top-bar request line is one sentence, the same in both views, and looks like the link it is.

### My computer
- My computer reads nothing until you ask: the page explains what it looks at and waits for
  **Look at my computer**. Refresh reads again only when clicked; leaving the page stops it.
- Optional: **Remember my choice** (off by default, can be turned off in Settings), and in
  Advanced a 30-second auto-refresh (off by default, while the page is open).

### Simple view (second part)
- Simple sidebar with six entries (Home, My plan, My computer, Password maker, Learn,
  Settings); past checks are one link away on Home and the requests Vestige sent are one click
  away in the top bar ("Vestige has sent 2 requests since you opened it").
- Every page in Simple: Past checks (a trend sentence and the level of each check), My computer
  (one status sentence, the Wi-Fi in one sentence, where most connections go), Password maker
  (Short, Normal or Long), Learn (topic tiles), Requests sent (one line per service), Settings.
- Why? shows whole points in Simple (they add up to the score); Advanced keeps the decimals.
- Settings → Bigger text, for both views.
- Advanced: search and filters on the long lists (action plan, history, My connections,
  Network ledger, best practices, username results).
- A readability test keeps every text the Simple view shows easy to read in both languages;
  about 80 older texts (My computer notes, privacy notes, errors, warnings) were rewritten in
  shorter sentences and plainer words, with the same meaning. A second pass made about 140
  French texts plainer still (for example, breach reasons now say « figure dans »).

### Simple view (first part)
- A shorter first run: three steps (agree, type your email, see your result). Simple is the
  default; the question about the view is gone. "How Vestige works" moved to the Best
  practices page.
- Home in Simple: one sentence for the result, the level as a word and a shape (no number), a
  **Why?** link with the score and every point, and one next step. An incomplete check always
  says so and is never shown as clean.
- My plan in Simple: only the current step is open, "It’s done" opens the next one, and each
  step shows one official help page.

### Docs and data
- CONTRIBUTING, PRINCIPLES and GLOSSARY in French and English; a developer quick-start for
  Windows and Linux.
- Tumblr's two-factor and privacy steps verified in French. Best-practices entries can be kept as
  drafts (`draft: true`), hidden in the app until reviewed.

### Linux
- The encryption key is kept in the desktop's keyring (Secret Service: GNOME Keyring, KWallet),
  through an encrypted session. Without a keyring service, Vestige says so and opens nothing.
- Copying a generated password works on Linux (X11 and Wayland): marked as a password for
  clipboard managers, cleared after 30 seconds if it is still Vestige's copy.

### Command-line tool
- `vestige`: the same self-check on your own profile from a terminal or a script (status,
  profile, consent, check, report, plan, connections, generate). Masked output by default,
  `--full` with a warning, JSON reports in the app's export format, exit codes for scripts,
  French and English. Values are read from standard input, never from the command line.

### Look
- New logo (a shield with an eye, fingerprint rings and circuit lines) as the app icon and next
  to the "Vestige" name in the window and on the first-run screens.
- First-run walkthrough: the card keeps one size on every step, so the buttons stay in place.

### Self-check
- Email breach check with XposedOrNot and password check with Pwned Passwords (only the first
  five characters of the password's SHA-1 leave the computer). Explainable risk score 0–100,
  report summary built from rules and templates (no AI).
- Username check against the bundled WhatsMyName list (632 public sites by default; sites that
  put the username in their address are opt-in). "Check a username" works with one typed
  username and no profile (result kept in memory only, not saved or scored). Every site shows
  its outcome (found, not found, error, skipped) with a plain reason; redirects are reported as
  such. Everything is on the Dashboard: inputs, "Check a username", username results in
  place, score and summary, top 3 actions.
- Action plan with 15 remediation cards (French and English, official sources), resolved marks,
  and a "Your top 3 actions" box on the dashboard.
- History with trend, PDF report, and a JSON export with a documented schema
  (`vestige-export` version 1, `docs/export-format.md`): stable finding IDs and a confidence
  level for every finding; email addresses and usernames always masked.

### Your computer
- My connections: a live snapshot of which programs are connected to which addresses, an
  "Is this normal?" summary with three calm states (Known; Not on Vestige's list yet; Take a
  look, only for a real anomaly), an owner-editable reviewed list of known programs with
  official sources (`cargo xtask check-programs`), details in the Advanced view,
  and "Where does it go?" by country and network operator from the bundled DB-IP Lite
  databases (offline, approximate, never proof). Minimal Wi-Fi card (protection, encryption,
  signal; never the network name or location). It reads the Wi-Fi adapter directly, so it
  also works when a VPN or a cable carries the internet traffic.
- Password generator: random characters from the operating system's secure generator,
  unbiased, exact strength in bits; copy keeps the password out of clipboard history and
  clears it after 30 seconds.

### Guidance
- Best-practices page: trusted tools, habits and official Canadian sources, each with
  licence, audits, maintenance, sources and the date checked; links open in your browser only
  after a "this leaves Vestige" notice.

### Privacy and security
- Encrypted local database (SQLCipher) with the key in the operating system's keychain; no
  account, no telemetry, offline mode, "Delete all my data".
- Hardened window (WebView2): private mode, navigation locked, strict content security policy;
  measured outbound connections documented in `docs/threat-model.md`.
- Runtime host allowlist and Network ledger of every request Vestige sends; generated
  `docs/egress.md`.
- Release builds without traces of the build machine (`cargo xtask release`), personal-data
  scan of files, history and builds, pre-push hook. CycloneDX SBOM of the whole workspace
  (`cargo xtask sbom`: local paths replaced, scanned before it is attached).

### Display
- Clearer layout: sidebar groups (Check, Your computer, Tools, Learn, Transparency), a "Start
  here" checklist, a top-bar count of the requests Vestige sent this session (opens the
  Network ledger), "Check my exposure" instead of "New scan", empty states with a next step,
  and a profile card that folds after setup.
- Simple and Advanced views: Simple (the default, chosen once at first run) uses plain language
  and shows the most useful actions; Advanced adds technical details (finding IDs and
  confidence, HTTP codes, step keys, sizes, allowlists, JSON export). Warnings, "approximate"
  and "unverified" labels, score points and attributions show in both. Display only.

### Languages
- French (Canada) and English (Canada), complete; language checks for banned French terms,
  missing and unused keys, and a pseudo-locale for layout checks.
