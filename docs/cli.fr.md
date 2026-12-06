# Outil en ligne de commande de Vestige (`vestige`)

*[English version](cli.md)*

La même vérification que l’application, pour les scripts et le terminal. Il utilise **votre
propre profil** et les mêmes données chiffrées que l’application (même dossier, même entrée du
trousseau) : l’application et l’outil voient les mêmes résultats. Construit à partir de
`crates/cli` (`cargo build -p vestige-cli --release`); l’exécutable s’appelle `vestige`.

## Vos propres données seulement

- L’outil ne travaille que sur votre profil : au plus 10 adresses courriel et 10 noms
  d’utilisateur. Il est impossible de lui donner une liste d’autres personnes.
- Les adresses et les noms d’utilisateur sont lus sur l’**entrée standard**, jamais sur la
  ligne de commande, pour ne pas rester dans l’historique ni dans la liste des processus. Un
  mot de passe à vérifier est lu de la même façon (`--password-stdin`).
- Avant la première vérification, confirmez qu’il s’agit de vos données : `vestige consent`
  (ou acceptez dans l’application). Avant la première vérification des noms d’utilisateur,
  l’outil affiche le même avis que l’application (« chaque site verra une requête ») et demande
  `--accept-notice`.
- Fermez l’application avant d’utiliser l’outil : un seul des deux peut ouvrir les données à
  la fois (code 5).

## Commandes

| Commande | Ce qu’elle fait | Envoie quelque chose? |
|---|---|---|
| `vestige status` | Nombre d’entrées du profil, engagement, mode hors ligne, dernière vérification et score | Non |
| `vestige profile` | Vos adresses et noms d’utilisateur, numérotés et masqués | Non |
| `vestige profile add-email` | Ajoute l’adresse lue sur l’entrée standard | Non |
| `vestige profile add-username` | Ajoute le nom d’utilisateur lu sur l’entrée standard | Non |
| `vestige profile remove-email <n>` | Retire l’adresse numéro `n` (et sa recherche enregistrée) | Non |
| `vestige profile remove-username <n>` | Retire le nom d’utilisateur numéro `n` | Non |
| `vestige profile add-phone` | Ajoute le numéro de téléphone lu sur l’entrée standard (sans `+`, lu comme +1) | Non |
| `vestige profile remove-phone <n>` | Retire le numéro de téléphone `n` | Non |
| `vestige consent` | Affiche l’avertissement; tapez `oui` (ou `yes`) pour accepter | Non |
| `vestige check` | Vérifie votre exposition maintenant et affiche le rapport | Oui : les mêmes services que l’application |
| `vestige report` | Le dernier rapport | Non |
| `vestige plan` | Votre plan d’action, avec les étapes marquées réglées dans l’application | Non |
| `vestige connections` | Quels programmes sont connectés (instantané en direct, jamais enregistré) | Non |
| `vestige generate` | Un mot de passe aléatoire sur la sortie standard (jamais enregistré, pas de presse-papiers) | Non |
| `vestige help`, `--help`, `-h` | Aide | Non |
| `vestige --version`, `-V` | Version | Non |

## Options

| Option | Pour | Effet |
|---|---|---|
| `--lang fr\|en` | toutes | Langue. Par défaut : celle de l’application, sinon l’anglais |
| `--quiet` | toutes | Ni progression ni résumé des requêtes sur la sortie d’erreur |
| `--full` | `check`, `report`, `profile`, `connections` | Adresses, noms d’utilisateur et adresses de profil en entier (et, pour les connexions, dossiers et adresses réseau). Affiche un avertissement dans la sortie **et** sur la sortie d’erreur |
| `--json` | `check`, `report`, `connections` | Sortie JSON |
| `--output <fichier>` | `check`, `report`, `connections` | Écrire dans un fichier. Un fichier existant n’est jamais remplacé sans `--force` |
| `--fail-on low\|medium\|high` | `check`, `report` | Code 3 si le score atteint ce niveau ou plus |
| `--offline` | `check` | Aucune recherche : résultats enregistrés seulement (code 4) |
| `--password-stdin` | `check` | Vérifier aussi un mot de passe (première ligne de l’entrée standard). Seuls les 5 premiers caractères de son SHA-1 quittent l’ordinateur |
| `--usernames`, `--accept-notice` | `check` | Vérifier aussi vos noms d’utilisateur sur des sites Web publics |
| `--length <8-128>`, `--no-upper`, `--no-digits`, `--no-symbols`, `--avoid-look-alikes` | `generate` | Options du mot de passe |

## Codes de sortie

| Code | Signification |
|---|---|
| 0 | Terminé |
| 1 | Erreur inattendue |
| 2 | Ligne de commande ou valeur non valide (par exemple une adresse non valide, ou un fichier existant sans `--force`) |
| 3 | `--fail-on` : le score atteint ce niveau ou plus |
| 4 | Incomplet : certaines recherches n’ont pas pu se faire (hors ligne, limite atteinte, service en panne), ou rien n’a encore été vérifié. Jamais présenté comme propre |
| 5 | Données non disponibles (application ouverte, clé manquante) ou engagement requis (`consent`, `--accept-notice`) |

Si 3 et 4 s’appliquent tous les deux, l’outil quitte avec 3.

## Sortie

- **Masquée par défaut** : adresses sous la forme `Courriel 1 (j•••@e•••.com)`, noms
  d’utilisateur sous la forme `z•••`, aucune adresse de profil. Les messages d’erreur ne
  répètent jamais ce que vous avez tapé.
- **Rapport texte** : le même contenu que le rapport PDF de l’application (score, résumé, points
  de chaque constat, ce qui a été vérifié, plan d’action, sources de données).
- **`report --json`** : exactement l’exportation JSON de l’application (`vestige-export` v1),
  décrite dans [export-format.md](export-format.md), schéma dans
  `schema/vestige-export-v1.schema.json`.
- **`connections --json`** : `{"format": "vestige-connections", "version": 1, "full_details":
  …, "report": …}`, où `report` est l’onglet Connexions de Mon ordinateur dans l’application. Sans `--full`, les
  adresses réseau, ports, numéros de processus et dossiers de chaque programme restent vides.
- **La sortie d’erreur** reçoit les lignes de progression et, après une vérification, un résumé
  des requêtes envoyées (hôte et but, comme la page Demandes envoyées de l’application). `--quiet` les
  désactive.

## Exemples

```text
vestige consent
echo "vous@example.com" | vestige profile add-email
vestige check --fail-on high            # code 3 si le score est élevé
vestige report --json --output rapport.json
printf '%s\n' "$MOT_DE_PASSE" | vestige check --password-stdin --quiet
vestige generate --length 32 --avoid-look-alikes
```

## Où sont les données

Comme pour l’application : le dossier de l’application installée pour une version de
production de l’outil, le dossier de développement pour une version de développement, et un
dossier jetable (vidé à chaque lancement, clés en mémoire seulement) quand `VESTIGE_DATA_DIR`
en nomme un. `VESTIGE_LOG=debug|info|warn` active les journaux sur la sortie d’erreur; ils ne
contiennent jamais de données personnelles.

Sous Linux, la clé de la base de données est gardée dans le Secret Service du bureau (GNOME
Keyring, KWallet), comme le Gestionnaire d’identification sous Windows. Si aucun service de
trousseau ne tourne dans votre session, toutes les commandes qui ouvrent les données
(`status`, `profile`, `consent`, `check`, `report`, `plan`) s’arrêtent avec le code 5 et disent
pourquoi; Vestige ne se rabat jamais sur un fichier de clé. `generate`, `connections`, `help` et
`--version` fonctionnent sans lui.
