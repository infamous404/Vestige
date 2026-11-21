# Simple mode v2 — design

Status: **approved by the owner on 2026-11-21 with the changes below; built in two batches**
(A: first run, Home, Why?, My plan; B: the other pages, Advanced filters, Bigger text,
readability test, native checklist items). Batch A built on 2026-11-21; batch B built on 2026-11-21 (native item A27). Résumé en français à la fin.

Owner's changes (2026-11-21), applied in this document:
- Step 1 says "Your results stay on this computer" (« Vos résultats restent sur cet
  ordinateur »), not "Everything stays".
- Simple shows only the level word and shape, **no number**; the score number stays in Advanced
  and in Why?.
- French profile line: « Adresses vérifiées : { $emails } »; Simple French uses « demandes »,
  not « requêtes ».
- Open questions answered: 1 points behind Why?; 2 yes; 3 yes (no first-run question, Simple by
  default); 4 yes; 5 yes; 6 yes (Bigger text now).

Goal: Simple mode is easy enough for an older person who is not technical, or a teenager.
Advanced keeps everything, better organised.

## 1. Rules

**Simple**

1. Much less on screen: one topic per page, one card open at a time.
2. Everyday words and short sentences (target below; measured, see section 8).
3. One main action per page: one filled button. Everything else is a plain link or outlined.
4. Big text and big buttons (section 7).
5. Always a clear "what to do next" card.
6. Calm wording. Red only when something is really wrong and needs action now.
7. Colour is never alone: every green, amber or red state has a word and a shape.
8. Everything technical moves to Advanced. **Nothing is deleted, only moved.**

**Advanced**: nothing removed. Clearer groups, technical details folded per row, search or
filters on every long list (section 6).

**Still never hidden in Simple** (rule of the current design, kept): warnings and
confirmations, "Approximate, never proof", "unverified" labels, incomplete-check messages,
errors with their plain reason, attributions and data sources, a setting that is on and
changes what leaves the computer, and the points of each finding. In v2 the points stay one tap
away behind **Why?** on the result, as today in Simple (see open question 1).

## 2. Global changes

| Item | Simple v2 | Advanced (unchanged or improved) |
|---|---|---|
| Base text | 18 px (today 15 px), line height 1.6, lines at most about 65 characters | 15 px, as today |
| Buttons | at least 52 px high, 20 px bold text (WCAG "large text" starts at about 18.7 px bold), full words ("Check", not icons) | 44 px, as today |
| Sidebar | 6 entries, no groups: Home, My plan, My computer, Password maker, Learn, Settings | 5 groups as today, plus History and Network ledger |
| History | reached from Home ("See past checks") | sidebar entry, as today |
| Network ledger | reached from the top-bar line "Vestige has sent N requests" | sidebar entry, as today |
| Top bar | logo, request line, Simple/Advanced, FR/EN | adds the theme button (in Simple it is in Settings) |
| Status | word + shape + colour: ✓ Good (green), ! Worth a look (amber), ✕ Act now (red) | same, plus details |
| Levels | "Low risk", "Medium risk", "High risk", each with its shape | same, plus the number and gauge labels |
| First run | 3 steps to a first result (section 4) | same first run |

Status words, everywhere in Simple:

| State | Shape | English | Français |
|---|---|---|---|
| Fine | ✓ in a circle | Good | Bien |
| Look at it soon | ! in a triangle | Worth a look | À regarder |
| Act now | ✕ in an octagon | Act now | À faire maintenant |
| Unknown or incomplete | ? in a circle (grey) | Not checked | Non vérifié |

## 3. Page by page

Sketches are for layout only; real text is in the wording tables.

### 3.1 Home (today: Dashboard)

Simple shows: one headline sentence for the result, the risk level with its shape, **Why?**,
the **next step** card (the main action), a folded profile line, a folded "Also check a
username" card, "See past checks".

Moves to Advanced: the full summary paragraph and the key-exposures list (Simple shows the
headline and at most two short sentences), the gauge and the score number (Simple shows only
the level word and shape; the number is in Advanced and in Why?), the "Start here" checklist
(replaced in Simple by the next-step card), the top-3 actions box (Simple shows only the first),
attribution line stays (protected) but in small text at the bottom.

Main action, by state: no email yet → **Check**; result with steps left → **Show me how**;
every step done → **Check again**.

