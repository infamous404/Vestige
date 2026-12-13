<p align="center"><img src="app/ui/images/vestige-mark.png" width="128" height="128" alt="Logo de Vestige"></p>

# Vestige

<p align="center">
  <a href="https://github.com/infamous404/Vestige/releases/latest/download/Vestige-Setup-x64.exe"><img src="docs/images/download-windows.svg" height="56" alt="Télécharger pour Windows (.exe)"></a>
  &nbsp;
  <a href="https://github.com/infamous404/Vestige/releases/latest/download/vestige_amd64.deb"><img src="docs/images/download-linux-deb.svg" height="56" alt="Télécharger pour Linux (.deb, recommandé pour Ubuntu et Debian)"></a>
</p>
<p align="center">
  Windows 10 et 11 · Le .deb est recommandé pour Ubuntu et Debian.<br>
  Autres Linux : <a href="https://github.com/infamous404/Vestige/releases/latest/download/Vestige-x86_64.AppImage">AppImage</a> (sous Ubuntu 24.04 et plus
  récent, il faut <code>libfuse2t64</code>). Comment installer : <a href="#téléchargement">plus bas</a>.
</p>

*[English version](README.md)*

Vestige est une application de bureau libre et gratuite qui vérifie **votre propre** exposition
en ligne et vous donne un plan clair pour la réduire. Aucun compte, aucune télémétrie, tout est
conservé sur votre ordinateur, chiffré. Windows et Linux; français (Canada) et anglais (Canada).

**État :** la version 1.0.0, la première, est sortie.

Vestige sert uniquement à se vérifier soi-même. Elle ne sert pas à chercher d’autres personnes.

## Téléchargement

