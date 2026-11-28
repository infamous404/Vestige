# UI v3 — one calm layout for every mode and every module

Status: **approved by the owner on 2026-11-22**, with these answers: (1) the phone check goes in
"Check something I received"; (2) My plan stays in the sidebar; (3) Past checks and Requests
sent are in Advanced's sidebar only (Simple reaches them from Home and the top-bar line);
(4) Simple has one "Look at my computer" button for connections and Wi-Fi, Advanced has
separate buttons; (5) "Requests sent" and "Past checks" in both modes. **Batch 1 built on
2026-11-22.** **Home redone on 2026-11-28** (section 12 replaces the Home and Check me
parts of sections 6, 7 and batch 2). Where this document says otherwise, these answers win. Replaces the layout parts of `simple-advanced.md` and `simple-mode-v2.md`; every rule
those documents set about content (what Simple hides, readability, protected texts) stays.

Goal: one clean, calm, professional app that a teen, an older person and a security
professional can all use. Simple and Advanced are **the same app**: same pages, same names, same
order, same places. Simple only shows less. Every planned module (roadmap steps 2 to 5) has a
place in the layout now, so adding it later moves nothing.

## 1. What is wrong today

Found while reviewing the current UI (both modes, both languages, the screenshots of batches A
and B). Items marked ★ were named by the owner.

**Two apps in one**
1. ★ Simple and Advanced look like two different apps: Home vs Dashboard, My plan vs Action
   plan, Password maker vs Password generator, My computer vs My connections, Learn vs Best
   practices, Requests sent vs Network ledger, Past checks vs History.
2. ★ Two different sidebars: six flat entries in Simple, five groups plus History and Network
   ledger in Advanced. Someone who switches mode loses their way.
3. Home in Simple is a separate layout (`dashboard/simple.rs`); the Advanced Dashboard is a
   different page with different order (username check card first, result at the bottom).
4. Page headers differ: some pages use a large title row (`page-head`), others a card with an
   eyebrow (plan, history). The main button sits in the header on some pages, in the body on
   others.
5. Main buttons differ: a big bold button only in Simple, a small one in Advanced.

**Asking twice, unclear actions**
6. ★ Simple asks for the email twice: step 2 of the first run (or the big email card after
   "Skip"), then again in "Your profile".
7. ★ "Start here" repeats the next-step card and the plan, and stays after it is done. Remove.
8. ★ "Check my exposure" is greyed out with no reason when the profile has no email address.
9. Three ways to check a username ("Check my usernames", "Check this username", and the folded
   card on Home) with texts that explain each other; hard to tell which one saves.
10. "Why?" (Simple) and "Why this score" (Advanced) are the same panel with two names.
11. The optional password is a link in the first run, a field in the profile card in Advanced,
    and missing from Simple Home: three places, two behaviours.

**Layout and reading**
12. ★ The profile card has three cramped columns (emails, usernames, password); at 1100 px the
    fields are cut off and the help texts wrap into tall blocks.
13. The top bar is crowded: request counter, Simple | Advanced, FR | EN, theme. The request
    counter looks like a badge but is a link.
14. Settings is one long page; Advanced-only rows are mixed with everyday ones; the theme
    control is in the top bar in Advanced but only in Settings in Simple.
15. My computer puts Wi-Fi between "Where does it go?" and the program list; the order of
    cards does not follow how people read (status, then details).