```
+------------------------------------------------------------+
| [logo] VESTIGE   Vestige has sent 2 requests   Simple|Adv  FR|EN |
+-----------+------------------------------------------------+
| Home      |  Some of your information has leaked.          |
| My plan   |  A few steps will help.                        |
| My comp.  |                                                |
| Password  |  ! Medium risk                     Why?        |
| Learn     |                                                |
| Settings  |  +------------------------------------------+  |
|           |  | Your next step                           |  |
|           |  | Change your LinkedIn password            |  |
|           |  |            [  Show me how  ]             |  |
|           |  +------------------------------------------+  |
|           |                                                |
|           |  Checking: 1 email address · Change            |
|           |  > Also check a username                       |
|           |  See past checks                               |
|           |  Breach data: XposedOrNot                      |
+-----------+------------------------------------------------+
```

**Why?** opens a simple list, one line per finding: "+12 points: your password was in a leak".

### 3.2 My plan (today: Action plan)

Simple shows: progress ("2 of 5 done"), the steps in order with only the current one open, its
plain instructions and menu path, **It’s done** (main action), the official help link.

Moves to Advanced: step keys, card dates and ids, the finding each step comes from, every
source URL (Simple keeps one "Official help page" link), unverified-French notes stay
(protected) as one short line.

```
  My plan                                   2 of 5 done
  ✓ Change your password on the leaked site
  ✓ Turn on two-step sign-in for your email
  > Change your LinkedIn password           ! Worth a look
      Settings → Sign in and security → Change password
      Official help page
                 [  It’s done  ]
    Hide your Tumblr blog from search
    Delete accounts you no longer use
```

### 3.3 Past checks (today: History, Advanced sidebar)

Simple shows: one sentence trend ("Better than last time"), a list of dates with the level word
and shape. No main action (it is a reading page); a link back to Home.

Moves to Advanced: counts, weights version, exact times, breach ids and site names, delete
buttons (Simple keeps "Delete the whole history" behind Settings).

### 3.4 My computer (today: My connections)

Simple shows: one status sentence ("Everything looks normal" or "1 program is worth a look"),
only the programs worth a look (with the calm note), a folded "Known programs (12)", the Wi-Fi
sentence, one line "Most connections go to: Canada, United States" with "Approximate, never
proof" (protected). Main action: **Refresh**.

Moves to Advanced: every row's addresses, ports, process numbers, folders, per-address country
and network operator, listening ports, "Where does it go?" full tables, Wi-Fi protection and
cipher names (WPA2, CCMP), DB-IP edition.

```
  My computer
  ! 1 program is worth a look. This does not mean it is bad.
    setup-helper.exe — it runs from your Downloads folder.   Why?
  > Known programs (12)
  ✓ Your Wi-Fi is protected with a password.
  Most connections go to: Canada, United States. Approximate, never proof.
                 [  Refresh  ]
```

### 3.5 Password maker (today: Password generator)

Simple shows: the password in large type, **Copy** (main action), **Make another**, a length
choice with three buttons (Short 12, Normal 20, Long 32), the strength in words, the clipboard
note.

Moves to Advanced: the slider and number box (any length 8 to 128), each character-kind switch,
look-alikes, one-of-each, bits of entropy, the symbol list.

```
  Password maker
     Gt7#qL2v!Rm9@xP4sK8e
  Length:  ( Short )  [ Normal ]  ( Long )      Very strong
       [  Copy  ]        Make another
  Copied passwords are erased from the clipboard after 30 seconds.
```

### 3.6 Learn (today: Best practices)

Simple shows: categories as large tiles; inside, each entry with its name, one sentence, its
warning first when there is one, and **Open the page** (with the "this leaves Vestige" step,
protected). Drafts are never shown (as today).

Moves to Advanced: licence, open source, maintenance, audits, every source, dates, "How we
choose" (Simple keeps a one-line link to it).

### 3.7 Requests sent (today: Network ledger, Advanced sidebar)

Simple shows: one sentence ("Vestige has sent 2 requests since you opened it"), a list with the
time, the service in plain words ("Leak lookup", "Password check", "Username check") and the
count, the WebView2 note (protected), "Clear the list".

Moves to Advanced: host names, bytes, HTTP status, the allowlist and opt-in hosts.

### 3.8 Settings

Simple shows: Language, Light or dark, Bigger text (new: 20 px instead of 18), Offline mode,
Save my report (PDF), Delete all my data, About. One-line status for any setting that is on and
changes what is sent (protected), with a link to Advanced.

