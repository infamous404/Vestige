# Contribuer à Vestige

*[English version](CONTRIBUTING.md)*

Merci de votre aide. Vestige est un outil de confidentialité : quelques règles comptent plus
que d’habitude. Lisez d’abord [PRINCIPLES.fr.md](PRINCIPLES.fr.md); cette page en est la partie
pratique.

## Avant de commencer

- **Les problèmes de sécurité** passent par [SECURITY.md](SECURITY.md), jamais par un ticket
  public.
- **Demandez d’abord** (ouvrez un ticket ou une discussion) avant d’ajouter une dépendance, un
  hôte réseau, un bloc `unsafe`, un autre langage que Rust ou un grand changement. Ce sont des
  décisions de la personne responsable du projet; une demande de fusion qui en ajoute un sans
  avoir demandé ne sera pas fusionnée telle quelle.
- Vestige est un outil d’**autovérification**. Les fonctions qui cherchent d’autres personnes,
  ou beaucoup de personnes à la fois, sont hors du projet.

## Installer et vérifier

Suivez le démarrage rapide en haut de [docs/development.md](docs/development.md) (Windows et
Linux, versions exactes). Avant chaque demande de fusion :

```text
cargo xtask ci                  # fmt, clippy -D warnings, tous les tests
cargo xtask privacy-scan        # rien de personnel dans vos fichiers
cargo deny check                # licences et avis de sécurité
```

Activez une fois par copie du dépôt la vérification de confidentialité avant l’envoi :
`git config core.hooksPath .githooks`.

## Règles pour un changement

- **Rust seulement**, du CSS simple pour la mise en forme. Ni Node, ni npm, ni étape de
  compilation JavaScript.
- **Seulement des données fictives** dans les tests, les données d’essai, les exemples et les
  captures d’écran : `example.com`, `example.org`, `.test`, des noms et des noms d’utilisateur
  manifestement inventés. Jamais une vraie adresse, un vrai résultat ou une vraie clé.
- **Rien sur vous ni sur votre ordinateur** : aucun nom d’utilisateur ou d’ordinateur, chemin
  personnel, adresse IP ou nom de réseau dans un fichier, un commit ou une version compilée.
  Faites vos commits avec votre adresse « noreply » de GitHub.
- **Les deux langues** : chaque texte visible existe dans
  `crates/i18n/locales/en-CA/main.ftl` et `fr-CA/main.ftl`. Le français utilise les guillemets
  « », l’apostrophe ’ et une espace insécable avant `:`; les tests vérifient les clés
  manquantes, les clés inutilisées et les mots à éviter.
- **Les deux systèmes** : tout ce qui touche au système d’exploitation marche sous Windows et
  Linux, derrière une seule interface par plateforme (`cfg`), pas des vérifications dispersées.
- **N’affirmer que ce qui est mesuré** : la documentation dit ce qui a été testé, et ce qui ne
  l’a pas été.
- **Tests** : toute nouvelle logique vient avec ses tests. Le code réseau est testé contre un
  serveur fictif local, jamais contre les vrais services.

## Modifier les fichiers de données (sans code)

- Bonnes pratiques : `crates/practices/best-practices.yaml`, guide dans
  [docs/best-practices-editing.md](docs/best-practices-editing.md), vérification avec
  `cargo xtask check-practices`.
- Programmes connus (Mes connexions) : `crates/connections/known-programs.yaml`, guide dans
  [docs/known-programs-editing.md](docs/known-programs-editing.md).
- Fiches de correction : `crates/remediation/guides/*.yaml`, guide dans
  [docs/remediation.md](docs/remediation.md). Les chemins sont copiés des pages d’aide
  officielles; une étape en français n’est marquée vérifiée qu’avec une page officielle en
  français comme source.

## Licence

Vestige est sous licence Apache-2.0. En contribuant, vous acceptez que votre contribution soit
sous les mêmes conditions (Apache-2.0, article 5). Les crates de données gardent leur propre
licence (voir [NOTICE](NOTICE)).
