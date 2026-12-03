<p align="center"><img src="app/ui/images/vestige-mark.png" width="128" height="128" alt="Logo de Vestige"></p>

# Vestige

*[English version](README.md)*

Vestige est une application de bureau libre et gratuite qui vérifie **votre propre** exposition
en ligne et vous donne un plan clair pour la réduire. Aucun compte, aucune télémétrie, tout est
conservé sur votre ordinateur, chiffré. Français (Canada) et anglais (Canada).

**État :** en développement, pas encore publiée. Windows d’abord; la version Linux est en cours.

## Ce qu’elle fait

- **Vérification des fuites** pour vos adresses courriel (XposedOrNot) et vérification
  facultative d’un mot de passe (Pwned Passwords : seule une partie de 5 caractères d’une
  empreinte brouillée quitte votre ordinateur).
- **Vérification des noms d’utilisateur** avec la liste publique de sites WhatsMyName : chaque
  site indique trouvé, introuvable, erreur ou ignoré, avec une raison claire. Approximatif,
  jamais une preuve.
- **Score de risque de 0 à 100** où chaque constat indique les points qu’il ajoute, et un **plan
  d’action** avec des guides officiels, étape par étape.
- **Mes connexions** : quels programmes de cet ordinateur parlent à quels serveurs, avec le pays
  et l’opérateur de réseau d’après une base de données hors ligne. Les programmes sont indiqués
  comme Connus, Pas encore sur la liste de Vestige, ou À examiner (seulement pour une vraie
  anomalie), d’après une liste modifiable de programmes répandus avec des sources officielles.
  Un instantané, jamais enregistré.
- **Commencez ici**, une liste de départ pour les nouveaux utilisateurs, et un compteur dans la
  barre du haut des demandes envoyées par Vestige pendant la session.
- **Générateur de mots de passe**, **bonnes pratiques** (outils fiables et sources canadiennes
  officielles) et une page **Demandes envoyées** avec chaque demande envoyée par Vestige.
- **Vues Simple et Avancée** : un langage clair par défaut, les détails techniques sur demande.

Vestige sert uniquement à se vérifier soi-même. Elle ne sert pas à chercher d’autres personnes.

## Confidentialité

- Rien ne quitte votre ordinateur avant que vous appuyiez sur un bouton qui lance une
  vérification, et jamais en mode hors ligne. Chaque demande figure dans la page Demandes envoyées.
- Ce qui part, vers qui, et ce que chaque service peut apprendre :
  [docs/threat-model.md](docs/threat-model.md) et [docs/egress.md](docs/egress.md) (en anglais).
  Résumé : [PRIVACY.md](PRIVACY.md).
- Les données locales sont dans une base chiffrée par SQLCipher; sa clé est dans le trousseau du
  système d’exploitation. « Supprimer toutes mes données » efface les deux.
- Les connexions sortantes mesurées de chaque version sont consignées dans le modèle de menaces.
  Sous Windows, la fenêtre utilise Microsoft Edge WebView2, qui a ses propres connexions; elles
  y sont mesurées et documentées.
- 100 % Rust (moteur, interface, outils de construction). Du code `unsafe` existe seulement dans
  `app/webview2` (quatre petits appels commentés que Tauri n’expose pas).

## Construire

Demande la chaîne d’outils Rust fixée dans `rust-toolchain.toml`, ainsi que Trunk, la CLI Tauri
et `wasm-bindgen-cli` (versions dans `docs/development.md`).

```text
cargo xtask ci          # fmt, clippy, tous les tests
cargo tauri dev         # lancer l’application (dossier de données de développement)
cargo xtask release     # version sans traces de la machine de construction
```

## Outil en ligne de commande

`vestige` (crate `crates/cli`) fait la même vérification de votre propre profil dans un
terminal ou un script : sortie masquée par défaut, rapports JSON au format d’exportation de
l’application, codes de sortie pour les scripts (`--fail-on high` quitte avec 3), en français
et en anglais. Les adresses, noms d’utilisateur et mots de passe sont lus sur l’entrée
standard, jamais sur la ligne de commande. Voir [docs/cli.fr.md](docs/cli.fr.md).

```text
vestige consent
echo "vous@example.com" | vestige profile add-email
vestige check --fail-on high
vestige report --json --output rapport.json
```

## Pour en savoir plus

[PRINCIPLES.fr.md](PRINCIPLES.fr.md) (les promesses de Vestige), [CONTRIBUTING.fr.md](CONTRIBUTING.fr.md)
(comment aider), [GLOSSARY.fr.md](GLOSSARY.fr.md) (les mots, en langage simple),
[docs/development.md](docs/development.md#démarrage-rapide) (démarrage rapide pour les
développeurs).

## Licence et mentions

Créé par infamous404. Code sous [licence Apache 2.0](LICENSE); voir [NOTICE](NOTICE) et
[THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).

- Données de fuites : [XposedOrNot](https://xposedornot.com). Ses conditions exigent une mention
  de la source et une licence de XposedOrNot pour toute utilisation commerciale de ses données
  (la licence du code n’y change rien). Le fournisseur peut être remplacé (`docs/providers.md`).
- Liste de sites : [WhatsMyName](https://github.com/WebBreacher/WhatsMyName) de Micah Hoffman et
  ses contributeurs, CC BY-SA 4.0, incluse sans modification dans sa propre caisse.
- Pays et propriétaires de réseau : IP Geolocation by [DB-IP](https://db-ip.com), CC BY 4.0,
  inclus sans modification; une partie des données de DB-IP provient de
  [GeoNames](https://www.geonames.org), CC BY 3.0.
- Police : Inter, de The Inter Project Authors, SIL Open Font License 1.1.

Sources de données : [DATA_SOURCES.md](DATA_SOURCES.md). Signaler un problème de sécurité :
[SECURITY.md](SECURITY.md).