Moves to Advanced: JSON export, demo mode, sites with the username in the address (switch and
warning), where data and keys live, licences and font details, the history deletion buttons.

### 3.9 Username check (a card on Home)

Simple shows, folded: "Also check a username". Open: the field, **Check this name**, and the
notice before the first check (protected). Result: "Found on 3 sites" and their names, "Is this
you?" note, "Not checked on 120 sites" (protected wording for incomplete).

Moves to Advanced: every site's outcome and reason, HTTP codes, list name and exclusions,
counts per outcome.

## 4. First run: 3 steps to a first result

Today: consent, a 4-step walkthrough, a Simple/Advanced question, then the Dashboard: 6 screens
before anything is checked. v2:

1. **Welcome and agreement** (one screen): what Vestige does in two sentences, the checkbox
   "This is my own information", FR | EN, **Continue**.
2. **Your email address**: one field, one sentence saying what is sent and to whom, **Check**.
   "Also check a password (optional)" is a link that opens a second field.
3. **Your result**: the headline, the level, **Why?**, and the next-step card.

Moved, not deleted: the 4 walkthrough pages become "How Vestige works" in Learn; the
Simple/Advanced question goes (Simple is the default; the switch is always in the top bar and in
Settings); the WebView2 notice becomes a dismissible line on Home on Windows, not a screen.

```
 Step 1                         Step 2                        Step 3
 Check your own information     What is your email address?   Some of your information
 Vestige looks for your email   [ you@example.com        ]    has leaked. A few steps
 address in known data leaks    Vestige asks one leak         will help.
 and tells you what to do.      service about this address.   ! Medium risk   Why?
 Your results stay on this      Nothing else is sent.         Your next step
 computer.                      Also check a password         Change your password
 [x] This is my own             (optional)                    [ Show me how ]
     information. I will not          [  Check  ]
     check other people.
        [ Continue ]   FR|EN
```

## 5. Exact new wording (Simple)

English and French, fr-CA rules (non-breaking space before a colon, ’ apostrophes, « »,
"courriel"). Placeholders as in Fluent.

