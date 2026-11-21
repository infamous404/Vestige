# Glossaire

*[English version](GLOSSARY.md)*

Les mots qu’utilise Vestige, en langage simple.

| Mot | Ce qu’il veut dire |
|---|---|
| **Authentification à deux facteurs** (2FA, vérification en deux étapes) | Se connecter avec son mot de passe et une deuxième preuve, comme un code d’une application. Un mot de passe volé ne suffit alors plus. |
| **Adresse IP** | Le numéro qui identifie votre connexion Internet. Chaque site que vous contactez le voit. Un RPV (VPN) ou Tor le cache. |
| **Avancé / Simple** | La quantité de détails affichés. Simple : peu de mots et une prochaine étape. Avancé : tout. Cela ne change jamais ce que Vestige vérifie ou envoie. |
| **Chiffrement** | Transformer une information en code illisible que seule une personne ayant la bonne clé peut remettre en clair. Vestige chiffre tout ce qu’il enregistre sur votre ordinateur. |
| **Code source ouvert** (logiciel libre) | Le code du programme est public : tout le monde peut le lire, le vérifier et l’améliorer. Vestige est libre, sous licence Apache-2.0. |
| **Constat** | Une chose trouvée par Vestige, comme votre adresse dans une fuite ou un profil public sous votre nom d’utilisateur. Chaque constat ajoute des points à votre score. |
| **Dossier jetable** | Un dossier de données temporaire pour les tests et les démonstrations, pour que vos vraies données ne soient jamais touchées. |
| **Empreinte** (hachage) | Une courte empreinte calculée à partir d’une donnée. La même donnée donne toujours la même empreinte, mais l’empreinte ne permet pas de retrouver la donnée. |
| **Exposition** | La part de vos renseignements personnels qu’on peut trouver ou qui a fuité : dans des fuites, des profils publics, des mots de passe réutilisés. |
| **Fuite de données** | Quand une entreprise perd le contrôle des renseignements qu’elle garde sur ses utilisateurs, et qu’ils se retrouvent là où ils ne devraient pas être. |
| **Fuite non vérifiée** | Une fuite que le service de recherche n’a pas pu confirmer. Vestige l’affiche, avec une étiquette, et la compte pour la moitié des points. |
| **Gestionnaire de mots de passe** | Un programme qui crée et retient un mot de passe fort différent pour chaque site, pour que vous n’en reteniez qu’un. |
| **Hameçonnage** | Un faux message ou un faux site qui se fait passer pour quelqu’un de confiance, pour obtenir votre mot de passe ou votre argent. |
| **Journal réseau** | La page de Vestige qui liste chaque requête envoyée : quand, vers quel service, pourquoi et combien de données. Rien de personnel n’y figure. |
| **k-anonymat** | La façon dont Vestige vérifie un mot de passe sans l’envoyer : il n’envoie que les 5 premiers caractères de l’empreinte du mot de passe, partagés par beaucoup d’autres mots de passe, et compare le reste sur votre ordinateur. |
| **Liste d’autorisation** | La courte liste des adresses Internet que Vestige a le droit de contacter. Tout le reste est refusé avant d’être envoyé. |
| **Masqué** | Partiellement caché : `j•••@e•••.com` au lieu de l’adresse complète, pour qu’un écran, un journal ou une exportation ne la montre pas. |
| **Mode hors ligne** | Un réglage qui bloque toutes les recherches. Vestige ne montre alors que ce qu’il a enregistré avant. |
| **Presse-papiers** | L’endroit où votre ordinateur garde ce que vous avez copié, jusqu’à ce que vous le colliez. Vestige le vide 30 secondes après la copie d’un mot de passe créé, s’il contient encore ce mot de passe. |
| **Profil public** | Une page à votre sujet sur un site Web, visible par tout le monde sans connexion. |
| **RPV** (VPN) | Un service qui fait passer votre trafic Internet par ses propres serveurs et cache votre adresse IP aux sites visités. Vous devez alors faire confiance au RPV. |
| **Score de risque** | Un nombre de 0 à 100 qui résume votre exposition. Vestige montre combien de points ajoute chaque constat. |
| **Télémétrie** | Des renseignements qu’un programme envoie sur la façon dont vous l’utilisez. Vestige n’en envoie aucun. |
| **Tor** | Un réseau gratuit qui cache votre adresse IP en faisant passer votre trafic par les ordinateurs de plusieurs bénévoles. |
| **Trousseau** | L’endroit sûr où votre système garde les secrets : le Gestionnaire d’identification sous Windows, le Secret Service (GNOME Keyring ou KWallet) sous Linux. Vestige y garde la clé de vos données, jamais dans un fichier. |
| **WebView2** | Le composant de Microsoft que Vestige utilise sous Windows pour afficher sa fenêtre. Il établit au moins une connexion vers Microsoft que Vestige ne peut pas désactiver (décrit dans le modèle de menace). |
