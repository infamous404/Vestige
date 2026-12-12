# Native test checklist

One pass over everything built so far, in the real window. Tick each box; for anything that
fails, note the section number, what you did, what you saw, and a screenshot if useful (fake
data only on screen).

**Data rule:** never test on your real data. Part A uses the release build with a throwaway
folder (`cargo xtask demo`, deleted when you close the window). Part B uses the development
build, which has its own folder (`%LOCALAPPDATA%\ca.vestige.desktop.dev`) and its own keychain
entry (`Vestige-dev`); it is used only where a check needs a restart, because the throwaway
folder starts empty every time.

**Test values:** emails under `example.com` (e.g. `test@example.com`, `jane.doe@example.org`)
and a made-up username (e.g. `zz_vestige_tester_42`). Your own address works too and shows
real breaches, but stays in the throwaway folder only.

## Final pass for version 1.0.0 (do this one first)

Written 2026-12-06 for the app as it is now, with today's page names. Sections A1 to A34
below were written as each part was built and keep the names of their time (My connections is
now **My computer**, Network ledger is now **Requests sent**, Password generator is now
**Password maker**, Check my exposure is now **Check**, Dashboard is now **Home**; Start here,
the walkthrough and the Profiles page are gone). Run this pass on Windows, then in the Ubuntu
VM; on Linux, skip what is marked Windows.

Throwaway data folder only: `cargo xtask release --no-bundle`, then `cargo xtask demo`. Fake
values only (`test@example.com`, `zz_vestige_tester_42`, `+1 514 555 0123`).

### F1. First run and the frame
- [ ] A banner says the window is not using your real data.
- [ ] One welcome screen: two sentences, language, the agreement (box required), Continue
      opens Home. Home's empty state asks for an email, username or phone number in Your
      information. Nothing is sent before **Check**.
- [ ] Sidebar, Simple: Home, My plan, My computer, Password maker, Clean a file, Learn,
      Settings. Advanced adds the group headings and Past checks, Requests sent.
- [ ] French: Accueil, Mon plan, Mon ordinateur, Mot de passe, Nettoyer, Apprendre, Paramètres.
- [ ] Simple / Advanced switch in the top bar; **Bigger text**, theme and language in Settings.
- [ ] Narrow window (under 720 px): the menu folds behind **Menu**; Escape closes it.

### F2. Home
- [ ] Add an email, a username and a phone number in Your information; the email and the
      number show masked, the username in full.
- [ ] **Check**: leaks for the email, the one-time notice before usernames, phone facts with no
      request (Requests sent shows XposedOrNot and the username sites only).