| Where | English | Français |
|---|---|---|
| Switch | Simple · Advanced | Simple · Avancé |
| Switch hint | Fewer words, bigger text · All the details | Moins de mots, texte plus gros · Tous les détails |
| Nav | Home · My plan · My computer · Password maker · Learn · Settings | Accueil · Mon plan · Mon ordinateur · Créer un mot de passe · Apprendre · Paramètres |
| Request line | Vestige has sent { $count } requests since you opened it. | Vestige a envoyé { $count } demandes depuis son ouverture. |
| Request line, none | Vestige has sent nothing yet. | Vestige n’a encore rien envoyé. |
| Step 1 title | Check your own information | Vérifiez vos propres renseignements |
| Step 1 text | Vestige looks for your email address in known data leaks and tells you what to do. Your results stay on this computer. | Vestige cherche votre adresse courriel dans les fuites de données connues et vous dit quoi faire. Vos résultats restent sur cet ordinateur. |
| Agreement | This is my own information. I will not check other people. | Ce sont mes propres renseignements. Je ne vérifierai pas d’autres personnes. |
| Step 2 title | What is your email address? | Quelle est votre adresse courriel? |
| What is sent | Vestige asks one leak service (XposedOrNot) about this address. Nothing else is sent. | Vestige pose la question à un service de fuites (XposedOrNot) pour cette adresse. Rien d’autre n’est envoyé. |
| Password link | Also check a password (optional) | Vérifier aussi un mot de passe (facultatif) |
| Password note | Only a small part of a scrambled copy is sent. Never the password. | Seule une petite partie d’une copie brouillée est envoyée. Jamais le mot de passe. |
| Main button | Check | Vérifier |
| Checking | Checking… This takes a few seconds. | Vérification… Cela prend quelques secondes. |
| Result, low | Good news: little of your information is out there. | Bonne nouvelle : peu de vos renseignements circulent. |
| Result, medium | Some of your information has leaked. A few steps will help. | Une partie de vos renseignements a fuité. Quelques étapes vont aider. |
| Result, high | Your information has leaked in several places. Let us fix the most important first. | Vos renseignements ont fuité à plusieurs endroits. Commençons par le plus important. |
| Result, none found | Your address was not found in known leaks. | Votre adresse n’a pas été trouvée dans les fuites connues. |
| Incomplete | We could not check everything. Try again later. This is not a clean result. | Nous n’avons pas pu tout vérifier. Réessayez plus tard. Ce n’est pas un résultat propre. |
| Level | ✓ Low risk · ! Medium risk · ✕ High risk | ✓ Risque faible · ! Risque moyen · ✕ Risque élevé |
| Score (Advanced and Why? only) | { $score } out of 100 | { $score } sur 100 |
| Why | Why? | Pourquoi? |
| Why line | +{ $points } points: { $reason } | +{ $points } points : { $reason } |
| Next step | Your next step | Votre prochaine étape |
| Show me | Show me how | Me montrer comment |
| All done | You did every step. Check again in a few months. | Vous avez fait toutes les étapes. Vérifiez de nouveau dans quelques mois. |
| Check again | Check again | Vérifier de nouveau |
| Profile line | Checking: { $emails } email addresses · Change | Adresses vérifiées : { $emails } · Modifier |
| Password leaked | This password was in a leak. Change it everywhere you use it. | Ce mot de passe était dans une fuite. Changez-le partout où vous l’utilisez. |
| Password fine | This password was not found in known leaks. | Ce mot de passe n’a pas été trouvé dans les fuites connues. |
| Username card | Also check a username | Vérifier aussi un nom d’utilisateur |
| Username notice | Each site will see that someone looked for this name. It takes a few minutes. | Chaque site verra que quelqu’un a cherché ce nom. Cela prend quelques minutes. |
| Username found | Found on { $count } sites. Is this you? | Trouvé sur { $count } sites. Est-ce vous? |
| Plan progress | { $done } of { $total } done | { $done } sur { $total } faites |
| Done button | It’s done | C’est fait |
| Help link | Official help page | Page d’aide officielle |
| Past checks | See past checks | Voir les vérifications passées |
| Trend better | Better than last time. | Mieux que la dernière fois. |
| Trend worse | Worse than last time. Your plan shows what to do. | Moins bien que la dernière fois. Votre plan montre quoi faire. |
| Trend same | Same as last time. | Comme la dernière fois. |
| Computer fine | Everything looks normal. | Tout semble normal. |
| Computer look | { $count } program is worth a look. This does not mean it is bad. | { $count } programme mérite un coup d’œil. Cela ne veut pas dire qu’il est dangereux. |
| Wi-Fi fine | Your Wi-Fi is protected with a password. | Votre Wi-Fi est protégé par un mot de passe. |
| Wi-Fi open | Your Wi-Fi has no password. People nearby could see what you send. | Votre Wi-Fi n’a pas de mot de passe. Les gens à proximité pourraient voir ce que vous envoyez. |
| Refresh | Refresh | Actualiser |
| Length | Short · Normal · Long | Court · Normal · Long |
| Copy | Copy | Copier |
| Another | Make another | En faire un autre |
| Copied | Copied. It will be erased from the clipboard in 30 seconds. | Copié. Il sera effacé du presse-papiers dans 30 secondes. |
| Open page | Open the page | Ouvrir la page |
| Bigger text | Bigger text | Texte plus gros |
| Save report | Save my report (PDF) | Enregistrer mon rapport (PDF) |

Messages are new `simple-*` keys; the current messages stay for Advanced (nothing deleted).
Plural forms (1 address, 2 addresses) use Fluent selectors in both languages when built.

## 6. Advanced improvements (nothing removed)

- **Groups**: the sidebar keeps its 5 groups; inside long pages, sections get headings and fold,
  and the folded state is remembered for the session.
- **Less clutter**: identifiers (finding ids, step keys, card ids, HTTP codes) move into one
  "Technical details" line per row, in monospace, folded by default inside Advanced.
- **Search and filters** where lists are long:
  - Username results (600+ sites): search by site name; filter by outcome (Found, Not found,
    Error, Skipped).
  - My connections: search by program; filter by tag (Take a look, Not on list, Known,
    System); filter internet or local network.
  - Network ledger: filter by purpose; search by host.
  - Best practices: search; filter by category and by open source.
  - Action plan: show all, to do, or done.
  - History: filter by level.
- Filters are local (no request), kept when switching language, and reset when leaving the page.

## 7. Accessibility

**Contrast**, measured on the current colour tokens (WCAG 2.2 formula):