Un fichier par système, toujours la dernière version, sur la
**[page des versions](https://github.com/infamous404/Vestige/releases/latest)** de ce dépôt.
Téléchargez uniquement à partir de là.

### Windows 10 et 11 (64 bits)

1. Téléchargez **[Vestige-Setup-x64.exe](https://github.com/infamous404/Vestige/releases/latest/download/Vestige-Setup-x64.exe)**.
2. Ouvrez-le. Windows peut afficher « Windows a protégé votre ordinateur » : cliquez sur
   **Informations complémentaires**, puis sur **Exécuter quand même** (pourquoi :
   [Windows SmartScreen](#windows-smartscreen) plus bas).
3. Cliquez sur **Installer**. À la fin, **Lancer Vestige** est coché : cliquez sur **Fermer**
   et Vestige s’ouvre.

Il s’installe pour votre compte seulement (sans droits d’administrateur), dans
`%LOCALAPPDATA%\Vestige`.

### Linux : Ubuntu et Debian (recommandé)

1. Téléchargez **[vestige_amd64.deb](https://github.com/infamous404/Vestige/releases/latest/download/vestige_amd64.deb)**.
2. Dans un terminal, dans le dossier du téléchargement : `sudo apt install ./vestige_amd64.deb`
3. Ouvrez **Vestige** depuis le menu des applications.

### Linux : autres distributions (AppImage)

1. Téléchargez **[Vestige-x86_64.AppImage](https://github.com/infamous404/Vestige/releases/latest/download/Vestige-x86_64.AppImage)**.
2. Rendez-le exécutable : `chmod +x Vestige-x86_64.AppImage`. Sous Ubuntu 24.04 et plus
   récent, faites d’abord `sudo apt install libfuse2t64` (Ubuntu plus ancien : `libfuse2`).
3. Lancez-le : `./Vestige-x86_64.AppImage`

Sous Linux, Vestige a besoin d’un trousseau en marche (GNOME Keyring ou KWallet) pour garder
sa clé de chiffrement; sans trousseau, elle refuse de s’ouvrir et dit pourquoi. Les paquets
Linux sont construits et testés automatiquement sous Ubuntu, et l’application a été testée
sous Ubuntu 24.04 pendant le développement. Si quelque chose ne fonctionne pas sur votre
distribution, veuillez ouvrir une issue sur GitHub.

### Vérifier le téléchargement (recommandé)

La version contient un fichier `SHA256SUMS.txt` avec une empreinte par fichier. Comparez la
vôtre avant d’installer.

Windows (PowerShell, dans le dossier du téléchargement) :

```powershell
(Get-FileHash .\Vestige-Setup-x64.exe -Algorithm SHA256).Hash.ToLower()
```

Le résultat doit être identique à la ligne de ce fichier dans `SHA256SUMS.txt`.

Linux (dans le dossier qui contient le téléchargement et `SHA256SUMS.txt`) :

```text
sha256sum --check --ignore-missing SHA256SUMS.txt
```

La commande doit afficher `OK` pour votre fichier. Avec l’outil en ligne de commande de GitHub,
vous pouvez aussi vérifier que GitHub a construit le fichier à partir de ce dépôt :
`gh attestation verify <fichier> --repo infamous404/Vestige`.

### Windows SmartScreen

Le programme d’installation **n’est pas encore signé** (une signature par un programme gratuit
pour les logiciels libres est prévue quand le dépôt sera public). Pour cette raison, Windows
affiche en général une fenêtre bleue, **« Windows a protégé votre ordinateur »**, avec
**Éditeur inconnu**. Pour continuer en sécurité :

1. Vérifiez l’empreinte comme ci-dessus. Si elle ne correspond pas, supprimez le fichier sans
   le lancer.
2. Cliquez sur **Informations complémentaires**. L’application doit être le programme
   d’installation de Vestige, et l’éditeur **Éditeur inconnu**.
3. Cliquez sur **Exécuter quand même**.

Votre navigateur peut aussi dire que le fichier est rarement téléchargé; gardez-le seulement si
l’empreinte correspond. Ne désactivez jamais SmartScreen pour cela.

### Désinstaller

D’abord, dans Vestige, utilisez **Paramètres → Supprimer toutes mes données** : cela enlève la
base de données et les clés dans le trousseau du système. Ensuite, enlevez le programme :
Windows **Paramètres → Applications → Applications installées → Vestige → Désinstaller**;
Debian ou Ubuntu `sudo apt remove vestige`; AppImage : supprimez le fichier.

## Ce qu’elle fait

- **Accueil : vos informations et une seule vérification.** Ajoutez vos adresses courriel,
  noms d’utilisateur et numéros de téléphone. **Vérifier** cherche les fuites de vos adresses
  (XposedOrNot), cherche des profils publics à vos noms d’utilisateur dans la liste de sites
  WhatsMyName (après un avis unique : chaque site voit la demande), et lit ce que votre numéro
  révèle, entièrement hors ligne. Résultats : un **score de risque de 0 à 100** où chaque
  constat indique ses points, un court résumé et une prochaine étape. Les résultats des noms
  d’utilisateur sont approximatifs, jamais une preuve.
- **Mon plan :** des étapes tirées uniquement de ce qui a été trouvé, avec les pages d’aide
  officielles.
- **Historique :** un historique réduit (score, niveau, date, noms des fuites et des sites).
- **Mon ordinateur** (rien n’est lu avant votre clic) :
  - **Connexions :** quels programmes parlent à quels serveurs, avec le pays et l’opérateur de
    réseau d’après une base hors ligne (approximatif, jamais une preuve). Les programmes sont
    Connus, Pas encore sur la liste de Vestige, ou À examiner (seulement pour une vraie
    anomalie).
  - **Wi-Fi :** protection, chiffrement et signal. Jamais le nom du réseau ni votre position.
  - **Trafic :** après **Commencer à regarder**, quels programmes utilisent Internet, combien et
    vers où, jusqu’à l’arrêt (60 minutes au plus). Windows montre l’activité (les connexions);
    Linux compte les octets par programme (pas encore confirmé sur un vrai ordinateur Linux).
    Facultatif, désactivé par défaut : un résumé par jour gardé de 7 à 90 jours.
  - **Pare-feu :** l’état et les règles du pare-feu en mots simples, en lecture seule.
  - **Mode expert (facultatif) :** avec Npcap (Windows) ou libpcap (Linux) que **vous** avez
    installé, Trafic peut aussi lire les en-têtes des paquets : les données par programme sous
    Windows et le nom des serveurs d’après les réponses DNS. En-têtes seulement, en mémoire
    seulement, rien d’enregistré ni d’envoyé. Il faut en général des droits d’administrateur,
    que Vestige ne demande jamais. Pas encore essayé avec un vrai Npcap.
- **Mot de passe :** des mots de passe aléatoires, et **Mon mot de passe est-il sûr?** (Pwned
  Passwords : seuls 5 caractères d’une empreinte brouillée quittent votre ordinateur).
- **Nettoyer un fichier :** montre ce que les photos, vidéos et documents révèlent (lieu, dates,
  appareil, noms, miniatures cachées, commentaires) et écrit une copie propre à côté. JPEG,
  PNG, WebP, HEIC, MP4, MOV, PDF, Word, Excel, PowerPoint et OpenDocument. Rien n’est envoyé.
- **Apprendre :** des outils libres fiables et des solutions de rechange, de bonnes habitudes,
  et des sources officielles sur vos droits dans plusieurs régions.
- **Demandes envoyées :** chaque demande envoyée par Vestige pendant la session, et un compteur
  dans la barre du haut.
- **Paramètres :** vue Simple ou Avancée, texte plus grand, thème clair ou sombre, mode hors
  ligne, mode démo (données inventées), export PDF et JSON, et **Supprimer toutes mes données**.

## Confidentialité

- Rien ne quitte votre ordinateur avant que vous appuyiez sur un bouton qui lance une
  vérification, et jamais en mode hors ligne. Les serveurs hors d’une liste fixe sont refusés
  dans le code. Chaque demande figure dans la page Demandes envoyées. Détails :
  [PRIVACY.md](PRIVACY.md) (en anglais).
- Ce qui part, vers qui, et ce que chaque service peut apprendre, avec des mesures :
  [docs/threat-model.md](docs/threat-model.md) et [docs/egress.md](docs/egress.md) (en anglais).
- Les données locales sont dans une base chiffrée par SQLCipher; sa clé est dans le trousseau
  du système.
- Les connexions sortantes de chaque version sont mesurées : le processus de Vestige n’en ouvre
  aucune avant que vous lanciez une vérification. Sous Windows, la fenêtre utilise Microsoft
  Edge WebView2, dont les propres processus ouvrent parfois une connexion vers Microsoft
  (mesuré et expliqué dans le modèle de menace).
- 100 % Rust. Du code `unsafe` seulement dans `app/webview2/src/lib.rs` (des appels WebView2
  que Tauri n’offre pas) et `crates/capture/src/pcap.rs` (les appels à votre propre Npcap ou
  libpcap en mode expert), chaque bloc petit et commenté; un test échoue s’il apparaît
  ailleurs.

## Outil en ligne de commande

`vestige` (crate `crates/cli`) fait la même vérification de votre propre profil dans un
terminal ou un script : sortie masquée par défaut, rapports JSON au format d’export de
l’application, codes de sortie pour les scripts (`--fail-on high` sort avec 3), français et
anglais. Les adresses, noms d’utilisateur et mots de passe sont lus sur l’entrée standard,
jamais sur la ligne de commande. Voir [docs/cli.fr.md](docs/cli.fr.md).

```text
vestige --lang fr consent
echo "vous@example.com" | vestige profile add-email
vestige check --fail-on high
vestige report --json --output rapport.json
```

## Compiler à partir des sources

Il faut la chaîne d’outils Rust fixée dans `rust-toolchain.toml`, plus Trunk, la CLI de Tauri
et `wasm-bindgen-cli` (versions dans [docs/development.md](docs/development.md)).

```text
cargo xtask ci          # fmt, clippy, tous les tests
cargo tauri dev         # lancer l’application (dossier de développement)
cargo xtask release     # version sans trace de l’ordinateur de compilation
```

## Pour aller plus loin

[PRINCIPLES.fr.md](PRINCIPLES.fr.md) (ce que Vestige promet), [CONTRIBUTING.fr.md](CONTRIBUTING.fr.md)
(comment aider), [GLOSSARY.fr.md](GLOSSARY.fr.md) (les mots, en langage clair),
[CHANGELOG.md](CHANGELOG.md), [SECURITY.md](SECURITY.md) (signaler un problème).

## Licence et mentions

Créée par infamous404. Code sous [licence Apache 2.0](LICENSE); voir [NOTICE](NOTICE) et
[THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).

- Données de fuites : [XposedOrNot](https://xposedornot.com). Ses conditions exigent une mention
  de la source et une licence de XposedOrNot pour un usage commercial de ses données (la
  licence du code n’y change rien). Le fournisseur peut être remplacé (`docs/providers.md`).
- Liste de sites : [WhatsMyName](https://github.com/WebBreacher/WhatsMyName) de Micah Hoffman et
  ses contributeurs, CC BY-SA 4.0, incluse sans modification dans sa propre crate.
- Pays et propriétaires de réseaux : IP Geolocation by [DB-IP](https://db-ip.com), CC BY 4.0,
  inclus sans modification; une partie des données de DB-IP vient de
  [GeoNames](https://www.geonames.org), CC BY 3.0.
- Données téléphoniques : [libphonenumber](https://github.com/google/libphonenumber) de The
  Libphonenumber Authors, Apache-2.0, incluses sans modification.
- Police : Inter de The Inter Project Authors, SIL Open Font License 1.1.

Sources de données : [DATA_SOURCES.md](DATA_SOURCES.md) (en anglais).