- [ ] Risk score with its level, Why? with points, the summary, one next step.
- [ ] Remove an item with **×**: it disappears, **Removed. Undo** / « Retiré. Annuler » shows
      and takes the keyboard focus; **Undo** brings it back (focus on the list's title). Wait
      10 seconds: it is removed for good, and its leaks or sites leave the score.
- [ ] During a check the **×** buttons are greyed out, with the reason next to Check.
- [ ] Advanced: Check a name once; Check a number once; Show the full number.

### F3. My plan and Past checks
- [ ] Steps only from what was found, one official help page each; **It's done** opens the next.
- [ ] Past checks: the trend sentence, levels, the first and last dates; delete in Advanced.

### F4. My computer
- [ ] Nothing is read before **Look at my computer**.
- [ ] Connections: Known, Not on Vestige's list yet, Take a look; country and network operator.
- [ ] Wi-Fi: protection and signal, never the network name.
- [ ] Traffic: **Start watching** / « Commencer à regarder »; Watching in the top bar; Stop,
      leaving, demo mode and 60 minutes end it. Windows: activity; Linux: bytes per program.
- [ ] Traffic opt-ins in Settings (off by default): with the daily summary on, watch, press
      **Start again**, then close Vestige while watching; reopen (development build, Part B):
      Past days shows both watches.
- [ ] Firewall: state and rules in plain words; what needs admin rights says so.
- [ ] Expert mode: see A33 (needs Npcap or libpcap). Demo mode shows **Demo: made-up data** in
      the top bar.

### F5. Tools and records
- [ ] Password maker: Copy (cleared after 30 seconds); **Is my password safe?** sends 5
      characters only (Requests sent).
- [ ] Clean a file: drop a sample photo and document from the throwaway sample folder; what
      they reveal; **Clean** writes `-clean` / `-nettoye` copies next to them.
- [ ] Learn: tiles, then the folded sections.
- [ ] Requests sent: one line per request; nothing personal in it.

### F6. Settings and data
- [ ] Offline mode: Check is refused with the reason; nothing is sent.
- [ ] PDF and JSON export: on a throwaway folder the files land in the throwaway (or sample)
      folder, never in Downloads; emails masked.
- [ ] **Delete all my data** keeps its confirmation box; afterwards the first-run screens show.

### F7. Network
- [ ] `cargo xtask netcheck --seconds 120`: Vestige 0 connections (record the WebView2 line in
      `docs/threat-model.md`, address ranges only).

## Part A: release build, throwaway folder

From PowerShell at the repository root:

```powershell
cargo xtask release --no-bundle
cargo xtask demo
```

### A1. First start

- [ ] A banner says the window is not using your real data (test data).
- [ ] The consent screen appears; **Continue** stays disabled until the box is ticked.
- [ ] The walkthrough has 4 steps; **Back**, **Next** and **Skip** work; **Get started** ends it.
- [ ] The WebView2 notice ("About the window's web engine") appears once; **Got it** closes it.
- [ ] Switching pages after **Got it** never brings the notice back.

### A2. The window is locked down (release build only)

Try each on several pages, including with the cursor in a text field.

- [ ] **F5** and **Ctrl+R**: nothing happens (no reload, the page keeps its state).
- [ ] **Ctrl+P**: no print dialog.
- [ ] **F12** and **Ctrl+Shift+I**: no developer tools.
- [ ] **Ctrl+F**, **Ctrl+U**, **Ctrl+S**: nothing happens.
- [ ] **Ctrl+plus / Ctrl+minus / Ctrl+wheel**: no zoom.
- [ ] Right-click on empty space, a card, a button, the sidebar: **no menu**.
- [ ] Right-click inside a text field: a menu with cut / copy / paste is fine (expected).
- [ ] Dragging a file or a link onto the window does not open it.
- [ ] **Alt+Left** (browser back): nothing happens.
- [ ] The email field does not offer saved emails; the password field does not offer to save
      the password after a check (no "Save password?" bubble).

### A3. Language and theme

- [ ] Settings: switch to **Français**: every page is in French, no English left (sidebar,
      buttons, notices, errors, Network ledger page).
- [ ] French typography looks right: a space before `:`, `« »` quotes, `’` apostrophes.
- [ ] Switch theme to light and back; text stays readable in both.
- [ ] Keyboard only: **Tab** reaches every button and field with a visible focus ring.

### A4. Profile and caps

- [ ] Add 2 emails; each shows as "Email 1 (masked)", "Email 2 (masked)", never in full.
- [ ] Adding the same email twice is refused with a message.
- [ ] An invalid email (`abc`) is refused.
- [ ] Add 10 emails: the 11th is refused with "profile full". Remove extras afterwards.
- [ ] Add a username; the same cap of 10 applies.
- [ ] Remove an email: it disappears and the rest are renumbered.

### A5. Check my exposure (emails + password)

- [ ] Type a password (e.g. `password123`, a known leaked one) and click **Check my exposure**.
- [ ] Progress shows; the button cannot start a second check meanwhile.
- [ ] After the check, the password field is **empty**.
- [ ] The gauge shows a score; **Why this score** lists every point; totals add up.
- [ ] The password result says it is in breach lists (for `password123`).
- [ ] "Breach data: XposedOrNot" attribution is next to the results.
- [ ] Run **Check my exposure** again within a minute: it still works (or explains the rate limit
      clearly; never says "clean" for an email it could not check).

### A6. Offline mode

- [ ] Settings → **Offline mode** on: a banner appears.
- [ ] **Check my exposure** uses saved results only and says so; nothing new in the Network ledger.
- [ ] **Check my usernames** and **Check this username** are turned off with a message.
- [ ] Turn offline mode off again.

### A7. Username check and the Settings switch

- [ ] Dashboard (with a username in your profile) → **Check my usernames**: the one-time
      notice appears; it needs its checkbox.
- [ ] Progress shows; the "about" text says **632** websites.
- [ ] **Cancel** stops it; the message says unchecked sites count neither as found nor clean.
- [ ] Run it to the end: results are found / not found / uncertain; uncertain sites never
      appear as found.
- [ ] Settings → "Also check sites that show the username in their address": off by default;
      the warning names **21** sites and the DNS risk, in fr and en.
- [ ] Turn it on, run the check again: the count goes to **653**.
- [ ] Turn it off again.

### A8. Network ledger

- [ ] **Network ledger** page lists every request of the checks above: host, time,
      purpose, kind of data, sizes.
- [ ] No email address, username or password anywhere on the page.
- [ ] With the switch on, opt-in requests show as `*.example-host`, never with the username.
- [ ] The note says WebView2's own connections are not in the list.
- [ ] The allowed-hosts section lists the opt-in sites with their on/off state.
- [ ] **Show all** expands the table; **Clear the list** empties it.
- [ ] The page never scrolls sideways, even at a narrow window width.

### A9. Action plan

- [ ] Steps appear after the check; the password step is #1.
- [ ] **Mark as resolved** / **Mark as not resolved** work; the progress count changes;
      the score does **not** change.
- [ ] Steps with unverified French paths show the English labels (in French mode).

### A10. History

- [ ] Each exposure check and each username check added one entry.
- [ ] The trend and "Since the previous check" make sense.
- [ ] No email address or username appears in history.
- [ ] **Delete** one entry; **Delete the whole history** asks for confirmation.

### A11. PDF report in French

- [ ] Language = Français. Settings → **Export as PDF** (box unticked).
- [ ] The file name is shown; the file is in your Downloads folder.
- [ ] Open it: all text in French, accents correct (é, è, à, ç, « »), emails numbered and
      masked, no profile addresses.
- [ ] Export again with the box ticked: full addresses appear; a new file is created (the
      first is not overwritten).
- [ ] **Delete both PDFs** from Downloads afterwards.

### A12. Demo mode

- [ ] Settings → **Demo mode** on: the fake "Typical" example shows on every page with a
      banner; marks in the plan are not saved. Turn it off: your results come back.

### A13. Delete all my data (last)

- [ ] Settings → **Delete all my data**: the button needs the confirmation box.
- [ ] Refused while a username check is running (start one, try, then cancel).
- [ ] After deleting: consent and walkthrough show again; profile, history and Network
      ledger are empty.

### A14. Close the window

- [ ] The PowerShell window prints `WebView2 profile folder (EBWebView) after closing: gone`
      and `real data folder unchanged (checked)`.
- [ ] Task Manager: no `msedgewebview2.exe` left from Vestige a few seconds after closing
      (other apps that use WebView2 have their own; look at the command line column if unsure).

### A15. Password generator (added later: do it before A13)

Needs a new build (`cargo xtask release --no-bundle`, then `cargo xtask demo`).

- [ ] Sidebar → **Password generator**: a 20-character password shows at once; letters plain,
      digits underlined (blue), symbols bold (amber).
- [ ] Slider, number box and each switch change the password and the bits at once; under 12
      characters a calm hint appears; "Avoid look-alike characters" removes O, 0, l, 1, I.
- [ ] Keyboard only: Tab reaches the slider (arrow keys change it), the number box, each
      switch (Space), **New password** and **Copy** (Enter); focus is visible.
- [ ] **Copy**, then paste in Notepad: same password. Win+V: the password is **not** in
      clipboard history (turn history on first in Windows Settings if it is off).
- [ ] After 30 seconds, paste again: nothing is pasted. Copy again, then copy some other text
      in Notepad before 30 seconds: that other text is still there afterwards.
- [ ] Copy, then close Vestige at once: the password can no longer be pasted.
- [ ] Leave the page and come back: a new password (the old one is gone). Close and reopen:
      your options are kept.
- [ ] The clear check reads nothing another app copied. Copy in Vestige, then copy a large
      picture in Paint (or several MB of text) before 30 seconds. At 30 seconds: the
      picture can still be pasted, Paint shows no "clipboard" delay or prompt, and Vestige
      shows no spike in Task Manager's memory column (it only asks Windows which formats are
      on offer, never for the data).