| Pair | Dark | Light | Simple v2 rule |
|---|---|---|---|
| Main text on background | 16.5:1 | 16.9:1 | used for all Simple body text |
| Secondary text on background | 10.0:1 | 8.4:1 | allowed for secondary lines |
| Dim text (`--text-3`) on background | 6.1:1 | 5.0:1 | **not used in Simple** (below the 7:1 AAA level) |
| Link and outline blue on background | 6.2:1 | 6.4:1 | links get an underline as well as colour |
| White on blue button | 4.6:1 | 5.5:1 | passes AAA for large text: Simple buttons use 20 px bold, which counts as large (needs 4.5:1) |

Target in Simple: WCAG 2.2 **AAA** for text (7:1 normal, 4.5:1 large), AA everywhere else.

**Text size**: 18 px base in Simple, 20 px with "Bigger text"; the window stays usable at 200 %
zoom with no sideways scrolling; no text in images.

**Keyboard**: every action reachable with Tab in reading order; a visible focus ring at least
3 px; Enter and Space activate; Esc closes any open panel; "Skip to content" link; no keyboard
trap; the main action is the first button after the headline.

**Screen reader**: one `h1` per page, landmarks (navigation, main), status words read before
shapes (shapes are `aria-hidden`), the result announced once in a polite live region ("Check
finished: medium risk"), buttons named by their full words, the switch read as "Display: Simple,
pressed".

**Motion and timing**: no animation that carries meaning; reduced-motion respected; no time
limit except the clipboard clear, which is announced.

**Touch targets**: at least 48 × 48 px in Simple.

## 8. How we test it

### 8.1 Measured readability

LIX = words per sentence + 100 × long words ÷ words (long = more than 6 letters). It works for
French and English. Bands: below 30 very easy, 30–40 easy, 40–50 medium.

Measured on 2026-11-21 with the formula above, on 20 texts each:

| Texts | LIX | Words per sentence |
|---|---|---|
| Current first-run and summary texts, English | 37 | 10.9 |
| Current first-run and summary texts, French | 42 | 12.2 |
| Proposed Simple texts (section 5), English | 22 | 6.0 |
| Proposed Simple texts (section 5), French | 32 | 6.5 |

Built (`crates/i18n/tests/readability.rs`; extended on 2026-11-21 at the owner's request to
**every text the Simple view can show**, not only `simple-*`): message ids in the window's code
outside `<AdvancedOnly>` blocks and Advanced choices, ids that enums hand to the window (errors,
reasons, purposes, outcomes), and the Explainer's "Is this normal?" texts. Left out, with the
reason in the test: attributions and credits (licence wording, names), the command-line texts,
and two Advanced-only texts the scan cannot see. The build fails if any sentence is above 20
words; a text of 15 words or more is above LIX 50 (English) or 55 (French); all texts together
are above LIX 30 (English) or 35 (French), or average above 12 words per sentence; or a word
from the jargon list appears (English: hash, process, port, entropy, protocol, IP, ASN, HTTP,
API, allowlist, breach database; French: hachage, processus, entropie, protocole, IP, ASN,
HTTP, API, liste d’autorisation). Measured after the rewrite: 559 messages; English LIX 29.5,
French LIX 32.3 after a second French pass for headroom (6.7 and 7.1 words per sentence). The pseudo-locale layout check stays in
`language_rules.rs`.

### 8.2 Automated checks

- Guard test: in Simple, no Advanced-only element is in the page (not just hidden); protected
  texts are never moved to Advanced (the current guard, kept).
- Browser preview on every page, both languages, both themes, at 1100 px, at the narrowest
  window and at 200 % zoom: no sideways scroll, one filled button per page.
- Keyboard walk through the first run and every page; Narrator (Windows) and Orca (Linux) read
  the result and the status words.

### 8.3 "Can a beginner do it" tasks (for the owner)

With one person who has never used Vestige (ideally one older person and one teen), on a
development build with **fake data** (a throwaway folder, `test@example.com`, demo mode for the
result). Do not help; note where they hesitate, what they ask, and the time.

| # | Task (read it aloud) | Success |
|---|---|---|
| 1 | Start Vestige and get your first result. | Reaches the result in 3 screens, under 2 minutes, without help |
| 2 | Tell me in your own words how you are doing. | Says the level word and roughly what it means |
| 3 | Find out why you got this result. | Opens **Why?** and reads one line back |
| 4 | Do the first thing Vestige suggests. | Opens the next step and finds "It’s done" |
| 5 | Make a strong password and copy it. | Uses Copy within 30 seconds |
| 6 | Check whether anything on this computer needs a look. | Opens My computer and says "normal" or names the program |
| 7 | Show me what Vestige sent on the internet. | Opens the request line or Requests sent |
| 8 | Switch Vestige to French (or English) and back. | Finds FR/EN in the top bar |
| 9 | Make the text bigger. | Finds Settings → Bigger text |
| 10 | Find where to delete all your data, without doing it. | Finds Settings → Delete all my data |

Record for each task: done alone (yes/no), time, words they used, where they got stuck. A task
fails if fewer than 2 out of 3 people do it alone; the wording or layout is then changed and the
task run again.

## 9. How it would be built (after approval)

- No new dependency, no `unsafe`. CSS only for size (a `data-display="simple"` attribute on the
  page scales tokens); the existing `<AdvancedOnly>` / `<SimpleOnly>` components move content.
- New `simple-*` messages in both languages, measured by the readability test.
- In this order, each step reviewed: first run; Home and Why?; My plan; the other pages; Advanced
  filters; Bigger text.
- Native checklist items for each step (Windows and the Ubuntu VM).

## 10. Open questions for the owner

1. Points per finding: one tap away behind **Why?** in Simple (as today), or always visible?
2. Simple sidebar: History and Network ledger reachable from Home and the top bar only. OK?
3. First run: remove the Simple/Advanced question (Simple by default, switch always visible)?
4. The password check behind a link "Also check a password (optional)" in step 2?
5. "Password maker" / « Créer un mot de passe » instead of "Password generator" in Simple?
6. "Bigger text" in Settings: wanted now, or later?

---

# Mode simple v2 — résumé en français

Statut : **proposition pour la révision du propriétaire (2026-11-21). Rien n’est construit.**

- **But** : un mode simple assez facile pour une personne âgée peu à l’aise avec la
  technologie ou un adolescent. Le mode avancé garde tout, mieux organisé.
- **Règles du mode simple** : beaucoup moins à l’écran, mots de tous les jours et phrases
  courtes, une seule action principale par page, gros texte (18 px) et gros boutons (52 px de haut, texte gras de 20 px),
  toujours une carte « Votre prochaine étape », ton calme, couleur jamais seule (mot + forme :
  ✓ Bien, ! À regarder, ✕ À faire maintenant, ? Non vérifié). Tout ce qui est technique passe en
  mode avancé; rien n’est supprimé.
- **Jamais caché en mode simple** : avertissements, « Approximatif, jamais une preuve »,
  « non vérifiée », vérifications incomplètes, erreurs, attributions, réglages activés qui
  changent ce qui est envoyé, et les points de chaque constat (à un clic, derrière
  « Pourquoi? »).
- **Premier lancement en 3 étapes** : bienvenue et engagement, adresse courriel, résultat. Les
  4 pages d’introduction deviennent « Comment fonctionne Vestige » dans Apprendre; la question
  Simple/Avancé disparaît (Simple par défaut, sélecteur toujours visible).
- **Pages** : Accueil, Mon plan, Mon ordinateur, Créer un mot de passe, Apprendre, Paramètres;
  l’historique et le journal réseau restent accessibles depuis l’accueil et la barre du haut.
- **Mode avancé amélioré** : groupes plus clairs, détails techniques repliés par ligne,
  recherche et filtres sur les longues listes (sites, connexions, journal, bonnes pratiques,
  plan, historique).
- **Accessibilité** : contrastes mesurés (texte principal 16,5:1 et 16,9:1; le texte gris pâle
  n’est pas utilisé en mode simple), cible AAA pour le texte, zoom 200 % sans défilement
  horizontal, clavier complet, lecteur d’écran (titres, repères, annonce du résultat).
- **Tests** : lisibilité mesurée (LIX) — textes actuels : anglais 37, français 42; textes
  proposés : anglais 22, français 32; un test refusera tout texte simple au-dessus de 30
  (anglais) ou 35 (français), ou contenant du jargon. Plus une liste de 10 tâches « débutant »
  à faire passer à une personne qui n’a jamais utilisé Vestige.
- **Questions ouvertes** : voir la section 10 ci-dessus.