16. Learn is tiles in Simple and one long list in Advanced.
17. Empty states point to different places ("Go to the Dashboard to start a check" / "Go to Home
    to check") and look different on each page.
18. Banners (demo, offline, errors, incomplete check) look and sit differently from page to page.
19. Demo mode text varies per page; it should be one banner, same place, same words.
20. The trust counter says "42 requests sent this session" in Advanced and a full sentence in
    Simple: same thing, two texts.
21. Filter pills appear above some lists and inside cards on others.

## 2. Principles

1. **One app.** Same pages, names, order and places in both modes. Simple hides details; it
   never moves or renames anything.
2. **One question at a time.** Each page has one purpose line and one main action.
3. **Ask once.** What Vestige needs (email, usernames) lives in one place: Check me. Other pages
   link there.
4. **Never a silent no.** A button is either usable or shows, right next to it, why not and what
   to do ("Add an email address first"). No greyed-out button without words.
5. **Calm by default.** Red only when something needs action now; status is always word + shape
   + colour (`components/status.rs`).
6. **Details fold, never vanish.** Advanced opens the details; Simple keeps them folded or out of
   the page; protected texts (warnings, "Approximate, never proof", unverified labels,
   incomplete checks, errors, attributions, points) are shown in both (guard test kept).
7. **Nothing reads or sends before a click.** My computer's rule extends to every future module:
   a module explains what it will look at or send, then waits for its main action.
8. **Every module uses the page template** (section 5), so new modules look finished on day one.

## 3. Navigation map

Same sidebar in both modes. Entries for modules not built yet are **hidden** (no "coming soon").
The sidebar has three groups without headings in Simple and with small headings in Advanced
(the only visual difference).

| Group | Entry (en / fr) | Holds | Built today | Added by roadmap step |
|---|---|---|---|---|
| — | **Home** / **Accueil** | the result, the next step, shortcuts | yes (merged) | — |
| — | **My plan** / **Mon plan** | the steps to reduce exposure | yes | — |
| Check | **Check me** / **Me vérifier** | profile (email, usernames), exposure check, username check, optional password | yes (moved from Home/Dashboard) | step 2 adds nothing here (see open question 1) |
| Check | **Check something I received** / **Vérifier ce que j’ai reçu** | link, file, email header, phone number, IP or domain | hidden | step 2 (whole hub) |
| Check | **My computer** / **Mon ordinateur** | Connections, Wi-Fi; later Traffic | yes (renamed in Advanced) | step 4 adds the Traffic section |
| Tools | **Clean a file** / **Nettoyer un fichier** | metadata viewer and remover | hidden | step 3 |
| Tools | **Password maker** / **Créer un mot de passe** | maker; later strength check | yes | step 2 adds "Test a password" section |
| Tools | **Learn** / **Apprendre** | best practices, How Vestige works | yes | — |
| Records | **Past checks** / **Vérifications passées** | history | yes (Simple reached it from Home only) | — |
| Records | **Requests sent** / **Demandes envoyées** | what Vestige sent (Network ledger) | yes | every online module adds its lines |
| — | **Settings** / **Paramètres** | settings in sections | yes | each module adds its own section |

Later, from step 5: the Sovereignty Score is a card on Home and a section in My computer (no new
entry); the optional local AI helper is a Settings section plus an "Explain" link on result
pages (no new entry). Nothing in step 5 needs a new sidebar entry.

Why this order: the two pages most people need (result and plan) come first; "Check" is what
Vestige looks at; "Tools" are things you do with Vestige; "Records" are proof of what Vestige
did. History and Requests sent are now in the sidebar in both modes (today Simple hides them),
because one layout means one sidebar; they sit at the bottom, out of the way.

Top bar (both modes): logo · request line (a real link: "Vestige has sent 2 requests" /
« Vestige a envoyé 2 demandes ») · Simple | Advanced · FR | EN. The theme moves to Settings in
both modes (fewer controls up top). Bigger text stays in Settings.

## 4. Design system

Written once in `app/ui/styles/main.css` (tokens at the top, as today) and shown on the Design
preview page. Colours stay as approved on 2026-11-14 (no new colour).

**Spacing** (one scale, `--space-1` … `--space-7`): 4, 8, 12, 16, 24, 32, 48 px. Cards: 24 px
padding (16 px under 700 px width). Between cards: 16 px. Inside a card: 12 px between lines,
24 px before a section heading.

**Type scale** (rem, so Bigger text scales everything): page title 1.75, section title 1.25,
card title 1.1, body 1 (Simple base 18 px, Advanced 15 px, Bigger text 20 / 17 px), small 0.9
(never under 16 px in Simple), monospace for addresses and ids (Advanced only). Line height 1.6
body, 1.25 titles. Lines at most about 70 characters (`max-width: 68ch` on text blocks).

**Radius**: 12 px cards, 999 px pills and buttons, 8 px inputs.

**Card**: surface background, 1 px border, title row (title left, optional status badge or link
right), body, optional "Details" fold at the bottom. One accent left border only for the
next-step card and warnings.

**Buttons** (same sizes in both modes; Simple's 52 px height becomes the standard for the main
button, 44 px for others):
- *Main*: filled blue, bold; **one per page**, always the first button after the purpose line.
- *Secondary*: outlined blue.
- *Link*: underlined text, for "Change", "Why?", "See past checks".
- *Danger*: outlined red, only for deleting; always behind a confirmation checkbox.
- *Not available*: the button stays visible and enabled-looking only if it can do something;
  otherwise a short reason sits next to it with the way to fix it ("Add an email address first ·
  Add one"). No silent grey.

**Input**: label above, help line below (one sentence), error below with icon and plain reason.
Full width up to 32 rem. One column always; never side-by-side fields under 900 px.

**Status badge**: word + shape + colour: ✓ Good / Low risk (green), ! Worth a look / Medium risk
(amber), ✕ Act now / High risk (red), ? Not checked (grey). Shapes `aria-hidden`, word read first.

**Notice** (one component for demo, offline, incomplete check, setting that changes what is
sent, errors): icon + one-line title + optional sentence + optional action; colour by kind
(info blue, warning amber, error red). Always at the top of the page body, in this order: error,
incomplete, setting on, offline, demo.

**Empty state**: one sentence of what will appear here + the one action that fills it (a link to
the page that does it, e.g. "Check me").

**Loading state**: the main button shows "Checking…" with a spinner and stays where it is; the
result area shows a short line ("This takes a few seconds"); a Cancel link when the task can be
stopped.

**Error state**: notice of kind error, plain reason, what to try, never technical text in Simple
(technical line folded in Advanced).

## 5. The page template

Every page, current and future:

```
┌──────────────────────────────────────────────────────────────┐
│ Title                                          [status badge] │  ← h1, one per page
│ One line: what this page is for.                              │
├──────────────────────────────────────────────────────────────┤
│ Notices (error, incomplete, setting on, offline, demo)        │
│ [ Main action ]   reason line if it cannot run yet            │
│ What leaves the computer, when anything does (one line)       │
├──────────────────────────────────────────────────────────────┤
│ Result: headline sentence + status badge                      │
│ Next step card (when there is one)                            │
├──────────────────────────────────────────────────────────────┤
│ ▸ Details  (folded in Simple, open in Advanced)               │
│ ▸ Advanced tools: filters, search, technical lines (Advanced) │
├──────────────────────────────────────────────────────────────┤
│ Sources and credits (small)                                   │
└──────────────────────────────────────────────────────────────┘
```

Built as one component (`PageFrame`: title, purpose, notices, main action, result, details,
credits) so a new module fills slots instead of inventing a layout. Pages with sections (My
computer, Check something I received, Password maker, Settings) use **section tabs** under the
purpose line, the same in both modes: tabs are plain links that change the page section, not new
pages.

## 6. Before and after, page by page

| Page | Today | After |
|---|---|---|
| Top bar | counter chip, Simple/Advanced, FR/EN, theme (Advanced) | logo, request line as a link, Simple/Advanced, FR/EN; theme in Settings |
| Sidebar | 6 flat (Simple) / 5 groups + 2 (Advanced) | same entries both modes, 3 groups; headings only in Advanced; hidden entries for modules not built |
| First run | 3 steps; step 2 "Skip" leads to Home asking again | 3 steps kept; "Skip" lands on Check me, where the email field is the main action (asked in one place only) |
| Home | Simple: own layout; Advanced: Dashboard with Start here, username card, profile, gauge, summary, top 3 | one Home: result headline + badge, Why?, next step, shortcuts to Check me and My plan; Advanced adds the gauge, summary paragraph and key exposures (opened); no profile, no username check, no Start here |
| Check me | did not exist (profile and checks on Home/Dashboard) | profile (one column), main action "Check my email addresses", username check section, optional password; result summary links to Home and My plan |
| My plan | progress, current step open (Simple), all open + filters (Advanced) | same page, template header; filters stay Advanced |
| Check something I received | — | hidden until step 2; designed now (section 7.3) |
| My computer | explanation + "Look at my computer"; cards: normal?, where, Wi-Fi, programs | same rule; tabs Connections · Wi-Fi (· Traffic later); order: status, programs, where it goes; Wi-Fi in its own tab |
| Clean a file | — | hidden until step 3; same template: choose a file, see what is hidden, remove, save a clean copy |
| Password maker | Simple: lengths; Advanced: slider and switches | same; tabs Make a password (· Test a password, step 2) |
| Learn | tiles (Simple) / long list + filters (Advanced) | tiles in both; a tile opens its section; Advanced adds search and filters above the tiles |
| Past checks | in sidebar only in Advanced | in sidebar in both; same page as today |
| Requests sent | "Network ledger" title in Advanced | one name in both; Advanced keeps the table and filters |
| Settings | one long page | sections with tabs: General (language, view, theme, bigger text), Privacy (offline, what is stored, Delete all my data), Checks (username sites in the address), My computer (remember my choice), Reports (PDF, JSON in Advanced), About; settings that change what is sent stay visible in Simple while on |
| Storage error | own screen | unchanged (works before the app opens) |
| Demo mode | banner text varies | one notice, same words everywhere |

Removed: Start here (component, setting `ui.start_here_dismissed` kept read-only for old data,
texts deleted), the separate Simple Home layout, "Top 3 actions" box (the next-step card and My
plan replace it), the duplicate Simple/Advanced page names.

## 7. Sketches

### 7.1 Home — Simple

```
┌ VESTIGE ──────────── Vestige has sent 2 requests ─── Simple|Advanced ── FR|EN ┐
│ Home            │ Home                                                         │
│ My plan         │ Your result and what to do next.                             │
│                 │                                                              │
│ Check me        │  Some of your information has leaked.                        │
│ My computer     │  A few steps will help.                                      │
│                 │  ! Medium risk                                   Why?        │
│ Password maker  │                                                              │
│ Learn           │  ┃ Your next step                                            │
│                 │  ┃ Change your LinkedIn password                             │
│ Past checks     │  ┃                     [  Show me how  ]                     │
│ Requests sent   │                                                              │
│                 │  Checked: 2 email addresses, 1 username · Check again        │
│ Settings        │  Breach data: XposedOrNot …                                  │
└─────────────────┴──────────────────────────────────────────────────────────────┘
```

No result yet: headline "Let's check your email address", one main button "Check me" that opens
Check me with the email field focused.

### 7.2 Home — Advanced

```
│ HOME            │ Home                                                         │
│ Home            │ Your result and what to do next.                             │
│ My plan         │ ┌ Score ─────────┐ ┌ Summary ──────────────────────────────┐ │
│ CHECK           │ │   ◜ 62 ◝       │ │ Your addresses appear in 3 breaches…  │ │
│ Check me        │ │  Medium risk   │ │ ▾ Key exposures                       │ │
│ My computer     │ │  0        100  │ │   • Password in ExampleShop (+14)     │ │
│ TOOLS           │ └────────────────┘ └───────────────────────────────────────┘ │
│ Password maker  │ ┃ Your next step: Change your LinkedIn password [Show me how]│
│ Learn           │ ▾ Why this score (open): every finding with its points       │
│ RECORDS         │ Checked Nov 15 · 2 addresses · 1 username · Check again      │
│ Past checks     │ Sources and credits                                          │
│ Requests sent   │                                                              │
│ Settings        │                                                              │
```

Same blocks as Simple, in the same order; Advanced adds the gauge, the summary paragraph and
opens "Why this score".

### 7.3 Check me (both modes; Advanced shows the details lines)

```
│ Check me                                                                       │
│ See if your email address or username appears in known leaks or public sites.  │
│                                                                                │
│ Email addresses                                                                │
│  Email 1 (a•••@e•••.com)  ✕       [ you@example.com        ] [Add]             │
│  Vestige asks one leak service (XposedOrNot). Nothing else is sent.            │
│                                                                                │
│ [  Check my email addresses  ]                                                 │
│  ▸ Also check a password (optional)                                            │
│                                                                                │
│ Usernames                                                                      │
│  alex_sample  ✕                   [ username               ] [Add]             │
│  [ Check my usernames ]   ▸ Check another name once, without saving it         │
│  Each site sees that someone looked for this name.                             │
│                                                                                │
│ Result: Found in 3 leaks · Found on 2 sites · ! Medium risk   See on Home      │
│ ▸ Details (sites one by one, reasons; open in Advanced)                        │
```

One column. The main action is "Check my email addresses"; if there is no address, the button is
replaced by the email field's own "Add" plus the line "Add an email address to check it". The
username check is a secondary button in its own section.

### 7.4 Check something I received (step 2, hidden until built)

```
│ Check something I received                                                     │
│ Check a link, file, email or number someone sent you. You choose what to send. │
│ [ Link ] [ File ] [ Email header ] [ Phone number ] [ IP or domain ]  ← tabs   │
│ ── Link ─────────────────────────────────────────────────────────────────────── │
│ [ paste a link                                   ]                             │
│ Checked on this computer first. Online sources only if you turn them on.       │
│ [  Check this link  ]                                                          │
│ Result: ✓ Nothing known against this link · Approximate, never proof           │
│ ▸ What was checked and where (sources, what was sent, Requests sent link)      │
```

Each tab follows the template: local check first; any online source is off by default, named,
and shows "what leaves your computer" before the button; every request goes to Requests sent.
File tab: "Vestige looks at the file here. Only a fingerprint (hash) is sent, and only if you
turn on a source" (VirusTotal: user's own key, hash first, never uploads unless the person asks,
note that the hash goes to Google).

### 7.5 My computer

```
│ My computer                                                                    │
│ See which programs on this computer use the internet. Nothing is read until    │
│ you ask.                                                                       │
│ [ Connections ] [ Wi-Fi ] ( [ Traffic ] from step 4 )        ← tabs            │
│ ── Connections ──────────────────────────────────────────────────────────────── │
│ (before the click) What this page looks at … nothing is saved or sent.         │
│ [  Look at my computer  ]   ☐ Remember my choice                               │
│ (after) ✓ Everything looks normal.                       Refresh               │
│  Programs worth a look (open) · ▸ Other programs (12)                          │
│  Most connections go to: Canada, United States. Approximate, never proof.      │
│ ▸ Details (addresses, ports, folders, filters: open in Advanced)               │
```

The Wi-Fi tab has its own "Look at my Wi-Fi" button (today's single click reads both; the
design splits them so each tab reads only what it shows). Traffic (step 4) gets its own tab with
the same "explain, then one button" rule.

### 7.6 Settings

```
│ Settings                                                                       │
│ Choose how Vestige looks and what it keeps.                                    │
│ [ General ] [ Privacy ] [ Checks ] [ My computer ] [ Reports ] [ About ]       │
│ ── General ──────────────────────────────────────────────────────────────────── │
│ Language        ( Français | English )                                         │
│ View            ( Simple | Advanced )   Fewer words · All the details           │
│ Theme           ( Dark | Light )                                               │
│ Bigger text     [ off ]                                                        │
│ ── Privacy ──── Offline mode · What Vestige keeps · Delete all my data         │
```

A setting that changes what leaves the computer shows a notice on the General tab too while it
is on, so it is never hidden behind a tab.

## 8. New wording

Only texts that change or are new; existing approved Simple texts stay. All must pass the
readability test (`crates/i18n/tests/readability.rs`) before they ship.

| Where | English | Français |
|---|---|---|
| Nav | Home · My plan · Check me · My computer · Password maker · Learn · Past checks · Requests sent · Settings | Accueil · Mon plan · Me vérifier · Mon ordinateur · Créer un mot de passe · Apprendre · Vérifications passées · Demandes envoyées · Paramètres |
| Nav, later | Check something I received · Clean a file | Vérifier ce que j’ai reçu · Nettoyer un fichier |
| Nav groups (Advanced) | Check · Tools · Records | Vérifier · Outils · Registres |
| Home purpose | Your result and what to do next. | Votre résultat et quoi faire ensuite. |
| Home, no result | Let’s check your email address. | Vérifions votre adresse courriel. |
| Home, button | Check me | Me vérifier |
| Home, checked line | Checked: { $emails } email addresses, { $usernames } usernames · Check again | Vérifié : { $emails } adresses courriel, { $usernames } noms d’utilisateur · Vérifier de nouveau |
| Check me purpose | See if your email address or username appears in known leaks or public sites. | Voyez si votre adresse courriel ou votre nom d’utilisateur figure dans des fuites connues ou sur des sites publics. |
| Check me, main | Check my email addresses | Vérifier mes adresses courriel |
| Reason line | Add an email address to check it. | Ajoutez une adresse courriel pour la vérifier. |
| Username once | Check another name once, without saving it | Vérifier un autre nom une fois, sans le garder |
| Why (both modes) | Why this result? | Pourquoi ce résultat? |
| My computer purpose | See which programs on this computer use the internet. Nothing is read until you ask. | Voyez quels programmes de cet ordinateur utilisent Internet. Rien n’est lu avant que vous le demandiez. |
| Wi-Fi button | Look at my Wi-Fi | Regarder mon Wi-Fi |
| Settings purpose | Choose how Vestige looks and what it keeps. | Choisissez l’apparence de Vestige et ce qu’il garde. |
| Settings tabs | General · Privacy · Checks · My computer · Reports · About | Général · Confidentialité · Vérifications · Mon ordinateur · Rapports · À propos |
| Received purpose (step 2) | Check a link, file, email or number someone sent you. You choose what to send. | Vérifiez un lien, un fichier, un courriel ou un numéro qu’on vous a envoyé. Vous choisissez ce qui est envoyé. |
| Clean a file purpose (step 3) | See what a file hides, then remove it. All on this computer. | Voyez ce qu’un fichier cache, puis enlevez-le. Tout se fait sur cet ordinateur. |
| Demo notice (one text) | Demo mode: these are made-up results. Nothing is looked up. | Mode démo : ces résultats sont inventés. Rien n’est cherché. |
| Request line | Vestige has sent { $count } requests | Vestige a envoyé { $count } demandes |

Removed texts: every `start-*`, `simple-nav-*` duplicates (one name per page), "Why this score"
vs "Why?" (one text), `empty-go-dashboard` / `simple-go-home` (one empty-state text per page).

## 9. Build plan (three batches, a review after each)

**Batch 1 — the frame.** Design system tokens and components (`PageFrame`, `Notice`, `Status`,
`EmptyState`, buttons), one sidebar for both modes with hidden slots, top bar, page names
unified, theme into Settings, Start here removed, every existing page moved into the template
without changing its content. Tests: guard that both modes render the same sidebar entries and
page titles; guard that every page uses `PageFrame`; readability test; screenshots of every page,
both languages, both modes.

**Batch 2 — Home and Check me.** New Check me page (profile in one column, email asked once,
main action with reason line, username section, optional password); one Home for both modes;
first run "Skip" lands on Check me; Why? named once; demo notice unified. Flow tests unchanged
(commands do not change); UI guard for "no silent disabled button" (every `disabled=` has a
reason line next to it).

**Batch 3 — sections and polish.** Section tabs for My computer (Connections, Wi-Fi with its own
button), Password maker, Settings (six tabs), Learn tiles in both modes, Past checks and Requests
sent in both sidebars, empty and loading states everywhere, native checklist item A29 (Windows
and the Ubuntu VM), readability pass on every new text.

No new dependency, no `unsafe`, no network change in any batch. The step 2 to 5 modules then
add one sidebar entry (already reserved) or one tab, using `PageFrame`.

## 10. Kept from earlier decisions

Simple rules and the readability test; status word + shape + colour; protected texts never
hidden (guard test); My computer reads nothing before the click (guard and flow tests); Bigger
text (both views); accessibility targets (AAA text in Simple, 48 px targets, 3 px focus ring,
one h1 per page, keyboard order, reduced motion); fr/en for every text; (replaced on
2026-11-28: the risk score gauge now shows in both views, see section 13) no score number in
Simple outside Why?; one main action per page.

## 11. Open questions for the owner

1. **Phone number**: the roadmap puts the phone check in "Check something I received" (a number
   that called you), the navigation proposal in "Check me". Recommendation: in "Check something
   I received", because the project's scope is to check what you received, never to look up
   other people, and an offline origin check of your own number tells you nothing new.
2. **My plan in the sidebar**: not in the proposal; recommended to keep it as the second entry
   (it is where "Show me how" leads, and people come back to tick steps).
3. **History and Requests sent in Simple's sidebar**: one layout means they appear in both modes
   (bottom group). OK, or keep them out of Simple's sidebar (reached from Home and the top bar)?
4. **Wi-Fi with its own button**: split from the connections click (each tab reads only what it
   shows), or keep one click that reads both?
5. **Names**: "Requests sent" for the Network ledger in both modes (plain words), and "Past
   checks" for History in both?

## 12. Home, redone (owner, 2026-11-28)

The owner tested batch 1 in the real window. Home was not acceptable: Simple stopped at about
70 % of the window (fields cut off: "name@exa…"), the email was asked twice ("What is your email
address?" and "Your profile"), there were two username areas, and main buttons looked disabled
with no reason. This section replaces the Home part of batch 2 and the "Check me" page: what
Vestige checks lives on Home, in one block.

### Before and after

| | Before (batch 1) | After |
|---|---|---|
| Width | content left-aligned, 1280 px cap; Simple capped at 760 px | content centred, one cap for every page (1120 px), fluid below it; every field and chip wraps, nothing is cut |
| Email | "What is your email address?" card and "Your profile" | one **Your information** block |
| Usernames | profile usernames + "Check a username" card with two buttons | usernames are items of Your information; the one-off check is a small Advanced link inside the block |
| Password | field in Your profile | Password maker page: **Is my password safe?** (same privacy text, same 5-character fingerprint prefix, never saved) |
| Main button | Simple "Check", Advanced "Check my exposure", "Check my usernames" | one **Check**: emails, then saved usernames (after the one-time notice); phone later |
| Disabled button | greyed, no reason | the reason is written next to it ("Add an email address or a username first.") |
| Layouts | Simple and Advanced each had their own Home | one Home; Advanced adds the gauge, the summary with key exposures, the date, and opens Why? |

### Your information

One list of what Vestige checks for you, each item masked (emails) with a remove button, one add
field with a type choice. Types: Email, Username, and **Phone, reserved**: the type exists in the
window's model (`InfoKind::Phone`) and the list and layout handle it, but it is not offered until
the phone module exists (storage for numbers comes with that module). Usernames stay shown in
full, as decided on 2026-11-16 (they are public and you must recognise them).

The password check leaves Home. On the Password maker it is a separate check: the result shows on
that page only, is never saved and does not change the score (like the one-off username check).
First run keeps its approved optional password.

### Sketches

Before any check (Simple; Advanced is the same with group headings and the one-off link):

```
┌ VESTIGE ─────────────────── Vestige has sent 0 requests ── Simple|Advanced ─ FR|EN ┐
│ Home            │            Home                                                  │
│ My plan         │            Your result and what to do next.                      │
│ ─────────       │   ┌──────────────────────────────────────────────────────────┐   │
│ My computer     │   │ Nothing checked yet                                      │   │
│ ─────────       │   │ Add your email address below, then press Check.          │   │
│ Password maker  │   └──────────────────────────────────────────────────────────┘   │
│ Learn           │   ┌ Your information ────────────────────────────────────────┐   │
│ ─────────       │   │ Vestige checks these for you. They stay on this computer.│   │
│ Settings        │   │ Email 1 (n•••@e•••.com)  ×     sample_user  ×            │   │
│                 │   │ (Email|Username)  [ name@example.com          ] [ Add ]  │   │
│                 │   │ [  Check  ]  Add an email address or a username first.   │   │
│                 │   │ What is sent: …                                          │   │
│                 │   └──────────────────────────────────────────────────────────┘   │
└─────────────────┴──────────────────────────────────────────────────────────────────┘
```

After a check, Simple:

```
│   ┌──────────────────────────────────────────────────────────┐   │
│   │ Some of your information has leaked. A few steps help.   │   │
│   │ ◆ Medium risk                         Why?               │   │
│   └──────────────────────────────────────────────────────────┘   │
│   ┃ Your next step: Change your password   [ Show me how ]       │
│   ┌ Your information … [ Check ] (outlined: Show me how is main) ┐│
│   See past checks · Breach data: XposedOrNot …                   │
```

After a check, Advanced (same blocks, same order, more detail):

```
│   ┌──────────────────────────────────────────┬───────────────┐   │
│   │ Some of your information has leaked.     │    ◜ 62 ◝     │   │
│   │ ◆ Medium risk      Why this result?      │  Medium risk  │   │
│   │ Checked Nov 28, 2026 at 10:04            │  0       100  │   │
│   └──────────────────────────────────────────┴───────────────┘   │
│   ┃ Your next step …                         [ Show me how ]     │
│   ┌ Summary + Key exposures ┐   ▾ Why this score (open)          │
│   ┌ Your information … + "Check a name once, without saving it" ┐│
```

### Wording

| Key | English | Français |
|---|---|---|
| `home-info-title` | Your information | Vos renseignements |
| `home-info-intro` | Vestige checks these for you. They stay on this computer. | Vestige les vérifie pour vous. Ils restent sur cet ordinateur. |
| `home-info-empty` | Nothing added yet. | Rien d’ajouté pour l’instant. |
| `home-type` | What to add | Quoi ajouter |
| `home-type-email` / `-username` / `-phone` | Email / Username / Phone | Courriel / Nom d’utilisateur / Téléphone |
| `home-add-email` / `home-add-username` | Add an email address / Add a username | Ajouter une adresse courriel / Ajouter un nom d’utilisateur |
| `simple-check` (kept) | Check | Vérifier |
| `home-why-empty` | Add an email address or a username first. | Ajoutez d’abord une adresse courriel ou un nom d’utilisateur. |
| `home-why-running` | A check is running. | Une vérification est en cours. |
| `home-why-offline` | Usernames cannot be checked in offline mode. | Les noms d’utilisateur ne se vérifient pas en mode hors ligne. |
| `home-what-sent` | Emails go to one leak service (XposedOrNot). Usernames go to each site on the list, after a notice. | Les courriels vont à un service de fuites (XposedOrNot). Les noms vont à chaque site de la liste, après un avis. |
| `home-empty-title` | Nothing checked yet | Rien de vérifié pour l’instant |
| `home-empty-body` | Add your email address below, then press Check. | Ajoutez votre adresse courriel plus bas, puis appuyez sur Vérifier. |
| `home-empty-ready` (list not empty) | Your list is ready. Press Check when you want. | Votre liste est prête. Appuyez sur Vérifier quand vous voulez. |
| `home-once-link` | Check a name once, without saving it | Vérifier un nom une fois, sans le garder |
| `generator-check-title` | Is my password safe? | Mon mot de passe est-il sûr? |
| `generator-check-button` | Check this password | Vérifier ce mot de passe |

The password field keeps `firstrun-password-label` and the exact privacy text
`profile-password-help`; its results keep `simple-password-leaked`, `simple-password-fine` and
the `password-outcome-*` notices.

### Rules kept

First run, protected texts (notices, attributions, Why? with points: guard test), readability
test on every new text, status word + shape + colour, Bigger text, 48 px targets and 3 px focus in
Simple, My computer reads nothing before the click, fr/en. Guard: Home has one `<button` that
starts a check, and every disabled main button has a reason line next to it.

## 13. Batch 3 and polish (owner, 2026-11-28)

Owner's decisions: usernames stay in full; the Password maker check stays out of the score, and
when the password is found in a leak it offers **Add to my plan** (the step "Change the leaked
password everywhere you use it"; only the count is saved, never the password); the **risk score
gauge and the report summary show in both views**, labelled "Risk score" / « Score de risque »
with the level word and shape under the number, so a high number never reads as a good grade.
Simple shows a short summary (at most three sentences, always keeping an incomplete-check
sentence, and the top three exposures) with "Show the full summary"; Advanced starts full.

Built:

| Where | What |
|---|---|
| Every page | `PageFrame`; section tabs (`components/tabs.rs`, `aria-pressed`, underline, not colour alone) where a page has sections |
| My computer | tabs Connections · Wi-Fi (Traffic later). Simple: one "Look at my computer" reads both. Advanced: each tab's button reads only that part ("Look at my connections", "Look at my Wi-Fi"); Refresh reads the tab's part. `read_now` stays the only read. |
| Password maker | tabs Make a password · Is my password safe? |
| Settings | tabs General · Privacy and data · Reports · About, the same in both views and never empty. The settings that change what is sent or read (offline, demo, username sites in the address, remember My computer) and "Delete all my data" are under Privacy and data; the ones visible only in Advanced still show in Simple while on. (The six tabs of section 6 would leave two of them empty in Simple.) |
| Learn | topic tiles in both views; Advanced adds search and the open-source filter above the tiles (a search lists matches from every topic) |
| My plan | demo notice first, progress as words and a bar |
| States | loading lines with a spinner and a word; empty states dashed; errors as red banners with a reason; one demo notice look (amber, sparkles) on every page |

### 13.1 Rough edges fixed (owner, 2026-11-28)

French names that fit the sidebar on one line (« Mot de passe », « Historique »); the Past checks
chart says "Risk score (higher means more risk)"; Requests sent says "nothing sent yet" once;
the intro paragraphs of Learn and Past checks (they repeated the page's purpose) became small
notes at the end of the page (they say what is kept and what the page never does); Learn shows
the tiles first, with "How Vestige works" and "How we choose" folded below, in both views; the
report summary and the "Is this normal?" explanations show as short lines (`Explainer::
explain_lines`), the explanations folded under "Why?" in both views (open in Advanced); Home is
tighter (smaller gaps, gauge and headline; "Show me how" beside the next step; Check right after
the list) so the main action is in the first screen at the default window and 200 % scaling
(measured in the native window: Check and "Show me how" fully visible in Simple and Advanced,
English and French).