- [ ] Network ledger: nothing new after using the generator.
- [ ] Narrator (Ctrl+Win+Enter) reads the labels of the slider and switches, and says "New
      password generated" (it does not read the password unless you move to it).

### A16. My connections (added later: do it before A13)

**Result (owner, 2026-11-17): passed in the native window, no problems found.**

Needs a new build (`cargo xtask release --no-bundle`, then `cargo xtask demo`).

- [x] Sidebar → **My connections**: "Is this normal?" shows counts in plain words; the list
      shows programs with a tag (Known program, Part of Windows, Take a look, Unidentified).
- [x] Open a browser and load a page, then **Refresh**: the browser appears with internet
      connections.
- [x] **Advanced** shows addresses, ports, process numbers and folders; a folder in your
      user profile starts with `%USERPROFILE%`, never your user name.
- [x] A program you know is not on the list shows "Take a look" with a calm explanation, never
      "dangerous".
- [x] Keyboard only: Tab reaches Advanced, Refresh and each row; Enter or Space opens a row.
- [x] Settings → Demo mode on: the page says "Example data"; turn demo mode off again.
- [x] Network ledger: nothing new after using My connections. French: switch language and
      check the page reads well.

### A17. Where does it go? and My Wi-Fi (added later: do it before A13)

**Result (owner, 2026-11-18): passed, Wi-Fi items included** (native rerun after the fixes). Advanced opens and closes the rows.

**Notes, bug reported by the owner (2026-11-17, native window): "Advanced" does nothing.**
Cause, reproduced in the browser preview: the click worked (state and `aria-pressed` changed)
but the Advanced details live inside the program rows, which all start closed, so nothing
showed; and the button's "on" look matched the page background. Fix: Advanced now opens every
program row (and closes them when turned off), and the button is filled blue with a check mark
when on. Checked in the browser preview in English and French; **A17 not passed until the owner
reruns it**. The Advanced items of A16 depend on the same fix: re-check them too.

Needs a new build (`cargo xtask release --no-bundle`, then `cargo xtask demo`).

- [x] My connections, with a browser open on a few sites: "Where does it go?" lists countries
      and network operators with counts, says how many addresses were placed, and shows
      "Approximate, never proof" and the DB-IP / GeoNames attribution.
- [x] Open a row: its countries and operators show; with **Advanced**, each address has its
      country and operator.
- [x] Settings → Data sources lists DB-IP and GeoNames.
- [x] (fixed 2026-11-18) On Wi-Fi, with nothing else connected: "My Wi-Fi" shows protection,
      encryption and signal bars, and **no network name** anywhere. Windows asks for **no**
      location permission.
- [x] On Wi-Fi, with another connection carrying the internet: the same facts, plus "Windows reports another connection, such as a
      VPN or a cable, as the one that carries your internet traffic".
- [x] On a cable with Wi-Fi turned off: it says the connection does not go through Wi-Fi. On a
      cable with Wi-Fi also connected: Wi-Fi facts plus the "another connection" line.
