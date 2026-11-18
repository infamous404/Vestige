# Simple and Advanced views — design

Status: **approved by the owner on 2026-11-18 and built**, with two additions from the owner:
Simple wording is plain and non-technical in both languages ("program", not "process"), and the
first run asks once: Simple (recommended) or Advanced. Français plus bas.

**Revision after the owner's native run (A20 not passed, 2026-11-18).** The switch worked, but
the views looked almost the same: most Advanced additions sat in closed rows, cards and panels,
and Simple hid almost nothing. Now:

- Advanced **opens** what it details: "Why this score" (with finding IDs), every action card,
  every My connections row, the username site-by-site list.
- Simple is calmer: the finer password options (look-alikes, one of each), history counts,
  best-practice licence/audit/maintenance details, Wi-Fi cipher, ledger sizes and allowlists are
  Advanced only.
- My connections has **no button of its own**: the global switch opens or closes its rows.
- The Profiles page is merged into the Dashboard; its Advanced additions (HTTP codes, list name
  and exclusions) moved with it.
- UI API in `app/ui/src/display.rs`: `<AdvancedOnly>`, `<SimpleOnly>`, `<AdvancedOrWhileOn>`,
  `use_advanced()`. Guard tests: protected texts are never inside `<AdvancedOnly>` or
  `<SimpleOnly>`; no page reads the mode another way; no page-level Advanced button.
- The table below is kept as the original design; where it says "My connections keeps its own
  Advanced button" or "Profiles", this revision replaces it.

**As built (differences from the table below):** the Simple status line for a setting that is on
also covers demo mode; such settings use `<AdvancedOrWhileOn>` (shown in Advanced, and in Simple
while on, so they can be turned off). "Open source: yes / no" stays in Simple on the
best-practices page (plain and useful); the font credit and licence line stay in Simple
(attributions). The connections page's own Advanced view is unchanged. Test 2 checks that the
choice is read back from the encrypted database on every status read; flow tests cannot restart
the app (throwaway data keeps its keys in memory only), and settings surviving a restart are
covered by the storage tests and native checklist item A20.

## The switch

- One global switch, **Simple | Advanced**, in the top bar next to the language and theme
  buttons, and the same choice in Settings → Appearance. **Simple is the default.**
- A display setting only: saved in the encrypted database like the theme (`display.mode`,
  value `simple` or `advanced`, nothing else). It changes what the window shows, never what
  Vestige checks, sends, stores, scores or exports. Turning it on or off makes no network
  request (the Network ledger stays the same).
- Same style, colours and layout in both. Advanced only **adds** lines, columns and panels; it
  never moves or restyles what Simple shows.
- My connections keeps its own **Advanced** button. It starts in the global choice; pressing it
  changes that page only, for as long as the page is open (not saved).

## What Simple never hides

These are shown in both views, always:

- warnings, notices and confirmations (consent, the username-check notice, the WebView2
  notice, "this leaves Vestige", "Delete all my data", export warnings);
- "Approximate, never proof", "unverified" labels, incomplete-check banners, errors and their
  plain reason (only the HTTP code is Advanced);