- [x] Network ledger: nothing new after using the page.

### A18. Best practices (added later: do it before A13)

**Result (owner, 2026-11-18): passed in the native window.**

Needs a new build (`cargo xtask release --no-bundle`, then `cargo xtask demo`).

- [x] Sidebar → **Best practices**: "How we choose" box, then sections with entries; empty
      sections are not shown; the debloat section starts with its warnings.
- [x] **Open the page** shows the site and "leaves Vestige" first; **Cancel** does nothing.
- [x] **Open in my browser** opens the page in your default browser (French page when the app
      is in French and the entry has one). The Vestige window itself does not navigate.
- [x] Network ledger: nothing new.

### A19. Username check without a profile (added 2026-11-18: do it before A13)

**Result (owner, 2026-11-18): passed in the native window.**

Needs a new build (`cargo xtask release --no-bundle`, then `cargo xtask demo`). Use a made-up
handle (for example `vstgprobe7q2xk`) unless you choose otherwise; never someone else's.

- [x] Dashboard → **Check a username**: no email and no profile username are needed. Type the
      handle, press **Check this username**. The first time, the notice ("each site will see a
      request") comes first; nothing is sent before **Start the check**.
- [x] Progress shows; **Cancel** stops it (unchecked sites show as "Skipped: the check ended
      before this site").
- [x] At the end, "Result for this username": pills Found / Error / Skipped / Not found with
      counts; every error has a plain reason; **Technical details** adds the HTTP code.
      "Approximate, never proof" is shown.
- [x] Network ledger: one entry per site asked (about 632), purpose "username check".
- [x] History and Dashboard: unchanged (the one-off result is not saved or scored). Close and
      reopen Vestige: the one-off result is gone.
- [x] **Check my usernames** (with a username added on the Dashboard) also shows "All N sites,
      site by site" under the results.
- [x] French: switch language and read the card, pills and reasons.

### A20. Simple and Advanced views (added 2026-11-18: do it before A13)

**Result (owner, 2026-11-18): passed on the native rerun after the rework below.** First run: not passed. The switch did not do enough: Simple was
not visibly calmer and Advanced did not visibly add detail on every page; My connections still
had its own Advanced button. Cause found: the switch itself worked (the native window runs the
same code as the browser preview), but most Advanced additions sat inside closed rows, cards and
panels, pages without a scan showed none, and Simple hid almost nothing. Fixed on 2026-11-18:
Advanced now opens "Why this score", every action card, every My connections row and the
site-by-site list; Simple hides the finer generator options, history counts, licence and audit
details, sizes and allowlists; My connections has no button of its own. **Rerun all items.**

Needs a new build (`cargo xtask release --no-bundle`, then `cargo xtask demo`). The demo uses an
empty throwaway folder, so it starts with the first-run screens.

- [x] After the consent and the walkthrough, Vestige asks once: **Simple (recommended)** or
      **Advanced**. Pick Simple; Settings → Detail level shows Simple.
- [x] Kept after closing (development build, as in Part B: `cargo tauri dev`): choose Advanced,
      close, run again: still Advanced and not asked again. Settings → Delete all my data: asked
      again at the next start.
- [x] Top bar: **Simple | Advanced**. Keyboard: Tab reaches it, Space switches, focus is
      visible. Narrator (Ctrl+Win+Enter) reads "Detail level", then "Simple, pressed" /
      « Niveau de détail », « Simple, activé ».
- [x] Settings → Demo mode on, then switch back and forth on each page. The difference must be
      visible without opening anything:
      - Dashboard: Advanced opens "Why this score" with codes like `breach/…` under each line;
        Simple shows the "Why this score" button instead.
      - Action plan: Advanced opens every card and shows "Step key" and card dates; Simple opens
        only the first card.
      - History: Advanced adds counts and the weights version to each line.
      - My connections: Advanced opens every program row (addresses, ports, folders, places);
        Simple closes them. No other Advanced button on the page.
      - Password generator: Advanced adds "Avoid look-alike characters", "One of each" and the
        bits; Simple shows length and the three character kinds.
      - Best practices: Advanced adds licence, maintenance, audits, date and sources.
      - Network ledger: Advanced adds size columns and the allowed hosts.
      - Settings: Advanced adds JSON export, demo mode, the username-in-address switch and where
        keys are kept.
- [x] The page you are on stays open and does not jump when switching.
- [x] In both views: warnings, "Approximate, never proof", "unverified" labels, the score points,
      attributions and the "this leaves Vestige" notice are shown.
- [x] Simple wording: no "process", "port", "hash", "bits" or "IP" without explanation on the
      pages above (French too).
- [x] Network ledger: nothing new after switching views. PDF export: same content in both views.

### A21. Dashboard with the username check (added 2026-11-18: do it before A13)

**Result (owner, 2026-11-18): passed in the native window.**

Needs a new build. The Profiles page and its sidebar entry are gone.

- [x] Sidebar: no "Profiles". The Dashboard shows, in order: your profile (emails, usernames,
      optional password, "New scan"), **Check a username**, the username results (after a
      check), the score and summary, **Your top 3 actions**. No empty "Profiles found" box.
- [x] With no email at all: **Check a username** works with a made-up handle. Nothing is sent
      before the notice ("each site will see a request") is confirmed.
- [x] The one-off result appears under the check: found profiles first, every site with its
      outcome and a plain reason, "Approximate, never proof". History and score unchanged.
- [x] With a username in your profile: **Check my usernames** shows the saved results in place
      (found profiles first, with the details panel) and updates the score.
- [x] Network ledger: one entry per site asked. Texts: nothing mentions a Profiles page or the
      old "Check usernames" button; "New scan" without an email explains it needs one and points
      to "Check a username". French and English, Simple and Advanced (Advanced opens the
      site-by-site list).

### A22. My connections recognises normal programs (added 2026-11-18: do it before A13)

**Result (owner, 2026-11-18): passed in the native window.**

Needs a new build.

- [x] Programs show one of three states: **Known** (green, with a check mark), **Not on
      Vestige's list yet** (grey, calm note), **Take a look** (amber). A program you know that is
      not on the list (a VPN, a chat app) shows grey, not amber.
- [x] "Is this normal?" shows the three counts ("Known: … · Not on Vestige's list yet: … · To look
      at: …") and says that accepting connections from other devices is often normal.
- [x] "Take a look" appears only for: a listed name in another folder, a name imitating a system
      program, or a program running from a temporary or Downloads folder (if you can, copy a small
      harmless program into Downloads and run it: it shows "Take a look").
- [x] Nothing is called dangerous. French and English.

### A23. Cleaner layout from the UX review (added 2026-11-18: do it before A13)

Needs a new build (`cargo xtask release --no-bundle`, then `cargo xtask demo`).

- [ ] Sidebar in groups: **Check** (Dashboard, Action plan, History), **Your computer** (My
      connections), **Tools** (Password generator), **Learn** (Best practices), **Transparency**
      (Network ledger), then Settings at the bottom. French: Vérifier, Votre ordinateur, Outils,
      Apprendre, Transparence.
- [ ] Top bar: "No requests sent this session". After **Check my exposure** or a username
      check, the number goes up within a few seconds; clicking it opens the Network ledger.
- [ ] Dashboard, fresh start: **Start here** lists four steps; each ticks itself as you add an
      email, check your exposure, check a username, and mark a plan step resolved. **Hide**
      removes it and it stays hidden after closing and reopening (development build).
- [ ] Words: the main button says **Check my exposure** / « Vérifier mon exposition »; no
      "scan" / « analyse » anywhere in the window.
- [ ] One filled (main) button per page: Dashboard → Check my exposure; Action plan → the first
      step's "Mark as resolved"; My connections → Refresh; Password generator → Copy; Settings →
      PDF export.
- [ ] After setup, the profile card folds to one line ("2 email addresses · 1 username") with
      **Edit**; Edit opens it, **Done** folds it.
- [ ] Empty History and empty Action plan show a button to the Dashboard.
- [ ] My connections in Simple: "Is this normal?" shows the counts; the explanations are under
      **Why?**. In Advanced, the full text.
- [ ] Small fixes: the username site list keeps its filter when you change language; the "Check
      this username" button stays on one line at the narrowest window in French; "Why this
      score" can be folded in Advanced too.

### A24. New logo and first-run screens (added 2026-11-18: do it before A13)

Needs a new build (`cargo xtask release --no-bundle`, then `cargo xtask demo`).

- [ ] The window's title bar and the taskbar show the new logo (shield with an eye), not the old
      placeholder. The installer and the Start menu entry use it too (after an installer build).
- [ ] Consent screen: the logo sits left of "VESTIGE", aligned with it; same in the top bar of
      the main window and on the storage error screen (`#storage=wrong-key` in the browser
      preview).
- [ ] Walkthrough step 1 shows the logo, large, with no box around it. Steps 2 to 4 keep their
      icons.
- [ ] Walkthrough: click **Next** from step 1 to step 4 without moving the mouse. The card keeps
      the same size and **Next** stays under the cursor on every step. Same in French, and at a
      narrow window width.
- [ ] Step 1 shows no **Back** button; steps 2 to 4 do.
- [ ] Light theme: the logo stays clear on the light background.

### A25. Command-line tool (added 2026-11-20)

Build: `cargo build -p vestige-cli --release`. Use a throwaway folder: in PowerShell,
`$env:VESTIGE_DATA_DIR = "C:\vestige-cli-test"` (an empty folder; it is emptied at every run, so
do the steps that need saved data in the app instead, or check only what one command shows).

- [ ] `vestige --version` and `vestige help` (also `--lang fr`): commands, options and exit codes.
- [ ] `vestige generate --length 32`: one password, nothing else on screen.
- [ ] `vestige connections`: programs and counts, no address or folder; `--full` adds folders and
      a warning.
- [ ] `vestige status`, then `vestige check`: "not given yet" and a request to run
      `vestige consent` (exit 5), nothing sent. (The "app is open" case, exit 5, is covered by an
      automated test so your real data is never used.)
- [ ] `vestige jane.doe@example.com`: an error that does not repeat the address.

### A26. Linux keyring and clipboard (added 2026-11-20; Ubuntu 24.04 VM)

Development build only (its own folder `~/.local/share/ca.vestige.desktop.dev` and keyring
service `Vestige-dev`; never the installed app's data). The exact commands are in the
2026-11-20 report; in short:

- [ ] `cargo test -p vestige-storage -- --ignored`: the keyring round trip passes (it writes,
      reads and deletes a `Vestige-test` entry).
- [ ] `cargo tauri dev`: first-run screens, add a fake address; close and reopen: the profile is
      still there (the key came back from the keyring). Settings (Advanced) says the key is kept
      in your keyring (Secret Service).
- [ ] The keyring holds two `Vestige-dev` entries (`database-key`, `cache-hmac-key`), seen in
      "Passwords and Keys" (Seahorse) or with `secret-tool search` filtered so no secret prints.
- [ ] With the app closed, the CLI uses the same data: `cargo run -p vestige-cli -- profile`
      lists the fake address, masked. With the app open: exit 5, "in use by the app".
- [ ] No keyring: started with a session bus that does not exist, the app shows the storage
      error screen with the Linux text (no keyring service, start GNOME Keyring or KWallet), and
      the CLI exits 5 with the same text. No file appears with a key in it.
- [ ] Password generator → Copy → paste in Text Editor: same password. The clipboard offers the
      `x-kde-passwordManagerHint` type (`xclip -selection clipboard -t TARGETS -o`). After 30
      seconds, paste again: nothing. Copy again, then copy other text before 30 seconds: the
      other text stays.
- [ ] Copy, then close Vestige at once: the password can no longer be pasted.
- [ ] Settings → Delete all my data: both `Vestige-dev` keyring entries are gone.

### A27. Simple mode v2 (added 2026-11-21; Windows, then the Ubuntu VM)

Release build in a throwaway folder (`cargo xtask release --no-bundle`, then `cargo xtask demo`);
fake data only (`test@example.com`, demo mode for a result). Design: `docs/design/simple-mode-v2.md`.

- [ ] First run in one screen (since 2026-12-11): welcome, language, agreement, Continue to
      Home. No Simple or Advanced question.
- [ ] Simple Home: one sentence, the level as a word and a shape (no number), **Why?** opens the
      points (whole numbers, adding up to the score), one next step. Advanced shows the gauge,
      the number and points with decimals.
- [ ] Demo mode off, offline mode on, then **Check**: "We could not check everything… This is
      not a clean result" and "Not checked", never a clean result.
- [ ] My plan (Simple): only the current step is open; **It’s done** opens the next one; one
      official help page per step. Advanced: All / To do / Done filters.
- [ ] Simple sidebar: Home, My plan, My computer, Password maker, Learn, Settings. Past checks is
      reached from Home, Requests sent from the top-bar line. No theme button in the top bar
      (it is in Settings). Advanced: the 5 groups, History and Network ledger.
- [ ] My computer (Simple): one status sentence, the Wi-Fi sentence, "Most connections go to",
      "Approximate, never proof" and the DB-IP credit. Advanced: search by program, filter by
      kind and by internet / local network.
- [ ] Password maker (Simple): Short / Normal / Long change the length; Copy works and the
      clipboard is cleared after 30 seconds (as A15).
- [ ] Learn (Simple): topic tiles; a tile opens its entries and "All topics" goes back; "Open
      the page" still shows the "this leaves Vestige" step. Advanced: search, section and
      "Open source only" filters.
- [ ] Requests sent (Simple): the count sentence, one line per service, the WebView2 note.
      Advanced: the full table with host search and purpose filter.
- [ ] Settings → **Bigger text**: all text grows at once in both views, no sideways scrolling
      at 1100 px; close and reopen: still on. Delete all my data: back to off.
- [ ] Both languages: switch FR/EN on every page; filters keep their choice. French Simple
      says « demandes », never « requêtes ».
- [ ] Keyboard: Tab reaches every control in order with a visible ring (thicker in Simple);
      Enter and Space activate the tiles, pills and links. Narrator (Windows) / Orca (Linux)
      reads the level word on Home and the status sentence on My computer.
- [ ] Network: `cargo xtask netcheck` after these checks shows no new host.

### A28. My computer reads nothing until asked (added 2026-11-21; Windows, then the Ubuntu VM)

- [ ] Open the app and go to My computer: only the explanation and **Look at my computer**; no
      list, no Wi-Fi, no countries, nothing "loading". Same in Advanced (My connections).
- [ ] Click it: the page reads once. **Refresh** reads again only when clicked. Go to another
      page and back: the explanation shows again.
- [ ] Tick **Remember my choice**, leave and come back: the page reads at once. Settings shows
      "Look when the page opens" (also in Simple while it is on); turn it off there: the page
      waits for the click again. Delete all my data: back to off.
- [ ] Advanced: "Look again every 30 seconds" is off by default; on, the snapshot time changes
      every 30 seconds; off, or leaving the page, or switching to Simple: it stops.
- [ ] Both languages: the explanation and the buttons in French and English.

### A29. Home, redone (added 2026-11-28; Windows, then the Ubuntu VM)

- [ ] Home is centred: no empty band on the right at full screen; at the smallest window
      nothing is cut off (long addresses wrap). Same in French, light and dark, Bigger text.
- [ ] One **Your information** block: add an email and a username with the type choice; each
      shows with ×; the email is masked. No second email question, no "Check a username" card.
- [ ] With an empty list, **Check** is greyed and the reason is written next to it. With an
      email, Check runs the email check; with a username too, the one-time notice comes first
      (once), then the username check.
- [ ] Advanced: "Check a name once, without saving it" opens a small form with its warning;
      the result shows below and is not in Past checks.
- [ ] Password maker → **Is my password safe?**: the field empties at once; the answer shows
      on that page only; Past checks and the score do not change. Requests sent shows one
      password request.
- [ ] Simple and Advanced show the same blocks in the same order, with the "Risk score" gauge
      and the summary in both (Simple: short, with "Show the full summary"); Advanced adds the
      date and opens Why?.
- [ ] Password maker: a leaked password offers **Add to my plan**; My plan then starts with
      "Change the leaked password everywhere you use it". Close and reopen: the step is still
      there; the password is not.
- [ ] Tabs: My computer (Connections, Wi-Fi; in Advanced the Wi-Fi tab has its own button and
      reads nothing before it), Password maker, Settings (four tabs; offline, demo and Delete
      all my data under Privacy and data).

### A30. Phone numbers (added 2026-11-28; Windows, then the Ubuntu VM)

Fake numbers only: `514 555 0123` (NANPA fiction range), `+44 20 7946 0958` (Ofcom drama
range), `+33 6 12 34 56 78` (libphonenumber's example).

- [ ] Your information → **Phone**: the hint "For other countries, start with + and the country
      code" shows; the number is added masked (`+1 ••• ••• ••23`) with ×.
- [ ] **Check** (also in offline mode) shows one card per number: type, country and area;
      "What someone can learn" (Simple: two lines and Show more); "Phone numbers do not change
      the score". Requests sent stays at 0.
- [ ] Advanced: every field; a missing one says "Not in the data for this country" (France has
      no area, Canada no carrier); "Show the full number" shows the three formats and hides
      them again; "Check a number once, without saving it" shows a card and adds nothing.
- [ ] French: Canadian provinces in French (« Québec »), other names as in the data.
- [ ] **Add to my plan**, then My plan: the phone steps with their official page as text.
- [ ] Remove the number: its card leaves Home; PDF and JSON exports show it masked (area only
      with full details); `vestige profile` lists it masked.

### A31. Clean a file (added 2026-11-30; Windows, then the Ubuntu VM)

Generated sample files only: turn on demo mode for the built-in samples, or save the samples
from a test run (`cargo test -p vestige-clean`) and use those. No real photos.

- [ ] Sidebar → **Clean a file**. Drag a photo, a document and a folder from Explorer (Linux: the
      file manager); they appear with their names. **Choose files** works with the keyboard
      (Tab, Enter) and a screen reader names the button.
- [ ] Simple: plain sentences and the place as text, no map. Advanced: every field, and the
      "In the clean copy" column.
- [ ] **Clean**: `name-clean.ext` (French: `name-nettoye.ext`) appears next to each file; the
      originals are unchanged; cleaning again makes `-2`. "Checked again" shows.
- [ ] The clean copies open in the usual programs (photo viewer, PDF reader, Word or LibreOffice).
- [ ] Videos and HEIC (added 2026-12-02): the clean `.mp4` and `.mov` play to the end; the clean
      `.heic` opens in Photos (Windows) and in the image viewer (Ubuntu, `libheif`).
- [ ] Tracked changes: in the clean `.docx` (Word) and `.odt` (LibreOffice) the changes are
      still there, signed "Author" (French: « Auteur »), with no real date.
- [ ] Windows: a file downloaded with a browser shows "Downloaded from" with the address; its
      clean copy still gets Windows' "this file came from the internet" warning.
- [ ] Requests sent stays at 0. Leaving the page clears the list.

### A32. Traffic and Firewall on My computer (added 2026-12-05; Windows, then the Ubuntu VM)

Throwaway data folder only (`cargo xtask demo`). Real connections are read, but nothing is saved.

- [ ] My computer → **Traffic**: nothing happens until **Start watching**. Then "Watching, 0 min"
      shows (a ring and the word) and the top bar says **Watching traffic**.
- [ ] Simple: one sentence on what is happening, the computer's total (about how much was
      received and sent) with a bar chart, the programs in use now. Advanced: search, filters,
      sort, each program's servers with country and network, and its activity bars.
- [ ] Windows: programs show "Open connections · New", not data. Linux: programs show data
      (about how much received and sent); compare with `ss -ti` for one connection.
- [ ] Changing to Connections or Wi-Fi keeps watching; leaving My computer stops it (the top
      bar indicator goes away); **Stop** clears the picture. Turning on demo mode stops it.
- [ ] Leave it watching: after 60 minutes it stops by itself and offers **Start again**.
- [ ] While watching, Vestige's CPU use stays under 1% of one core (Task Manager details, or
      `top -p` on Linux). Requests sent does not change.
- [ ] **Firewall**: nothing is read until **Look at my firewall**. Windows: on or off for each
      network type (compare with Windows Security → Firewall & network protection), the
      programs allowed to receive connections, rules without a readable name shown by program.
      Linux: ufw, firewalld or nftables as installed, and the note that some settings need
      admin rights.
- [ ] Settings → Privacy and data (Advanced): **Traffic** card, both opt-ins off. Turn on
      "Save a summary per day" (30 days) and "Remember programs": watch a minute, Stop, the
      **Past days** card shows today. Switch to Simple: the card is still there while on.
      Watch again: programs seen before no longer say "First time". Turn both off: Past days
      disappears (deleted).
- [ ] Settings (Advanced): **Expert mode** says whether Npcap (Windows) or libpcap (Linux) is
      installed; the switch is greyed out without it.
- [ ] Keyboard only: every button, filter and program row is reachable, with a visible focus.

### A33. Packet capture, expert mode (added 2026-12-06; Windows with Npcap, then the Ubuntu VM)

Throwaway data folder only (`cargo xtask demo`). Needs Npcap (Windows) or libpcap (Linux),
installed by you. Never take a screenshot of real capture.

- [ ] Demo mode, Advanced, Traffic, Start watching: servers show made-up names
      (`www.example.com`...), a **Packet capture** card says it reads made-up packets, and the
      top bar shows **Demo: made-up data**. Windows: programs show data.
- [ ] Without the library: the Expert mode switch is greyed out.
- [ ] With the library, opt-in on, Vestige **not** run as administrator: Start watching. Npcap
      installed with "Restrict Npcap driver's access to Administrators only": the card says the
      adapter could not be opened (admin rights). Without that option (or Linux with capture
      rights): the card counts packets, programs show data on Windows, servers get names.
- [ ] Stop: within a second, `wpcap.dll` (Windows: Process Explorer, DLL view of Vestige) or
      `libpcap.so` (`grep pcap /proc/<pid>/maps`) is no longer loaded.
- [ ] Opt-in on, but not watching: the library is not loaded.
- [ ] CPU while capturing during a video: note Vestige's share of one core.
- [ ] Requests sent does not change; no file appears in the data folder.

### A34. My computer Dashboard and Learn layout (added 2026-12-11; Windows, then the Ubuntu VM)

Throwaway data folder only (`cargo xtask demo`), demo mode for anything you screenshot.

- [ ] My computer opens on **Dashboard**; nothing is read before **Start watching** (Requests
      sent and the top bar unchanged).
- [ ] Start watching: the top bar shows the time, **Detail level: Basic** and one sentence;
      the chart shows Received above the line and Sent below it, with both words.
- [ ] Simple: only the sentence, the chart and **Worth a look**. Advanced: every program with
      its filters, **Where it goes** (map and list agree), **Services**, **What happened**
      (its filters work), and **Get more detail**.
- [ ] Get more detail, Windows: **Open the Npcap site** first says it leaves Vestige; **Open in
      my browser** opens npcap.com in the default browser; **Cancel** does nothing. Linux: the
      package commands select whole with one click.
- [ ] With the library and the opt-in on, while capturing: the badge says **Detailed** and Get
      more detail is gone (A33).
- [ ] Learn, both views, both languages, both themes: search and filters on one row (wrapping
      neatly in a narrow window), tiles of one height, every topic page's cards in the same
      order with a button sized to its text.

## Part B: development build (restart checks)

```powershell
cargo tauri dev
```

Shortcuts are **not** locked in development builds; that is expected here.

- [ ] B1. Accept the consent, dismiss the WebView2 notice, close the window (Ctrl+C in the
      terminal or close it).
- [ ] B2. `Test-Path "$env:LOCALAPPDATA\ca.vestige.desktop.dev\EBWebView"` prints **False**.
- [ ] B3. Run `cargo tauri dev` again: the WebView2 notice does **not** come back; your
      test profile is still there.
- [ ] B4. Settings → **Delete all my data**, then close. Run it once more: consent and
      walkthrough show again (nothing kept), then close it.

## Part C: Linux

**Result (owner, 2026-11-20): verified on an Ubuntu 24.04 virtual machine.**

- [x] All workspace tests pass: 340 passed, 0 failed, 3 ignored (same as Windows).
- [x] The app starts with `cargo tauri dev`.
- [x] Walk-through of the app: no problems.

## Part D: installers (before the release)

- [ ] Windows: `cargo xtask release`, then `cargo xtask installer-test` (silent install, files,
      silent uninstall, real data folder unchanged). Then a normal install by double-click:
      the finish page shows **Run Vestige** / **Lancer Vestige** ticked and opens Vestige; SmartScreen shows "Windows protected your PC" / Unknown publisher; **More info → Run
      anyway**; the Start menu entry opens Vestige; Settings → Apps → Vestige → Uninstall.
- [ ] Linux (Ubuntu VM, from the release workflow's draft): `sha256sum --check --ignore-missing
      SHA256SUMS.txt`; `sudo apt install ./vestige_amd64.deb`, start it from the
      menu, `sudo apt remove vestige` (check the package name); the AppImage after
      `chmod +x` (note whether `libfuse2t64` / `libfuse2` was needed). File names as the README
      says: `Vestige-Setup-x64.exe`, `vestige_amd64.deb`, `Vestige-x86_64.AppImage`.

## Report

For each failed box: section number (e.g. A7), steps, what you expected, what you saw.