- the points each finding adds to the score (a hard rule: the score is fully explainable);
- attributions and data sources (XposedOrNot, Pwned Passwords, WhatsMyName, DB-IP, GeoNames);
- any setting that is **on** and changes what leaves the computer (for example "sites that put
  the username in the host name"): in Simple it shows as a one-line status with a link to
  Settings, even though the switch itself is in Advanced.

## Page by page

| Page | Simple shows | Advanced adds |
|---|---|---|
| Dashboard | Score gauge and level, report summary, key exposures, "Why this score" (each finding with its points), Your top 3 actions, profile (emails, usernames, password field), attribution | Finding IDs (`breach/<id>`, `data/<kind>`…) and the confidence word next to each finding (the "unverified" label itself stays in Simple); scoring weights version; breach dates as exact dates; link to `docs/scoring.md` |
| Profiles (usernames) | Check a username, Check my usernames, found profiles with the details panel, counts per outcome, every site with its outcome and plain reason, notice and attribution | HTTP status per site; dataset label and date; how many list entries Vestige leaves out and why (broken, POST, headers, plain HTTP, anti-bot); "Technical details" button folded into the global switch |
| Action plan | Steps in order, cards with menu paths, resolved marks, sources | Step keys; card `last_verified` dates and card IDs; which finding each step comes from (finding ID) |
| History | Trend, list of checks with score and level, changes since last time | Weights version of each entry, exact time, breach IDs and site names in each entry |
| My connections | "Is this normal?", "Where does it go?" (countries and operators, placed of total), programs with tags and plain notes, Wi-Fi card (protection, encryption, signal) | Addresses, ports, protocol, process numbers, program folders (`%USERPROFILE%`…), per-address country and operator (ASN number), listening ports, DB-IP edition, Wi-Fi authentication and cipher names as Windows reports them |
| Password generator | Password, length, character options, strength in words, copy and its privacy notes | Exact entropy in bits and the formula used, alphabet size, the symbol list |
| Best practices | Sections, entries, "How we choose", debloat warnings, open-link notice | Licence identifier, audit details, maintenance data, all source URLs, `last_verified` dates |
| Network ledger | Each service contacted (host), when, why (purpose), number of requests, "session only", WebView2 note | Bytes sent and received, HTTP status, the full allowlist and the opt-in host list, sizes note |
| Settings | Language, theme, Simple/Advanced, offline mode, PDF export, privacy summary, data sources, Delete all my data, About | JSON export and a link to the schema (`docs/export-format.md`, `docs/schema/`), demo mode, username-in-host switch (with its warning), where keys and data live (paths), font and licence details |
| First run, notices, errors | Unchanged | Nothing added |
| PDF report, JSON export | Unchanged by the switch (the PDF has its own masking box; JSON stays complete) | — |

## How it is built (after approval)

- `display.mode` setting, loaded with the app status; a `DisplayMode` signal in the UI context.
- One component, `<AdvancedOnly>`, wraps everything Advanced adds; nothing else checks the mode.
  Simple content is never wrapped.
- The My connections page toggle reads the global signal at open, then keeps its own.
- No new dependency, no `unsafe`, fr and en complete.

## Test list

1. Unit: a missing or unknown `display.mode` value reads as Simple; only `simple` and
   `advanced` can be saved.
2. Flow test (mock runtime): set Advanced, restart the state, the choice is kept; "Delete all
   my data" resets it to Simple; switching makes no ledger entry.
3. Guard test: the message ids of warnings, notices, attributions, "approximate", "unverified",
   errors and points never appear inside an `<AdvancedOnly>` block (source scan).
4. Guard test: the mode is read only through `<AdvancedOnly>` and the connections toggle.
5. Browser preview, every page, both languages, both themes: in Simple no Advanced element is
   in the page (not just hidden); in Advanced each listed addition appears; switching keeps the
   page, its filters and its scroll position.
6. Keyboard and screen reader: the switch is a two-button group with `aria-pressed`, reachable
   with Tab, visible focus; Narrator reads "Simple, pressed" / « Simple, activé ».
7. Pseudo-locale layout at 1100 px and at the narrowest window: no overflow in either view.
8. My connections: the page button starts in the global choice, changes the page only, and the
   global switch is unchanged after leaving the page.
9. Native checklist item (owner): switch in the native window, close and reopen (kept), PDF and
   JSON identical in both views.

---

# Vues Simple et Avancée — conception (ébauche pour la révision du propriétaire)

Statut : **proposition, rien n'est construit.**

## Le sélecteur

- Un seul sélecteur global, **Simple | Avancé**, dans la barre du haut à côté des boutons de
  langue et de thème, et le même choix dans Paramètres → Apparence. **Simple par défaut.**
- Un réglage d'affichage seulement : enregistré dans la base chiffrée comme le thème
  (`display.mode`, valeur `simple` ou `advanced`, rien d'autre). Il change ce que la fenêtre
  montre, jamais ce que Vestige vérifie, envoie, conserve, calcule ou exporte. Le changer ne
  fait aucune demande réseau (le registre réseau reste le même).
- Même style, mêmes couleurs, même mise en page. Avancé ne fait qu'**ajouter** des lignes,
  colonnes et panneaux ; il ne déplace ni ne modifie ce que Simple montre.
- Mes connexions garde son propre bouton **Avancé**. Il part du choix global ; l'utiliser ne
  change que cette page, tant qu'elle est ouverte (non enregistré).

## Ce que Simple ne cache jamais

Toujours montrés, dans les deux vues :

- avertissements, avis et confirmations (consentement, avis de la vérification des noms
  d'utilisateur, avis WebView2, « ceci quitte Vestige », « Supprimer toutes mes données »,
  avertissements d'exportation) ;
- « Approximatif, jamais une preuve », étiquettes « non vérifiée », bandeaux de vérification
  incomplète, erreurs et leur raison en langage clair (seul le code HTTP est Avancé) ;
- les points que chaque constat ajoute au score (règle ferme : le score est entièrement
  explicable) ;
- attributions et sources de données (XposedOrNot, Pwned Passwords, WhatsMyName, DB-IP,
  GeoNames) ;
- tout réglage **activé** qui change ce qui quitte l'ordinateur (par exemple « sites qui
  mettent le nom d'utilisateur dans le nom d'hôte ») : en Simple, une ligne d'état avec un lien
  vers Paramètres, même si l'interrupteur lui-même est dans Avancé.

## Page par page

| Page | Simple montre | Avancé ajoute |
|---|---|---|
| Tableau de bord | Jauge et niveau, résumé, expositions clés, « Pourquoi ce score » (chaque constat et ses points), vos 3 actions prioritaires, profil, attribution | Identifiants des constats (`breach/<id>`, `data/<kind>`…) et le mot « confiance » à côté de chacun (l'étiquette « non vérifiée » reste en Simple) ; version des pondérations ; dates exactes des fuites ; lien vers `docs/scoring.md` |
| Profils (noms d'utilisateur) | Vérifier un nom d'utilisateur, Vérifier mes noms d'utilisateur, profils trouvés et panneau de détails, nombre par résultat, chaque site avec son résultat et sa raison, avis et attribution | Code HTTP par site ; nom et date de la liste ; combien d'entrées Vestige écarte et pourquoi (brisées, POST, en-têtes, HTTP simple, anti-robots) ; le bouton « Détails techniques » est remplacé par le sélecteur global |
| Plan d'action | Étapes dans l'ordre, fiches avec chemins de menus, marques « réglé », sources | Clés des étapes ; dates `last_verified` et identifiants des fiches ; le constat d'origine de chaque étape |
| Historique | Tendance, liste des vérifications avec score et niveau, changements depuis la dernière fois | Version des pondérations, heure exacte, identifiants des fuites et noms des sites de chaque entrée |
| Mes connexions | « Est-ce normal ? », « Où vont-elles ? » (pays et exploitants, placées sur total), programmes avec étiquettes et notes, carte Wi-Fi (protection, chiffrement, signal) | Adresses, ports, protocole, numéros de processus, dossiers des programmes (`%USERPROFILE%`…), pays et exploitant par adresse (numéro ASN), ports en écoute, édition DB-IP, noms d'authentification et de chiffrement tels que Windows les donne |
| Générateur de mots de passe | Mot de passe, longueur, options, robustesse en mots, copie et ses notes de confidentialité | Entropie exacte en bits et la formule, taille de l'alphabet, liste des symboles |
| Bonnes pratiques | Sections, entrées, « Comment nous choisissons », avertissements de nettoyage, avis avant d'ouvrir un lien | Identifiant de licence, détails des audits, données de maintenance, toutes les URL sources, dates `last_verified` |
| Registre réseau | Chaque service contacté (hôte), quand, pourquoi, nombre de demandes, « session seulement », note WebView2 | Octets envoyés et reçus, code HTTP, liste d'autorisation complète et hôtes optionnels, note sur les tailles |
| Paramètres | Langue, thème, Simple/Avancé, mode hors ligne, export PDF, résumé de confidentialité, sources, Supprimer toutes mes données, À propos | Export JSON et lien vers le schéma, mode démo, interrupteur des sites avec nom d'utilisateur dans l'hôte (avec son avertissement), emplacement des clés et données, détails de police et de licence |
| Premier lancement, avis, erreurs | Inchangés | Rien |
| Rapport PDF, export JSON | Non touchés par le sélecteur | — |

## Construction (après approbation)

- Réglage `display.mode` chargé avec l'état de l'application ; un signal `DisplayMode` dans le
  contexte de l'interface.
- Un seul composant, `<AdvancedOnly>`, entoure tout ce qu'Avancé ajoute ; rien d'autre ne lit
  le mode. Le contenu Simple n'est jamais entouré.
- Le bouton de Mes connexions lit le signal global à l'ouverture, puis garde le sien.
- Aucune nouvelle dépendance, aucun `unsafe`, fr et en complets.

## Liste de tests

1. Unitaire : une valeur `display.mode` absente ou inconnue se lit comme Simple ; seules
   `simple` et `advanced` peuvent être enregistrées.
2. Test de parcours : choisir Avancé, redémarrer l'état, le choix est gardé ; « Supprimer
   toutes mes données » revient à Simple ; changer de vue ne crée aucune entrée au registre.
3. Test de garde : les identifiants de messages des avertissements, avis, attributions,
   « approximatif », « non vérifiée », erreurs et points n'apparaissent jamais dans un bloc
   `<AdvancedOnly>` (analyse du code source).
4. Test de garde : le mode n'est lu que par `<AdvancedOnly>` et le bouton de Mes connexions.
5. Aperçu navigateur, chaque page, deux langues, deux thèmes : en Simple, aucun élément Avancé
   n'est dans la page (pas seulement masqué) ; en Avancé, chaque ajout listé apparaît ; changer
   de vue garde la page, ses filtres et sa position.
6. Clavier et lecteur d'écran : groupe de deux boutons avec `aria-pressed`, atteignable par Tab,
   focus visible ; Narrateur lit « Simple, activé ».
7. Pseudo-langue à 1100 px et à la fenêtre la plus étroite : aucun débordement.
8. Mes connexions : le bouton de la page part du choix global, ne change que la page, et le
   sélecteur global est inchangé en quittant la page.
9. Liste native (propriétaire) : changer de vue dans la fenêtre native, fermer et rouvrir
   (gardé), PDF et JSON identiques dans les deux vues.
