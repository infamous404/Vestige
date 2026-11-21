## Vestige — français (Canada)
## Chaque message doit aussi exister dans en-CA/main.ftl (vérifié par les tests).
## Typographie québécoise : espace insécable avant le deux-points seulement.

## Fragments communs

date-unknown = date inconnue
list-and-more = { $items } et { $count ->
        [one] { $count } autre
       *[other] { $count } autres
    }

## Niveaux de risque

level-low = Faible
level-medium = Moyen
level-high = Élevé

## Facteurs du score

factor-exposed-data = Types de données exposées
factor-exposed-password = Mot de passe exposé
factor-recency = Fuites récentes
factor-breach-count = Nombre de fuites
factor-public-profiles = Profils publics

factor-exposed-data-help = Les types de renseignements personnels trouvés dans des fuites. Les mots de passe, les données financières et les pièces d’identité pèsent le plus.
factor-exposed-password-help = Si un mot de passe que vous avez vérifié figure dans des listes de fuites connues. Seule une infime partie d’une empreinte brouillée de ce mot de passe quitte votre ordinateur, jamais le mot de passe.
factor-recency-help = Les fuites récentes comptent davantage : leurs données sont plus fraîches et plus utiles aux fraudeurs.
factor-breach-count-help = Chaque fuite où figure votre courriel ajoute des points, et chaque fuite supplémentaire un peu moins. Les listes de fuites circulent chez les fraudeurs pendant des années.
factor-public-profiles-help = Les profils publics qui correspondent à vos noms d’utilisateur, dès que la vérification des noms d’utilisateur sera offerte.

note-factor-capped = Compté jusqu’au maximum de { $cap } points pour ce facteur.
note-total-capped = Le score est plafonné à 100.

## Fuites non vérifiées (toujours affichées, comptées pour moitié)

breach-unverified = { $name } (non vérifiée)
note-unverified-breach = Cette fuite n’est pas vérifiée : elle compte pour la moitié des points.
note-unverified-only = Ce constat ne provient que de fuites non vérifiées : il compte pour la moitié des points.

## Raisons : types de données exposées

reason-data-passwords =
    Des mots de passe, indices ou réponses de sécurité associés à votre courriel ont été exposés dans { $count ->
        [one] une fuite
       *[other] { $count } fuites
    } ({ $breaches }). Les fraudeurs essaient les mots de passe fuités sur d’autres sites.
reason-data-financial =
    Des renseignements de paiement ou bancaires ont été exposés dans { $count ->
        [one] une fuite
       *[other] { $count } fuites
    } ({ $breaches }). Ils peuvent servir à la fraude.
reason-data-government-id =
    Un numéro d’identification gouvernemental (NAS, passeport ou permis de conduire, par exemple) a été exposé dans { $count ->
        [one] une fuite
       *[other] { $count } fuites
    } ({ $breaches }). C’est un élément clé du vol d’identité.
reason-data-sensitive =
    Des renseignements personnels sensibles (santé ou messages privés, par exemple) ont été exposés dans { $count ->
        [one] une fuite
       *[other] { $count } fuites
    } ({ $breaches }). Ils peuvent servir au chantage ou à des arnaques ciblées.
reason-data-phone =
    Votre numéro de téléphone a été exposé dans { $count ->
        [one] une fuite
       *[other] { $count } fuites
    } ({ $breaches }). Attendez-vous à des appels et à des textos frauduleux.
reason-data-address =
    Votre adresse postale a été exposée dans { $count ->
        [one] une fuite
       *[other] { $count } fuites
    } ({ $breaches }). Elle rend les arnaques plus crédibles et facilite la fraude postale.
reason-data-birth-date =
    Votre date de naissance a été exposée dans { $count ->
        [one] une fuite
       *[other] { $count } fuites
    } ({ $breaches }). Elle sert souvent à confirmer l’identité.
reason-data-name =
    Votre nom a été exposé dans { $count ->
        [one] une fuite
       *[other] { $count } fuites
    } ({ $breaches }). Il rend les courriels d’hameçonnage plus personnels et crédibles.
reason-data-username =
    Un de vos noms d’utilisateur a été exposé dans { $count ->
        [one] une fuite
       *[other] { $count } fuites
    } ({ $breaches }). Il peut relier vos comptes d’un site à l’autre.
reason-data-location =
    Votre adresse Internet ou votre localisation a été exposée dans { $count ->
        [one] une fuite
       *[other] { $count } fuites
    } ({ $breaches }). Elle révèle approximativement où vous êtes.

## Raisons : vérification du mot de passe (Pwned Passwords)

reason-password-exposed =
    Un mot de passe que vous avez vérifié apparaît { $count ->
        [one] une fois
       *[other] { $countText } fois
    } dans des listes de fuites connues. Cessez de l’utiliser partout.
reason-password-common =
    Un mot de passe que vous avez vérifié apparaît { $countText } fois dans des listes de fuites connues : c’est l’un des premiers que les fraudeurs essaient. Cessez de l’utiliser partout.

## Raisons : âge et nombre de fuites

reason-recent-under-1-year = La fuite { $breach } ({ $date }) date de moins d’un an. Les données récentes sont les plus utiles aux fraudeurs.
reason-recent-1-to-2-years = La fuite { $breach } ({ $date }) date d’un à deux ans. Les données sont encore assez récentes pour être exploitées.
reason-recent-2-to-4-years = La fuite { $breach } ({ $date }) date de deux à quatre ans. Une partie des données peut encore être exacte.
reason-recent-4-to-8-years = La fuite { $breach } ({ $date }) date de quatre à huit ans. Les données anciennes comptent moins, mais elles circulent encore.
reason-breach-listed = Votre courriel figure dans la fuite { $breach } ({ $date }).

## Raisons : profils publics (étape 4)

reason-profile-public = Un profil public correspondant à votre nom d’utilisateur a été trouvé sur { $site }.
reason-profile-sensitive = Un profil public sur { $site } pourrait révéler des renseignements sensibles à votre sujet.

## Coquille de l’application

loading = Chargement…
skip-link = Passer au contenu principal
preview-banner = Aperçu dans le navigateur : rien n’est enregistré et aucune recherche n’est faite.
test-data-banner = Dossier de données de test : cette fenêtre n’utilise pas vos vraies données Vestige.
webview-notice-title = À propos du moteur d’affichage de la fenêtre (WebView2)
webview-notice-body = Vestige affiche sa fenêtre avec Microsoft Edge WebView2, un composant de Windows. Vestige n’envoie rien à Microsoft et ne donne rien à envoyer à WebView2. Mais WebView2 est un logiciel de Microsoft : il peut envoyer ses propres données de diagnostic à Microsoft, selon vos paramètres Windows.
webview-notice-tip = Conseil facultatif : dans Windows, ouvrez Paramètres > Confidentialité et sécurité > Diagnostics et commentaires et désactivez les données de diagnostic facultatives, pour que seules les données obligatoires soient envoyées. (Noms de menus non vérifiés sur un Windows en français : ils peuvent différer légèrement.)
webview-notice-dismiss = J’ai compris
error-save = Un problème est survenu pendant l’enregistrement. Veuillez réessayer.
error-load = Un élément n’a pas pu être chargé depuis le stockage local. Fermez Vestige et rouvrez-le; si le problème persiste, vos résultats peuvent être incomplets à l’écran.
error-dismiss = Fermer
lang-label = Langue
lang-fr = Français
lang-en = English
theme-label = Thème
theme-dark = Sombre
theme-light = Clair
theme-switch-to-light = Passer au thème clair
theme-switch-to-dark = Passer au thème sombre

## Consentement (premier lancement)

consent-title = Avant de commencer
consent-intro = Vestige vous aide à vérifier votre propre exposition en ligne : les fuites de données qui contiennent votre courriel, si un mot de passe que vous utilisez a fuité et les profils publics qui utilisent vos noms d’utilisateur.
consent-own-only = Utilisez-le seulement pour vous-même. Chercher de l’information sur d’autres personnes sans leur consentement peut être illégal et va à l’encontre de la raison d’être de cet outil.
consent-local = Tout reste sur cet ordinateur, chiffré. Aucun compte, aucun pistage. Vestige ne contacte des services de recherche que lorsque vous lancez une vérification.
consent-checkbox = Ce sont mes propres données. Je vérifierai seulement des renseignements qui m’appartiennent.
consent-continue = Continuer

## Visite guidée (premier lancement)

walkthrough-label = Introduction
walkthrough-step = Étape { $current } sur { $total }
walkthrough-1-title = Bienvenue dans Vestige
walkthrough-1-body = Voyez où vos renseignements personnels ont fuité et obtenez un plan clair pour réduire votre exposition.
walkthrough-2-title = Ce que vous inscrivez
walkthrough-2-body = Vos adresses courriel, vos noms d’utilisateur et, si vous le voulez, un mot de passe à vérifier. Le mot de passe n’est jamais enregistré.
walkthrough-3-title = Ce qui quitte votre ordinateur
walkthrough-3-body = Une vérification envoie chaque adresse courriel à XposedOrNot pour chercher les fuites. Pour un mot de passe, seuls les 5 premiers caractères de son empreinte sont envoyés, jamais le mot de passe lui-même. La vérification des noms d’utilisateur est distincte et facultative : elle demande à quelques centaines de sites si un profil public existe sous votre nom d’utilisateur, et chacun de ces sites voit la requête. Vos résultats restent sur cet ordinateur, chiffrés.
walkthrough-4-title = Votre score et votre plan
walkthrough-4-body = Vous obtenez un score de 0 à 100 qui explique chaque point, et des étapes numérotées pour réduire votre exposition.
walkthrough-skip = Passer

## Navigation

nav-label = Navigation principale
nav-dashboard = Tableau de bord
nav-action-plan = Plan d’action
nav-history = Historique
nav-settings = Paramètres
empty-go-dashboard = Aller au tableau de bord pour lancer une vérification
nav-group-check = Vérifier
nav-group-computer = Votre ordinateur
nav-group-tools = Outils
nav-group-learn = Apprendre
nav-group-transparency = Transparence

## Tableau de bord

dashboard-title = Tableau de bord
dashboard-new-scan = Vérifier mon exposition
card-score-title = Score de risque
card-score-empty = Aucun score pour l’instant
card-summary-title = Résumé du rapport
card-key-exposures = Principales expositions
card-profiles-title = Profils trouvés

## Problèmes de stockage

storage-error-title = Impossible d’ouvrir vos données Vestige
storage-error-key-missing = La clé de chiffrement de vos données est absente du Gestionnaire d’identification de Windows : les données existantes ne peuvent pas être déchiffrées.
storage-error-key-missing-linux = La clé de chiffrement de vos données est absente de votre trousseau (Secret Service, comme GNOME Keyring ou KWallet) : les données existantes ne peuvent pas être déchiffrées.
storage-error-wrong-key = La clé de chiffrement du Gestionnaire d’identification de Windows ne correspond pas à vos données.
storage-error-wrong-key-linux = La clé de chiffrement de votre trousseau (Secret Service) ne correspond pas à vos données.
storage-error-keychain = Vestige n’a pas pu utiliser le Gestionnaire d’identification de Windows, où il garde sa clé de chiffrement.
storage-error-keychain-linux = Vestige n’a pas pu joindre de service de trousseau (Secret Service), où il garde sa clé de chiffrement sous Linux. Démarrez le trousseau de votre bureau (GNOME Keyring ou KWallet), ou ouvrez une session de bureau, puis réessayez. Vestige ne garde jamais la clé dans un simple fichier.
storage-error-too-new = Vos données ont été créées par une version plus récente de Vestige. Veuillez mettre l’application à jour.
storage-error-other = Vestige n’a pas pu ouvrir son dossier de données.
storage-error-help = Rien n’a été supprimé.

## Jauge et niveaux

level-badge-low = Risque faible
level-badge-medium = Risque moyen
level-badge-high = Risque élevé
gauge-label = Score de risque : { $score } sur 100, { $level }.

## Tableau de bord, états vides

dashboard-view-plan = Voir le plan d’action
summary-empty = Après votre première vérification, un résumé clair de votre exposition apparaîtra ici.
exposures-empty = Rien à afficher pour l’instant.
plan-eyebrow = Plan d’action
plan-title = Réduisez votre exposition, étape par étape
plan-empty = Votre plan d’action apparaîtra ici après votre première vérification.
history-empty = Aucun résultat précédent pour l’instant. Chaque vérification de l’exposition et chaque vérification des noms d’utilisateur ajoute une entrée ici.
action-resolved = Résolu

## Paramètres

settings-appearance = Apparence
settings-theme-help = Le thème sombre est utilisé par défaut.
settings-language-help = Vestige est entièrement offert en français et en anglais.
settings-privacy = Confidentialité et stockage
settings-encrypted = Vos données sont stockées uniquement sur cet ordinateur, dans une base de données chiffrée ({ $cipher }).
settings-key-location = La clé de chiffrement est conservée dans le Gestionnaire d’identification de Windows, jamais dans un fichier.
settings-key-location-linux = La clé de chiffrement est gardée dans votre trousseau (Secret Service : GNOME Keyring ou KWallet), jamais dans un fichier.
settings-no-telemetry = Aucun compte et aucune télémétrie. Vestige ne contacte des services de recherche que lorsque vous lancez une vérification.
settings-data = Vos données
settings-delete-all = Supprimer toutes mes données
settings-delete-all-body = Supprime tout ce que Vestige a enregistré sur cet ordinateur : votre profil, vos résultats, l’historique, les recherches enregistrées et les paramètres, ainsi que les deux clés de chiffrement dans le Gestionnaire d’identification Windows.
settings-delete-all-body-linux = Supprime tout ce que Vestige a enregistré sur cet ordinateur : votre profil, vos résultats, l’historique, les recherches enregistrées et les réglages, ainsi que les deux clés de chiffrement de votre trousseau (Secret Service).
settings-about = À propos
settings-version = Version { $version }
settings-license = Logiciel libre et gratuit, sous licence Apache-2.0.
settings-created-by = Créé par infamous404.
settings-font-credit = Police Inter © The Inter Project Authors, licence SIL Open Font License 1.1.

## Aperçu du design (versions de développement seulement)

nav-design-preview = Aperçu du design
design-preview-note = Données fictives, versions de développement seulement. Absent des versions publiées.

## Récupération du stockage

storage-error-in-use = Vestige est déjà ouvert dans une autre fenêtre. Fermez l’autre fenêtre, puis réessayez.
storage-reset-title = Repartir à zéro
storage-reset-body = Si vous n’avez plus besoin des anciennes données, Vestige peut les supprimer avec leur clé de chiffrement, puis recommencer avec une base de données vide. Cette action est irréversible.
storage-reset-confirm = Je comprends que mes données Vestige sur cet ordinateur seront supprimées.
storage-reset-button = Supprimer les anciennes données et repartir à zéro
storage-reset-failed = Les données n’ont pas pu être réinitialisées. Fermez Vestige et réessayez.

## Résumé du rapport (gabarits; les règles sont dans vestige-core::report)

summary-no-breaches = Aucune des adresses courriel vérifiées ne figure dans des fuites connues.
summary-unchecked = { $count ->
        [one] Une adresse courriel n’a pas encore pu être vérifiée, ce résumé est donc incomplet.
       *[other] { $countText } adresses courriel n’ont pas encore pu être vérifiées, ce résumé est donc incomplet.
    }
summary-breaches = Vos adresses courriel figurent dans { $count ->
        [one] une fuite connue
       *[other] { $count } fuites connues
    }.
summary-unverified = { $count ->
        [one] L’une d’elles n’est pas vérifiée et compte pour moitié.
       *[other] { $count } d’entre elles ne sont pas vérifiées et comptent pour moitié.
    }
summary-kinds = { $count ->
        [one] Un type de renseignement personnel a été exposé : { $examples }.
       *[other] { $count } types de renseignements personnels ont été exposés, dont { $examples }.
    }
summary-email-only = Seule votre adresse courriel a été exposée.
summary-password-exposed = Un mot de passe que vous avez vérifié apparaît { $countText } fois dans des listes de fuites : changez-le partout où vous l’utilisez.
summary-password-clean = Le mot de passe que vous avez vérifié ne figure pas dans les listes de fuites connues.
summary-recent-under-1-year = La fuite la plus récente, { $breach } ({ $date }), date de moins d’un an.
summary-recent-1-to-2-years = La fuite la plus récente, { $breach } ({ $date }), date d’un à deux ans.
summary-risks = { $count ->
        [one] Cette combinaison rend { $risks } plus probable.
       *[other] Cette combinaison rend { $risks } plus probables.
    }
list-last = { $first } et { $last }

risk-account-takeover = la prise de contrôle de vos comptes
risk-identity-theft = le vol d’identité
risk-fraud = la fraude financière
risk-blackmail = le chantage
risk-phishing = l’hameçonnage

kind-passwords = des mots de passe
kind-financial = des données financières
kind-government-id = des numéros d’identification gouvernementaux
kind-sensitive = des renseignements personnels sensibles
kind-phone = des numéros de téléphone
kind-address = des adresses postales
kind-birth-date = des dates de naissance
kind-name = des noms
kind-username = des noms d’utilisateur
kind-location = des adresses Internet ou des localisations

key-exposure-password = Un mot de passe fuité apparaît { $countText } fois dans des listes de fuites.
key-exposure-passwords = Mots de passe ou réponses de sécurité exposés dans { $breaches }.
key-exposure-financial = Renseignements de paiement ou bancaires exposés dans { $breaches }.
key-exposure-government-id = Numéro d’identification gouvernemental exposé dans { $breaches }.
key-exposure-sensitive = Renseignements personnels sensibles exposés dans { $breaches }.
key-exposure-phone = Numéro de téléphone exposé dans { $breaches }.
key-exposure-address = Adresse postale exposée dans { $breaches }.
key-exposure-birth-date = Date de naissance exposée dans { $breaches }.
key-exposure-name = Nom exposé dans { $breaches }.
key-exposure-username = Nom d’utilisateur exposé dans { $breaches }.
key-exposure-location = Adresse Internet ou localisation exposée dans { $breaches }.
key-exposure-recent = Fuite récente : { $breach } ({ $date }).
key-exposures-none = Aucune exposition importante.
key-exposure-profile = Un profil public sur { $site } correspond à votre nom d’utilisateur.
key-exposure-profile-sensitive = Un profil sur { $site }, un site sensible, correspond à votre nom d’utilisateur.
summary-emails-not-checked = Vos adresses courriel n’ont pas encore été vérifiées. Utilisez « Vérifier mon exposition ».
summary-profiles-found = { $count ->
        [one] Vos noms d’utilisateur correspondent à un profil public.
       *[other] Vos noms d’utilisateur correspondent à { $countText } profils publics.
    }
summary-profiles-found-sensitive = { $count ->
        [one] Vos noms d’utilisateur correspondent à un profil public, sur un site sensible.
       *[other] Vos noms d’utilisateur correspondent à { $countText } profils publics, dont { $sensitive ->
            [one] un sur un site sensible
           *[other] { $sensitiveText } sur des sites sensibles
        }.
    }
summary-profiles-none = Aucun profil public n’a été trouvé pour vos noms d’utilisateur sur les sites vérifiés.
summary-profiles-none-confirmed = Aucun profil public n’a été confirmé pour vos noms d’utilisateur.
summary-profiles-uncertain = { $count ->
        [one] Un site n’a pas pu être vérifié de façon fiable. Il ne compte ni comme trouvé ni comme sans résultat.
       *[other] { $countText } sites n’ont pas pu être vérifiés de façon fiable. Ils ne comptent ni comme trouvés ni comme sans résultat.
    }
summary-profiles-incomplete = La vérification des noms d’utilisateur a été arrêtée avant la fin, certains sites n’ont donc pas été vérifiés.

## Profil et vérification de l’exposition

profile-title = Votre profil
profile-emails = Adresses courriel
profile-email-placeholder = nom@example.com
profile-add = Ajouter
profile-remove = Retirer { $item }
profile-usernames = Noms d’utilisateur
profile-username-placeholder = utilisateur_exemple
profile-usernames-help = Vérifiés avec « Vérifier mes noms d’utilisateur » ci-dessous. Chaque site de la liste voit une demande pour ce nom d’utilisateur.
profile-password = Mot de passe à vérifier (facultatif)
profile-password-help = Jamais enregistré. Seule une infime partie d’une empreinte brouillée de ce mot de passe quitte votre ordinateur, jamais le mot de passe.
profile-no-emails = « Vérifier mon exposition » demande au moins une adresse courriel. Pour vérifier un nom d’utilisateur sans courriel, utilisez « Vérifier un nom d’utilisateur » ci-dessous.
error-invalid-email = Cette adresse courriel n’est pas valide.
error-invalid-username = Un nom d’utilisateur compte de 1 à 64 caractères, sans espaces.
error-already-added = Cet élément est déjà dans votre profil.
error-profile-full = Votre profil est plein (10 au maximum). Vestige vérifie une seule personne : retirez une entrée pour en ajouter une autre.
error-no-emails = Ajoutez d’abord une adresse courriel.
error-scan-in-progress = Une vérification est déjà en cours.
error-storage = Le stockage local n’est pas disponible.
error-internal = Un problème est survenu. Veuillez réessayer.
scan-running = Vérification en cours…
scan-running-body = Vérification { $count ->
        [one] d’une adresse courriel
       *[other] de { $count } adresses courriel
    } auprès de XposedOrNot. Cela peut prendre quelques secondes.
scan-checked-at = Vérifié le { $when }
offline-banner = Le mode hors ligne est activé : aucune recherche n’est faite, et les résultats proviennent uniquement de ce qui est enregistré sur cet ordinateur.
demo-banner = Mode démo : ces résultats sont des exemples fictifs pour les captures d’écran. Aucune recherche n’est faite et vos données ne sont pas affichées.
degraded-title = Certains résultats n’ont pas pu être actualisés
outcome-offline = { $email } : mode hors ligne, le résultat enregistré le { $when } est donc affiché.
outcome-offline-none = { $email } : mode hors ligne, et aucun résultat n’a encore été enregistré.
outcome-limited = { $email } : la limite horaire de XposedOrNot est atteinte, le résultat enregistré le { $when } est donc affiché. Après { $retry }, vérifiez de nouveau pour l’actualiser.
outcome-limited-none = { $email } : la limite horaire de XposedOrNot est atteinte et aucun résultat n’a encore été enregistré. Après { $retry }, vérifiez de nouveau pour réessayer.
outcome-down = { $email } : XposedOrNot ne répond pas, le résultat enregistré le { $when } est donc affiché.
outcome-down-none = { $email } : XposedOrNot ne répond pas et aucun résultat n’a encore été enregistré. Réessayez plus tard.
password-outcome-offline = Le mot de passe n’a pas été vérifié : le mode hors ligne est activé.
password-outcome-limited = Le mot de passe n’a pas pu être vérifié en raison d’une limite de requêtes. Après { $retry }, vérifiez de nouveau pour le vérifier.
password-outcome-down = Le mot de passe n’a pas pu être vérifié : Pwned Passwords n’a pas répondu.
why-show = Pourquoi ce score
why-hide = Masquer les détails
why-title = Pourquoi ce score
why-factor-points = { $points } sur { $cap } points
why-intro = Chaque point provient d’un constat ci-dessous. Chaque constat supplémentaire dans un groupe compte un peu moins.

## Attribution (partout où des résultats sont affichés)

attribution-xon = Données de fuites : XposedOrNot (xposedornot.com)
attribution-pwned = Vérification du mot de passe : Pwned Passwords (haveibeenpwned.com)
attribution-notice = Vestige est gratuit pour un usage personnel, et son code est libre (Apache-2.0). Les données de fuites proviennent de XposedOrNot, dont les conditions exigent une licence de XposedOrNot pour toute utilisation commerciale de leurs données. Le fournisseur de données sur les fuites peut être remplacé.

## Paramètres : hors ligne et démo

settings-modes = Modes
settings-offline = Mode hors ligne
settings-offline-help = Aucune recherche. Les vérifications utilisent uniquement les résultats enregistrés sur cet ordinateur.
settings-username-check = Vérification des noms d’utilisateur
settings-host-sites = Vérifier aussi les sites qui affichent le nom d’utilisateur dans leur adresse
settings-host-sites-help = Désactivé par défaut. Certains sites donnent à chaque membre une adresse du type nomdutilisateur.example.com.
settings-host-sites-warning = { $count } sites de la liste fonctionnent ainsi. Si vous activez cette option, votre résolveur DNS (habituellement votre fournisseur d’accès Internet) et toute personne qui observe votre réseau verront votre nom d’utilisateur quand Vestige vérifiera ces sites : cette partie d’une adresse Web n’est pas chiffrée. Vestige utilise le DNS de votre système et n’a pas de DNS chiffré intégré. Un RPV (VPN) qui utilise son propre DNS offre la meilleure confidentialité ici.
settings-demo = Mode démo
settings-demo-help = Affiche l’exemple fictif « Typique » au lieu de vos résultats, pour les captures d’écran.
settings-attribution = Sources de données

## Tableau de bord : vérification des noms d’utilisateur

profiles-check = Vérifier mes noms d’utilisateur
profiles-check-help = « Vérifier mes noms d’utilisateur » vérifie les noms d’utilisateur de votre profil. Ce résultat est enregistré, ajouté à votre historique et compte dans votre score; « Vérifier ce nom d’utilisateur » n’est pas enregistré.
profiles-cancel = Annuler
profiles-about = Vestige cherche un profil public sous chaque nom d’utilisateur sur { $sites } sites Web de la liste WhatsMyName. Seules des pages de profil publiques sont demandées, sans connexion ni mot de passe.
profiles-archived = Le projet WhatsMyName a pris fin le 2026-11-09, certaines détections vieilliront donc peu à peu.
notice-title = Avant la première vérification des noms d’utilisateur
notice-body = Pour chaque nom d’utilisateur, Vestige demandera une page de profil publique sur { $sites } sites Web, directement depuis votre connexion Internet. Chaque site verra une demande pour ce nom d’utilisateur provenant de votre adresse Internet (adresse IP).
notice-body-2 = Aucun mot de passe ni aucune connexion ne sont utilisés, et Vestige ne tente jamais de contourner les vérifications anti-robots comme les CAPTCHA. Une vérification prend quelques minutes et peut être annulée à tout moment.
notice-confirm = Je comprends que chaque site verra une demande pour mon nom d’utilisateur.
notice-start = Lancer la vérification
notice-cancel = Pas maintenant
progress-title = Vérification des sites…
progress-count = { $done } vérifications sur { $planned } effectuées
progress-outcomes = Trouvés jusqu’ici : { $found } · Incertains : { $uncertain }
profiles-checked = Vérifié le { $when } · { $sites } sites par nom d’utilisateur
profiles-stopped-cancelled = La vérification a été annulée avant la fin. Les sites non vérifiés ne comptent ni comme trouvés ni comme sans résultat.
profiles-stopped-offline = La vérification s’est arrêtée parce que le mode hors ligne a été activé. Les sites non vérifiés ne comptent ni comme trouvés ni comme sans résultat.
profiles-none-found = Aucun profil public n’a été confirmé pour vos noms d’utilisateur.
profiles-possible-match = Correspondance possible. Vérifiez que ce profil est bien le vôtre, car quelqu’un d’autre peut utiliser le même nom d’utilisateur.
profiles-risk-title = Pourquoi c’est important
profiles-risk-public = Les profils publics permettent de relier vos comptes et d’en apprendre plus sur vous, ce qui rend les arnaques ciblées plus crédibles.
profiles-risk-sensitive = Ce site appartient à une catégorie sensible. Le simple fait d’y avoir un profil peut révéler des renseignements privés.
profiles-steps-title = Ce que vous pouvez faire
profiles-step-generic = Vérifiez les paramètres de confidentialité de ce compte et limitez ce que le profil affiche publiquement. Cherchez la page d’aide officielle du site : Vestige n’a pas de guide vérifié pour ce site et n’affiche donc aucun chemin de menu.
profiles-step-generic-delete = Si vous n’utilisez plus ce compte, supprimez-le : un compte inutilisé peut quand même laisser fuir des données. La page d’aide officielle du site explique comment faire.
profiles-url = Adresse du profil
profiles-sensitive-tag = Sensible
profiles-uncertain-title = { $count ->
        [one] Un site n’a pas pu être vérifié de façon fiable
       *[other] { $count } sites n’ont pas pu être vérifiés de façon fiable
    }
profiles-uncertain-help = Ils ne comptent ni comme trouvés ni comme sans résultat, et n’ajoutent aucun point. Le site peut bloquer les demandes automatisées, demander de ralentir ou avoir changé.
profiles-all = Tous
profile-group-social = Réseaux sociaux
profile-group-professional = Professionnels
profile-group-hobbies = Jeux et loisirs
profile-group-sensitive = Sensibles
profile-group-other = Autres
uncertain-blocked = Le site refuse les vérifications automatisées (demande bloquée ou page anti-robots). Vestige n’essaie jamais de contourner ce blocage.
uncertain-rate-limited = Le site a demandé de ralentir
uncertain-unreachable = Aucune réponse utilisable : le site a mis trop de temps, était injoignable ou a eu une erreur de serveur.
uncertain-unexpected = Le site a répondu, mais pas comme la liste le prévoit. Il a probablement changé depuis la dernière mise à jour de la liste (archivée).
uncertain-ambiguous = La réponse correspondait à la fois à « trouvé » et à « introuvable ».
uncertain-redirected = Le site a envoyé Vestige vers une autre page, souvent une page de connexion ou d’accueil. Vestige ne la suit pas.
skipped-not-applicable = Non demandé : ce nom d’utilisateur ne peut pas figurer dans l’adresse de ce site.
skipped-username-in-host = Non demandé : ce site met le nom d’utilisateur au début de son adresse Web, ce qui est désactivé par défaut (Paramètres).
skipped-not-reached = Non demandé : la vérification s’est arrêtée avant ce site.
once-title = Vérifier un nom d’utilisateur
once-help = Aucun courriel ni profil nécessaire. Chaque site de la liste voit une demande pour ce nom d’utilisateur. Le résultat reste sur cette page seulement : il n’est pas enregistré, n’est pas ajouté à votre historique et ne change pas votre score.
once-label = Nom d’utilisateur
once-button = Vérifier ce nom d’utilisateur
once-result-title = Résultat pour ce nom d’utilisateur
outcome-found = Trouvé
outcome-not-found = Introuvable
outcome-error = Erreur
outcome-skipped = Ignoré
sites-every = { $count ->
        [one] Un site, un par un
       *[other] Les { $count } sites, un par un
    }
sites-filter = Filtrer les sites par résultat
profiles-host-sites-on = Les vérifications de noms d’utilisateur incluent aussi les sites qui mettent le nom d’utilisateur dans leur adresse. Votre fournisseur Internet et votre réseau peuvent voir le nom d’utilisateur pour ces sites. Vous pouvez désactiver cette option dans les Paramètres.
profiles-list-technical = Liste : { $dataset }. Entrées que Vestige n’utilise jamais : { $broken } marquées brisées, { $post } demandent l’envoi d’un formulaire, { $headers } demandent des témoins ou des en-têtes particuliers, { $http } non chiffrées, { $challenge } derrière un mur anti-robots.
display-label = Niveau de détail
display-simple = Simple
display-advanced = Avancé
settings-display-help = Simple utilise un langage clair et montre les choses les plus utiles à faire. Avancé ajoute des détails techniques. Ce choix ne change que ce que vous voyez.
why-weights-version = Pondérations du score, version { $version }. La méthode est décrite dans docs/scoring.md.
confidence-confirmed = confirmé
confidence-unverified = non vérifié
plan-step-key = Clé de l’étape : { $key }
history-none = aucun
history-row-technical = Pondérations version { $version } · Fuites : { $breaches } · Sites : { $sites }
settings-export-schema = Format : docs/export-format.md; schéma : docs/schema/vestige-export-v1.schema.json.
sites-http-status = HTTP { $code }
sites-approximate = Approximatif, jamais une preuve : un profil trouvé sous ce nom d’utilisateur peut appartenir à quelqu’un d’autre, et un site peut avoir changé depuis la création de la liste.
attribution-wmn = Liste des sites : WhatsMyName, par Micah Hoffman et ses contributeurs (CC BY-SA 4.0), version finale du 2026-11-09
error-no-usernames = Ajoutez d’abord au moins un nom d’utilisateur.
error-notice-required = Veuillez d’abord confirmer l’avis.
error-offline = Le mode hors ligne est activé. Désactivez-le dans les paramètres pour lancer une vérification.
profiles-new-usernames = Certains noms d’utilisateur ont été ajoutés après cette vérification et n’ont pas encore été vérifiés.

## Plan d’action (étape 5)

plan-intro = Des étapes tirées de vos derniers résultats, les plus importantes d’abord. Marquer une étape comme réglée ne change pas votre score : seule une nouvelle vérification peut montrer un changement.
plan-progress = { $done } étapes réglées sur { $total }
plan-no-steps = Vos derniers résultats ne demandent aucune action.
plan-demo = Mode démo : étapes tirées du faux exemple. Les étapes réglées ne sont pas enregistrées.
plan-mark-resolved = Marquer comme réglée
plan-mark-unresolved = Marquer comme non réglée
step-leaked-password-title = Changez le mot de passe divulgué partout où vous l’utilisez
step-leaked-password-body = Un mot de passe que vous avez vérifié apparaît { $countText } fois dans des listes de fuites. Les pirates essaient ces mots de passe sur tous les sites. Changez-le dans chaque compte où vous l’utilisez, en commençant par votre courriel, puis vos comptes bancaires et vos réseaux sociaux, et ne l’utilisez plus jamais.
step-password-manager-title = Utilisez un gestionnaire de mots de passe
step-password-manager-body = Un gestionnaire de mots de passe crée et retient un mot de passe fort et différent pour chaque compte, pour qu’une fuite ne puisse pas ouvrir les autres. Plusieurs sont gratuits, et votre navigateur ou votre téléphone en offre peut-être déjà un.
step-two-factor-title = Activez la vérification en deux étapes
step-two-factor-body = Avec la vérification en deux étapes, un mot de passe divulgué ne suffit plus pour se connecter. Activez-la d’abord pour votre compte courriel, puis pour vos comptes bancaires et vos réseaux sociaux. Une application d’authentification est plus sûre que les messages texte.
step-breach-title = Protégez votre compte { $service }
step-breach-body-passwords = { $service } a subi une fuite de données ({ $date }) qui contenait des mots de passe. Si vous avez encore ce compte, changez son mot de passe, et changez-le aussi sur tous les autres sites où vous utilisiez le même.
step-breach-body = { $service } a subi une fuite de données ({ $date }). Si vous avez encore ce compte, vérifiez-le et changez son mot de passe. Méfiez-vous des courriels frauduleux qui mentionnent { $service }.
step-breach-unverified = Le fournisseur n’a pas vérifié cette fuite.
step-breach-date-unknown = date inconnue
step-breach-generic-title = Que faire chez { $service }
step-breach-generic-1 = Connectez-vous et remplacez le mot de passe par un nouveau mot de passe unique.
step-breach-generic-2 = Activez la vérification en deux étapes si le service l’offre.
step-breach-generic-3 = Vérifiez les connexions récentes et les appareils ou applications liés.
step-breach-generic-4 = Si vous n’utilisez plus le compte, supprimez-le.
step-breach-generic-note = Vestige n’a pas encore de guide pour { $service }, ce sont donc des étapes générales. Cherchez-les dans les paramètres ou les pages d’aide du service.
step-profile-title = Vérifiez votre profil { $site }
step-profile-body = Un profil public sur { $site } correspond à l’un de vos noms d’utilisateur ({ $username }). S’il est à vous, vérifiez ce qu’il montre publiquement, et supprimez-le si vous ne l’utilisez plus. S’il n’est pas à vous, il n’y a rien à faire.
step-profile-body-sensitive = Un profil public sur { $site }, un site sensible, correspond à l’un de vos noms d’utilisateur ({ $username }). S’il est à vous, pensez à le masquer ou à le supprimer, car son existence seule peut révéler des renseignements privés. S’il n’est pas à vous, il n’y a rien à faire.
step-profile-url = Adresse du profil
card-guide-title = Étapes chez { $service }
card-unverified = Non vérifié
card-unverified-help = Cette étape n’a pas pu être vérifiée dans une page d’aide officielle en français. Les noms de menus affichés viennent de la page d’aide en anglais et peuvent différer à l’écran. Suivez-la avec prudence.
card-menus-change = Les menus changent souvent. Si une étape ne correspond pas à ce que vous voyez, consultez la page d’aide officielle ci-dessous.
card-last-verified = Dernière vérification le { $date }
card-sources = Pages d’aide officielles (copiez l’adresse dans votre navigateur)

## Export PDF
pdf-title = Rapport Vestige
pdf-date = Résultats en date du { $date }
pdf-demo = Mode démo : données d’exemple fictives, pas vos résultats.
pdf-warning = Ce fichier est sensible. Il indique où vos données ont fui et quels comptes sont exposés. Gardez-le en lieu sûr, ne l’envoyez pas par courriel ni par clavardage, et supprimez-le quand vous n’en avez plus besoin. Les adresses courriel sont masquées.
pdf-warning-full = Ce fichier est sensible. Il indique où vos données ont fui et quels comptes sont exposés, avec vos adresses courriel complètes et les adresses de vos profils. Gardez-le en lieu sûr, ne l’envoyez pas par courriel ni par clavardage, et supprimez-le quand vous n’en avez plus besoin.
email-numbered = Courriel { $n } ({ $address })
pdf-emails = Adresses courriel vérifiées
pdf-email-line = { $email } : trouvée dans { $countText } fuite(s) connue(s)
pdf-email-unchecked = { $email } : n’a pas pu être vérifiée
pdf-profiles = Profils publics trouvés
pdf-profiles-masked = Les noms d’utilisateur sont masqués et les adresses des profils sont omises.
pdf-footer = Produit sur cet ordinateur par Vestige. Rien de ce fichier n’a été envoyé ailleurs.

## Historique
history-title = Votre score au fil du temps
history-intro = Chaque vérification ajoute une entrée : le score, le niveau, la date, et le nom des fuites et des sites trouvés. Aucune adresse courriel, aucun nom d’utilisateur, aucune adresse de profil et aucun mot de passe n’est conservé dans l’historique. Les entrées sont supprimées automatiquement après { $months } mois.
history-demo = Mode démo : un historique fictif pour les captures d’écran. Rien ici ne vous appartient.
history-trend-title = Tendance
history-trend-one = Un seul résultat pour l’instant. La tendance apparaîtra après la prochaine vérification.
history-trend-label = Score sur { $count } vérifications : de { $first } à { $last } sur 100.
history-changes-title = Depuis la vérification précédente
history-changes-none = Mêmes fuites, mêmes profils, même résultat pour le mot de passe.
history-score-same = Le score n’a pas changé.
history-score-up = Le score a augmenté de { $points ->
        [one] { $points } point
       *[other] { $points } points
    }.
history-score-down = Le score a diminué de { $points ->
        [one] { $points } point
       *[other] { $points } points
    }.
history-new-breaches = Nouvelles fuites : { $names }.
history-gone-breaches = Ne figurent plus : { $names }.
history-new-profiles = Nouveaux profils publics : { $names }.
history-gone-profiles = Profils qui ne sont plus trouvés : { $names }.
history-password-now = Le mot de passe que vous avez vérifié figure maintenant dans des listes de fuites.
history-password-gone = Le mot de passe que vous avez vérifié ne figure plus dans les listes de fuites.
history-weights-changed = Les règles de calcul du score ont changé entre ces deux vérifications : une partie de l’écart vient des règles.
history-list-title = Résultats précédents
history-row-counts = { $breaches ->
        [one] { $breaches } fuite
       *[other] { $breaches } fuites
    }, { $profiles ->
        [one] { $profiles } profil public
       *[other] { $profiles } profils publics
    }
history-delete = Supprimer
history-delete-entry = Supprimer l’entrée du { $date }
history-clear = Supprimer tout l’historique
history-clear-confirm = Supprimer toutes les entrées? Votre dernier résultat est conservé.
history-clear-yes = Oui, supprimer
history-cancel = Annuler

## Paramètres : export et données
settings-export = Rapport PDF
settings-export-body = Enregistre vos derniers résultats dans un fichier PDF, dans votre dossier Téléchargements. Le fichier est produit sur cet ordinateur ; rien n’est envoyé ailleurs.
settings-export-warning = Ce fichier est sensible : il indique où vos données ont fui et quels comptes sont exposés. Il n’est pas chiffré. Gardez-le en lieu sûr, ne l’envoyez pas par courriel ni par clavardage, et supprimez-le quand vous n’en avez plus besoin.
settings-export-full = Inclure mes adresses courriel complètes et les adresses de mes profils (masquées et omises par défaut)
settings-export-button = Exporter en PDF
settings-export-saved = Enregistré dans votre dossier Téléchargements sous le nom
settings-data-profile = Vos adresses courriel et vos noms d’utilisateur, jusqu’à ce que vous les retiriez. En retirer un supprime aussi ses résultats.
settings-data-latest = Vos derniers résultats complets, jusqu’à ce que la prochaine vérification les remplace.
settings-data-history = Une entrée d’historique par vérification (score, date, nom des fuites et des sites), pendant 24 mois.
settings-data-lookups = Les recherches de fuites enregistrées, utilisées quand le service est injoignable, pendant 30 jours.
settings-data-password = Un mot de passe que vous vérifiez n’est jamais enregistré.
settings-delete-all-note = Le cache de la fenêtre (WebView2) est supprimé chaque fois que Vestige se ferme, puis de nouveau avant son démarrage. Vestige redémarre ensuite comme à la première utilisation, avec une nouvelle base de données vide. Les fichiers PDF que vous avez exportés restent à supprimer par vous.
settings-delete-all-confirm = Je comprends que cela supprime tout ce que Vestige a enregistré et que c’est irréversible.
error-no-results = Il n’y a pas encore de résultats. Lancez d’abord une vérification.
error-export = Le fichier PDF n’a pas pu être enregistré dans votre dossier Téléchargements.

## Registre réseau

nav-ledger = Registre réseau
ledger-intro-title = Ce que Vestige a envoyé sur le réseau
ledger-intro = Chaque requête que Vestige a lui-même envoyée depuis son ouverture : à quel hôte, quand, pourquoi, quel type de donnée elle contenait et sa taille. Vestige ne contacte un service que lorsque vous lancez une vérification.
ledger-session-only = Conservé en mémoire pour cette session seulement : fermer Vestige l’efface. Aucune adresse courriel, aucun nom d’utilisateur, aucun mot de passe et aucune adresse Web n’est noté ici, seulement des noms d’hôtes, des heures, des motifs et des tailles.
ledger-webview-note = Cette liste couvre uniquement les demandes de Vestige. La fenêtre est affichée par Microsoft Edge WebView2, un composant de Windows : les connexions que WebView2 établit de lui-même échappent à Vestige et ne figurent pas ici. Vestige ne donne rien à envoyer à WebView2.
ledger-requests-title = Demandes de cette session
ledger-empty = Aucune demande n’a quitté cet ordinateur depuis l’ouverture de Vestige.
ledger-refresh = Actualiser
ledger-clear = Vider la liste
ledger-col-host = Hôte
ledger-col-purpose = Motif
ledger-col-data = Donnée envoyée
ledger-col-requests = Requêtes
ledger-col-sent = Envoyé
ledger-col-received = Reçu
ledger-col-last = Dernière requête
ledger-purpose-breach = Recherche de fuites
ledger-purpose-password = Vérification du mot de passe
ledger-purpose-username = Vérification des noms d’utilisateur
ledger-data-email = une adresse courriel
ledger-data-prefix = 5 caractères de l’empreinte du mot de passe (jamais le mot de passe)
ledger-data-username = un nom d’utilisateur
ledger-requests-count = { $count ->
    [one] { $count } requête
   *[other] { $count } requêtes
}
ledger-total-line = { $requests }, chacune contenant { $data }. Envoyé : { $sent }. Reçu : { $received }.
ledger-unanswered = { $count } sans réponse
ledger-show-all = Afficher les { $count } hôtes
ledger-dropped = La liste est pleine : les { $count } demandes les plus anciennes ne sont plus affichées.
ledger-sizes-note = « Envoyé » est la taille approximative de chaque requête (adresse et en-têtes) avant chiffrement; « Reçu » est la taille des réponses. Une nouvelle tentative compte comme une requête.
ledger-size-bytes = { $n } o
ledger-size-kb = { $n } ko
ledger-allowed-title = Hôtes que Vestige peut contacter
ledger-allowed-intro = Vestige refuse d’envoyer une requête à tout hôte absent de cette liste, avant que quoi que ce soit ne quitte l’ordinateur.
ledger-allowed-lookups = Vérifier mon exposition
ledger-allowed-line = { $purpose } : reçoit { $data }, et votre adresse IP.
ledger-allowed-usernames = Vérifications de noms d’utilisateur
ledger-allowed-usernames-intro = { $count } hôtes de la liste WhatsMyName. Chacun reçoit une demande pour la page publique de votre nom d’utilisateur, et votre adresse IP.
ledger-allowed-show-sites = Afficher les { $count } hôtes
ledger-allowed-host-sites = Sites qui affichent le nom d’utilisateur dans leur adresse
ledger-host-sites-off = Désactivé (par défaut) : Vestige ne peut pas contacter ces { $count } sites. Leurs adresses sont du type nomdutilisateur.example.com : votre résolveur DNS et votre réseau verraient donc le nom d’utilisateur. Vous pouvez les activer dans les Paramètres.
ledger-host-sites-on = Activé : « Vérifier les noms d’utilisateur » contacte aussi ces { $count } sites. Leurs adresses contiennent votre nom d’utilisateur : votre résolveur DNS et votre réseau le voient donc. Vous pouvez les désactiver dans les Paramètres.
ledger-allowed-nothing-else = Rien d’autre : aucune vérification de mise à jour, aucune télémétrie, aucun rapport de plantage, aucune police ni aucun script provenant d’Internet.

## Générateur de mots de passe

nav-generator = Générateur de mots de passe
generator-output-title = Mot de passe généré
generator-announce-new = Nouveau mot de passe généré.
generator-timed-out = Le mot de passe a été effacé de cette page après { $minutes } minutes. Créez-en un nouveau au besoin.
generator-legend-letters = Lettres
generator-legend-digits = Chiffres (soulignés)
generator-legend-symbols = Symboles (gras)
generator-bits-short = { $bits } bits
generator-strength-basic = De base
generator-strength-basic-help = Pourrait être deviné avec beaucoup de puissance de calcul si la liste de mots de passe d’un site fuit. Ajouter des caractères aide le plus.
generator-strength-good = Bon
generator-strength-good-help = Hors de portée des essais en ligne, et coûteux à deviner même à partir d’une liste de mots de passe qui a fuité.
generator-strength-strong = Fort
generator-strength-strong-help = Au-delà de ce que les essais peuvent raisonnablement atteindre aujourd’hui.
generator-strength-very-strong = Très fort
generator-strength-very-strong-help = Aussi difficile à deviner qu’une clé de chiffrement moderne.
generator-bits-explained = { $length } caractères, chacun tiré au hasard parmi { $chars } : { $bits } bits. Chaque bit de plus double le nombre d’essais nécessaires. Cela ne vaut que si vous utilisez ce mot de passe sur un seul site.
generator-new = Nouveau mot de passe
generator-copy = Copier
generator-copied = Copié. Le presse-papiers sera vidé dans { $secs } secondes s’il contient encore ce mot de passe.
generator-clipboard-cleared = Délai écoulé : Vestige a vidé le presse-papiers, sauf si vous avez copié autre chose depuis.
generator-copy-failed = Le mot de passe n’a pas pu être copié. Un autre programme utilise peut-être le presse-papiers; réessayez.
generator-error = Le mot de passe n’a pas pu être créé. Réessayez.
generator-options-title = Options
generator-length = Longueur
generator-length-help = De { $min } à { $max } caractères.
generator-length-number = Longueur en caractères
generator-short-hint = Moins de { $n } caractères. Utilisez-en { $n } ou plus si le site le permet.
generator-lower-always = Les lettres minuscules (a–z) sont toujours utilisées.
generator-upper = Majuscules (A–Z)
generator-upper-help = Ajoute 26 caractères possibles.
generator-digits = Chiffres (0–9)
generator-digits-help = Ajoute 10 caractères possibles.
generator-symbols = Symboles (!#$%&*…)
generator-symbols-help = Ajoute 16 symboles courants (sans guillemets, espaces ni barres obliques).
generator-look-alikes = Éviter les caractères semblables
generator-look-alikes-help = Retire O, 0, l, 1 et I, faciles à confondre quand on tape à la main.
generator-one-of-each = Au moins un de chaque type
generator-one-of-each-help = Chaque type activé apparaît au moins une fois. La force affichée en tient compte.
generator-privacy-title = Ce qu’il advient de ce mot de passe
generator-privacy-random = Il est créé sur cet ordinateur par le générateur aléatoire sécurisé du système d’exploitation. Rien n’est envoyé sur le réseau.
generator-privacy-nothing-saved = Il n’est jamais enregistré, journalisé, ni ajouté à l’historique ou au PDF. Il disparaît de cette page quand vous la quittez, quand vous en créez un nouveau, ou après { $minutes } minutes. Seules vos options sont retenues. La mémoire de la fenêtre ne peut pas être effacée avec certitude : fermez Vestige quand vous avez terminé.
generator-privacy-clipboard = La copie demande à Windows d’exclure le mot de passe de l’historique du presse-papiers (Win+V) et du presse-papiers infonuagique, puis vide le presse-papiers après { $secs } secondes. D’autres outils de presse-papiers peuvent quand même en garder une copie; Vestige ne les contrôle pas.
generator-privacy-clipboard-linux = La copie marque le mot de passe comme secret, pour que les outils d’historique du presse-papiers qui respectent cette marque (comme Klipper de KDE) l’excluent, puis vide le presse-papiers après { $secs } secondes s’il contient encore ce mot de passe. D’autres outils de presse-papiers peuvent quand même en garder une copie; Vestige ne les contrôle pas.
generator-privacy-manager = Vestige n’a pas de coffre-fort. Enregistrez le mot de passe dans un gestionnaire de mots de passe.
error-clipboard = Le presse-papiers n’a pas pu être utilisé. Réessayez.

## Mes connexions

nav-connections = Mes connexions
conn-intro = Quels programmes de cet ordinateur sont connectés à d’autres ordinateurs en ce moment. Vestige prend cet instantané quand vous ouvrez la page ou cliquez sur Actualiser. Rien n’est enregistré, conservé ni recherché en ligne.
conn-refresh = Actualiser
conn-taken-at = Instantané pris { $time }
conn-normal-title = Est-ce normal?
conn-normal-why = Pourquoi?
conn-normal-counts = Connus : { $known } · Pas encore sur la liste de Vestige : { $notOnList } · À examiner : { $toCheck }.
conn-normal-not-on-list-help = Ne pas figurer sur la liste de Vestige est normal : la liste est courte et s’allonge, et la plupart des programmes sont sans problème. Cela ne dit rien de mal sur un programme.
conn-normal-to-check = { $count ->
        [one] Un programme montre quelque chose d’inhabituel
       *[other] { $countText } programmes montrent quelque chose d’inhabituel
    } (un nom connu dans un dossier inhabituel, un nom qui imite un programme du système, ou un programme qui s’exécute depuis un dossier temporaire ou Téléchargements) : jetez-y un œil plus bas. Cela ne veut pas dire à lui seul qu’il y a un problème.
conn-normal-open-help = Beaucoup de programmes acceptent des connexions d’autres appareils pour des raisons normales : partage de fichiers et d’imprimantes, diffusion vers un téléviseur, jeux, synchronisation entre vos propres appareils.
conn-tag-not-on-list = Pas encore sur la liste de Vestige
conn-name-undocumented = Nom du processus non documenté par l’éditeur : il provient du code source public du projet.
conn-note-not-on-list = Ce programme n’est pas encore sur la liste de Vestige. C’est normal pour la plupart des programmes : la liste est courte. Si vous ne le reconnaissez pas, cherchez son nom et son éditeur.
conn-note-name-match-only = Connu par son nom seulement : la liste ne documente pas où ce programme est installé, alors son dossier n’est pas vérifié.
conn-note-imitates-system = Son nom ressemble à une partie du système d’exploitation, mais il est légèrement différent. Cela peut être sans danger, mais des programmes empruntent parfois des noms familiers : vérifiez où il est installé et qui l’a fait.
conn-note-temporary-folder = Il s’exécute depuis un dossier temporaire ou Téléchargements, où les programmes ne sont normalement pas installés. Les installateurs le font souvent; si vous n’installez rien, vérifiez ce que c’est.
conn-normal-none = Aucun programme n’est connecté à Internet en ce moment.
conn-normal-online = { $count ->
        [one] Un programme est connecté
       *[other] { $countText } programmes sont connectés
    } à Internet, vers { $serverCount ->
        [one] une adresse
       *[other] { $servers } adresses
    }.
conn-normal-open = { $count ->
        [one] Un programme accepte
       *[other] { $countText } programmes acceptent
    } des connexions d’autres appareils de votre réseau.
conn-normal-unidentified-windows = Windows n’a pas indiqué quel programme utilise { $count ->
        [one] une connexion
       *[other] { $countText } connexions
    } (il faudrait des droits d’administrateur, que Vestige ne demande pas).
conn-normal-unidentified-linux = Linux n’a pas indiqué quel programme utilise { $count ->
        [one] une connexion
       *[other] { $countText } connexions
    } (les programmes d’autres utilisateurs et les services système demandent les droits root, que Vestige ne demande pas).
conn-limits = Vestige compare le nom des programmes à une courte liste vérifiée. Un nom familier n’est pas une preuve : Vestige montre seulement ce que le système d’exploitation rapporte, jamais ce qui est envoyé. Il ne ferme ni ne bloque jamais un programme.
conn-programs-title = Programmes connectés en ce moment
conn-empty = Aucun programme n’est connecté à un autre ordinateur en ce moment.
conn-error = La liste des connexions n’a pas pu être lue.
conn-demo = Données d’exemple (mode démo) : ce ne sont pas les connexions de cet ordinateur.
conn-recently-closed = { $count ->
        [one] Une connexion qui vient de se fermer n’est pas affichée.
       *[other] { $count } connexions qui viennent de se fermer ne sont pas affichées.
    }
conn-tag-take-a-look = À vérifier
conn-tag-unidentified = Non identifié
conn-tag-system-windows = Fait partie de Windows
conn-tag-system-linux = Fait partie de Linux
conn-tag-known = Programme connu
conn-unidentified-name = Programme inconnu
conn-not-on-list-description = Absent de la liste de Vestige.
conn-note-unusual-folder = Le nom figure dans la liste de Vestige, mais cette copie s’exécute depuis un autre dossier que d’habitude. Cela peut être sans danger (une copie portable) ou un programme qui emprunte un nom familier.
conn-note-name-only = Son dossier n’a pas pu être lu sans droits d’administrateur ou root, alors seul le nom a été vérifié.
conn-row-internet = { $count ->
        [one] 1 connexion
       *[other] { $count } connexions
    } vers Internet
conn-row-local = { $count ->
        [one] 1 connexion
       *[other] { $count } connexions
    } sur le réseau local
conn-row-listening = Accepte des connexions d’autres appareils
conn-row-listening-local = À l’écoute sur cet ordinateur seulement
conn-publisher = Éditeur : { $publisher }
conn-source = Source de cette entrée : { $source }
conn-details-addresses = Adresses
conn-details-listening = Ports à l’écoute
conn-details-pids = Numéros de processus
conn-details-folder = Dossier
conn-details-folder-unknown = Illisible sans droits d’administrateur ou root.
conn-reach-internet = Internet
conn-reach-local = réseau local
conn-what-title = Ce que vous pouvez faire
conn-what-body = Si vous ne reconnaissez pas un programme : notez son nom et son dossier, trouvez le site officiel de l’éditeur et désinstallez ce que vous n’utilisez pas. Pour empêcher un programme de se connecter, utilisez ses propres paramètres ou votre pare-feu.
error-connections = La liste des connexions n’a pas pu être lue.
conn-listen-open = ouvert aux autres appareils
conn-note-windows-system = C’est le programme « System » de Windows lui-même, qui exécute le cœur de Windows et ses pilotes. Vestige n’a pas de page de Microsoft à citer à son sujet, alors il n’est pas marqué comme connu. Il s’agit souvent du partage de fichiers et d’imprimantes de Windows; si vous ne partagez pas de fichiers sur ce réseau, vous pouvez désactiver le partage dans les Paramètres de Windows.

## Mes connexions, revue 2 : où elles vont, Wi-Fi

attribution-dbip = Pays et propriétaires de réseau : IP Geolocation by DB-IP (db-ip.com), CC BY 4.0, édition 2026-11; une partie des données de DB-IP provient de GeoNames (geonames.org), CC BY 3.0
conn-attribution = IP Geolocation by DB-IP (db-ip.com), CC BY 4.0, édition 2026-11. Une partie des données de DB-IP provient de GeoNames (geonames.org), CC BY 3.0. Recherche faite sur cet ordinateur : aucune adresse n’en sort.
conn-approximate = Approximatif, jamais une preuve : le pays est celui où une adresse est située ou enregistrée, pas celui de qui possède ou contrôle le serveur. Les réseaux de diffusion de contenu, les fournisseurs infonuagiques et les RPV le rendent souvent trompeur.
conn-where-title = Où vont vos connexions?
conn-where-countries = Par pays
conn-where-networks = Par opérateur de réseau
conn-where-unknown = Absent de la base de données
conn-where-row = { $connections ->
        [one] 1 connexion
       *[other] { $connections } connexions
    } vers { $addresses ->
        [one] 1 adresse
       *[other] { $addresses } adresses
    }
conn-where-none = Aucune connexion vers Internet en ce moment, donc rien à situer.
conn-where-placed = { $placed ->
        [one] { $placed } adresse Internet sur { $countText } a été située
       *[other] { $placed } adresses Internet sur { $countText } ont été situées
    } dans un pays.
conn-where-top = Pays qui reçoivent le plus de connexions : { $countries }.
conn-where-more = { $count ->
        [one] un autre pays
       *[other] { $countText } autres pays
    }
conn-where-network = Opérateur de réseau qui reçoit le plus de connexions : { $owner }
conn-where-country-count = { $country } ({ $count })
conn-place-unknown = Pays inconnu
conn-asn = AS{ $asn }
wifi-title = Mon Wi-Fi
wifi-not-wifi = La connexion Internet de cet ordinateur ne passe pas par le Wi-Fi en ce moment.
wifi-unavailable = Le système n’a pas indiqué l’état du Wi-Fi.
wifi-internet-elsewhere = Le Wi-Fi est connecté. Windows indique qu’une autre connexion, comme un RPV (VPN) ou un câble, transporte votre trafic Internet.
wifi-protection = Protection
wifi-encryption = Chiffrement
wifi-signal = Signal
wifi-bars = { $bars } barres sur 5
wifi-not-reported = Non indiqué
wifi-protection-linux = Pas encore disponible sous Linux : il faudrait un accès à NetworkManager, que Vestige n’a pas.
wifi-no-name = Vestige ne lit pas le nom du réseau, l’adresse du routeur, le canal ni votre position.
wifi-protection-open = Sans mot de passe
wifi-protection-open-help = Les gens à proximité peuvent voir le trafic qui n’est pas chiffré autrement. Les sites qui utilisent HTTPS restent chiffrés.
wifi-protection-enhanced-open = Ouvert amélioré (sans mot de passe, chiffré)
wifi-protection-enhanced-open-help = Aucun mot de passe n’est demandé, mais le trafic de chaque appareil est chiffré.
wifi-protection-wep = WEP (désuet)
wifi-protection-wep-help = Le WEP peut être cassé rapidement avec des outils gratuits. Si votre routeur offre le WPA2 ou le WPA3, passez-y.
wifi-protection-wpa = WPA (désuet)
wifi-protection-wpa-help = Le WPA est désuet. Si votre routeur offre le WPA2 ou le WPA3, passez-y.
wifi-protection-wpa2-personal = WPA2-Personnel
wifi-protection-wpa2-personal-help = Très répandu et solide avec un mot de passe Wi-Fi long et unique.
wifi-protection-wpa2-enterprise = WPA2-Entreprise
wifi-protection-wpa2-enterprise-help = Chaque personne se connecte avec son propre compte, comme au travail ou à l’école.
wifi-protection-wpa3-personal = WPA3-Personnel
wifi-protection-wpa3-personal-help = La norme actuelle pour les réseaux à la maison.
wifi-protection-wpa3-enterprise = WPA3-Entreprise
wifi-protection-wpa3-enterprise-help = La norme actuelle pour les réseaux de travail et d’école.
wifi-protection-other = Autre
wifi-protection-other-help = Le système a indiqué un type que Vestige ne décrit pas.
wifi-encryption-none = Aucun
wifi-encryption-wep = WEP (désuet)
wifi-encryption-tkip = TKIP (désuet)
wifi-encryption-ccmp = AES (CCMP)
wifi-encryption-gcmp = AES (GCMP)
wifi-encryption-other = Autre
error-open-link = La page n’a pas pu être ouverte dans votre navigateur Web.

## Bonnes pratiques

nav-practices = Bonnes pratiques
bp-intro = Une fois que Vestige a montré ce qui est exposé, ces outils, habitudes et sources officielles de confiance peuvent vous aider à le réduire. Vestige n’exécute, n’installe ni ne télécharge jamais rien à partir de cette page.
bp-how-title = Comment nous choisissons
bp-how-1 = Du logiciel libre chaque fois que possible, avec la licence indiquée.
bp-how-2 = Les audits de sécurité ou certifications publics sont indiqués; s’il n’y en a pas, nous le disons.
bp-how-3 = Maintenu : nous indiquons qui le maintient et la dernière version vue, avec sa date.
bp-how-4 = Aucune publicité, aucun lien d’affiliation, aucun commanditaire. Nous ne classons pas les entrées.
bp-how-5 = Des sources officielles canadiennes pour vos droits et pour la cybersécurité.
bp-how-6 = Chaque entrée indique les pages consultées et la date de vérification. Les choses changent : vérifiez de nouveau avant de vous y fier.
bp-cat-accounts = Comptes
bp-cat-browser = Navigateur
bp-cat-network = Réseau
bp-cat-messaging-email = Messagerie et courriel
bp-cat-devices = Appareils
bp-cat-phone-family = Téléphone et famille
bp-cat-checking-tools = Outils de vérification
bp-cat-rights-canada = Vos droits au Canada
bp-cat-learning = Pour apprendre
bp-cat-debloat = Allègement et confidentialité du système
bp-debloat-title = Avant de modifier votre système
bp-debloat-1 = Sauvegardez d’abord vos fichiers.
bp-debloat-2 = Créez un point de restauration (Windows) ou un instantané (Linux) pour pouvoir revenir en arrière.
bp-debloat-3 = Lisez tout script avant de l’exécuter, et n’exécutez jamais un script que vous n’avez pas examiné.
bp-debloat-4 = Ces outils modifient des réglages du système. Certains changements peuvent nuire aux mises à jour ou aux applications. Cette page ne vous dit de retirer aucune application en particulier.
bp-licence = Licence
bp-open-source = Logiciel libre
bp-open-source-yes = Oui
bp-open-source-partly = En partie
bp-open-source-no = Non
bp-open-source-not-applicable = Sans objet
bp-maintenance = Maintenance
bp-audit = Audits
bp-checked = Vérifié le { $date }
bp-sources = Pages consultées
bp-open = Ouvrir la page
bp-leave = Cela ouvre { $host } dans votre navigateur Web et quitte Vestige. Vestige ne fait lui-même aucune connexion.
bp-continue = Ouvrir dans mon navigateur
bp-cancel = Annuler
bp-opened = Envoyé à votre navigateur Web.
settings-export-json-button = Exporter en JSON
settings-export-json-note = Le fichier JSON suit un format documenté (vestige-export, version 1) pour que d’autres outils puissent le lire. Il masque toujours les adresses courriel et les noms d’utilisateur, ne contient jamais de mot de passe et n’ajoute les adresses des profils que si la case ci-dessus est cochée.
top-actions-title = Vos 3 actions prioritaires
top-actions-all-done = Toutes les étapes de votre plan d’action sont marquées comme réglées.
top-actions-open-plan = Ouvrir le plan d’action
trust-requests = { $count ->
        [0] Aucune demande envoyée pendant cette session
        [one] 1 demande envoyée pendant cette session
       *[other] { $count } demandes envoyées pendant cette session
    }
trust-help = Chaque demande envoyée par Vestige elle-même figure dans le registre réseau. Cliquez pour l’ouvrir.
profile-edit = Modifier
profile-done = Terminé
profile-folded = { $emails ->
        [one] { $emails } adresse courriel
       *[other] { $emails } adresses courriel
    } · { $usernames ->
        [one] { $usernames } nom d’utilisateur
       *[other] { $usernames } noms d’utilisateur
    }
start-title = Commencez ici
start-dismiss = Masquer
start-done = fait
start-step-profile = Ajoutez une adresse courriel ou un nom d’utilisateur à votre profil.
start-step-exposure = Appuyez sur « Vérifier mon exposition » pour chercher vos adresses courriel dans les fuites connues.
start-step-username = Vérifiez un nom d’utilisateur : « Vérifier mes noms d’utilisateur », ou « Vérifier ce nom d’utilisateur » sans l’enregistrer.
start-step-action = Ouvrez le plan d’action et marquez votre première étape comme réglée.

## Outil en ligne de commande (vestige)
cli-version = vestige { $version }
cli-hint-help = Lancez `vestige help` pour voir les commandes.
cli-error-no-command = Aucune commande donnée.
cli-error-unknown-command = Commande inconnue.
cli-error-unknown-option = Option inconnue.
cli-error-missing-value = L’option { $flag } demande une valeur.
cli-error-bad-value = La valeur de { $flag } n’est pas valide.
cli-error-not-for-command = L’option { $flag } ne s’applique pas à `{ $command }`.
cli-error-missing-number = Donnez le numéro affiché par `vestige profile` (1, 2, …).
cli-error-unexpected-argument = Argument inattendu. Les valeurs comme les adresses et les noms d’utilisateur sont lues sur l’entrée standard, jamais sur la ligne de commande.
cli-error-no-such-number = Aucune entrée ne porte ce numéro. Lancez `vestige profile` pour voir les numéros.
cli-consent-required = Confirmez d’abord que vous ne vérifierez que vos propres données : lancez `vestige consent` (ou acceptez dans l’application).
cli-notice-required = Chaque site verra une requête pour votre nom d’utilisateur. Pour continuer, relancez la commande avec --accept-notice.
cli-no-emails = Votre profil n’a aucune adresse courriel. Ajoutez-en une avec `vestige profile add-email` (l’adresse est lue sur l’entrée standard).
cli-no-usernames = Votre profil n’a aucun nom d’utilisateur. Ajoutez-en un avec `vestige profile add-username` (lu sur l’entrée standard).
cli-offline = Le mode hors ligne est activé : aucune recherche n’a été envoyée. Seulement les résultats enregistrés, s’il y en a.
cli-no-results = Rien n’a encore été vérifié. Lancez `vestige check`.
cli-storage-in-use = Les données de Vestige sont utilisées par l’application. Fermez la fenêtre de Vestige, puis réessayez.
cli-stdin-empty = Rien n’a été lu sur l’entrée standard.
cli-full-warning = Les détails complets sont affichés : vos adresses courriel, noms d’utilisateur et adresses de profil en entier. Gardez cette sortie privée.
cli-masked-note = Les adresses courriel et les noms d’utilisateur sont masqués. Ajoutez --full pour les afficher.
cli-incomplete = Certaines recherches n’ont pas pu se faire : ce résultat est incomplet. Il ne compte jamais comme propre.
cli-username-numbered = Nom d’utilisateur { $n } ({ $username })
cli-added = Ajouté : { $item }
cli-removed = Retiré : { $item }
cli-profile-empty = Votre profil est vide.
cli-status-profile = Profil : { $emails } adresse(s) courriel, { $usernames } nom(s) d’utilisateur.
cli-status-consent-yes = Engagement à ne vérifier que vos propres données : donné.
cli-status-consent-no = Engagement à ne vérifier que vos propres données : pas encore donné (lancez `vestige consent`).
cli-status-offline-on = Mode hors ligne : activé.
cli-status-offline-off = Mode hors ligne : désactivé.
cli-status-last-check = Dernière vérification : { $date }, score { $score } / 100 ({ $level }).
cli-status-never = Dernière vérification : aucune pour l’instant.
cli-consent-prompt = Tapez « oui » pour confirmer qu’il s’agit de vos propres données :
cli-consent-done = Merci. Vous pouvez maintenant lancer `vestige check`.
cli-consent-declined = Non confirmé. Rien n’a été enregistré.
cli-written = Écrit dans { $file }.
cli-file-exists = Ce fichier existe déjà. Ajoutez --force pour le remplacer.
cli-file-failed = Le fichier n’a pas pu être écrit.
cli-plan-empty = Aucune action à faire pour l’instant.
cli-plan-resolved = réglée
cli-requests-none = Requêtes envoyées : aucune.
cli-requests-title = Requêtes envoyées : { $count }.
cli-requests-purpose = { $purpose } : { $count } requêtes vers { $hosts } hôtes.
cli-check-running = Vérification de { $count } adresse(s) courriel…
cli-check-usernames-running = Vérification de { $count } nom(s) d’utilisateur sur { $sites } sites Web. Cela prend quelques minutes…
cli-conn-row = { $name } : { $tag }. Internet : { $internet }, réseau local : { $local }.
cli-help-intro = Vestige vérifie votre propre exposition en ligne et vous dit quoi faire. Mêmes données et mêmes règles que l’application.
cli-help-usage = Utilisation :
cli-help-commands = Commandes :
cli-help-status = Nombre d’entrées du profil, dernière vérification et score
cli-help-profile = Vos adresses courriel et noms d’utilisateur (masqués)
cli-help-profile-add-email = Ajouter une adresse courriel (lue sur l’entrée standard)
cli-help-profile-add-username = Ajouter un nom d’utilisateur (lu sur l’entrée standard)
cli-help-profile-remove-email = Retirer l’adresse courriel numéro n
cli-help-profile-remove-username = Retirer le nom d’utilisateur numéro n
cli-help-consent = Confirmer que vous ne vérifierez que vos propres données
cli-help-check = Vérifier votre exposition maintenant (envoie des recherches) et afficher le rapport
cli-help-report = Afficher le dernier rapport (rien n’est envoyé)
cli-help-plan = Afficher votre plan d’action (rien n’est envoyé)
cli-help-connections = Quels programmes de cet ordinateur sont connectés (en direct, jamais enregistré)
cli-help-generate = Créer un mot de passe aléatoire (affiché une fois, jamais enregistré)
cli-help-help = Afficher cette aide
cli-help-version = Afficher la version
cli-help-options = Options :
cli-help-opt-lang = Langue de la sortie (par défaut : celle de l’application, sinon l’anglais)
cli-help-opt-quiet = Ni progression ni résumé des requêtes sur la sortie d’erreur
cli-help-opt-full = Afficher les adresses et noms d’utilisateur en entier (avec un avertissement)
cli-help-opt-json = Sortie JSON (rapport : le format d’exportation de l’application)
cli-help-opt-output = Écrire dans un fichier; un fichier existant n’est remplacé qu’avec --force
cli-help-opt-fail-on = Quitter avec le code 3 si le score atteint ce niveau ou plus
cli-help-opt-offline = Aucune recherche : résultats enregistrés seulement
cli-help-opt-password-stdin = Vérifier aussi un mot de passe, lu sur l’entrée standard
cli-help-opt-usernames = Vérifier aussi vos noms d’utilisateur sur des sites Web publics
cli-help-opt-length = Longueur du mot de passe (20 par défaut)
cli-help-opt-kinds = Exclure les majuscules, les chiffres ou les symboles
cli-help-opt-look-alikes = Exclure O, 0, l, 1 et I
cli-help-exit = Codes de sortie :
cli-help-exit-0 = Terminé
cli-help-exit-1 = Erreur inattendue
cli-help-exit-2 = Ligne de commande ou valeur non valide
cli-help-exit-3 = Score égal ou supérieur à --fail-on
cli-help-exit-4 = Incomplet : certaines recherches n’ont pas pu se faire, ou rien n’a encore été vérifié
cli-help-exit-5 = Données non disponibles (application ouverte, clé manquante) ou engagement requis
cli-help-privacy = Seul votre propre profil est utilisé (au plus 10 adresses et 10 noms d’utilisateur). La sortie est masquée sauf si vous ajoutez --full. Les recherches ne vont qu’aux services listés dans le journal réseau de Vestige.

## Mode simple v2 (docs/design/simple-mode-v2.md) : premier lancement, accueil, Pourquoi?, mon plan
how-it-works-title = Comment fonctionne Vestige
firstrun-welcome-title = Vérifiez vos propres renseignements
firstrun-welcome-body = Vestige cherche votre adresse courriel dans les fuites de données connues et vous dit quoi faire. Vos résultats restent sur cet ordinateur.
firstrun-agree = Ce sont mes propres renseignements. Je ne vérifierai pas d’autres personnes.
firstrun-email-title = Quelle est votre adresse courriel?
firstrun-email-label = Adresse courriel
firstrun-what-sent = Vestige pose la question à un service de fuites (XposedOrNot) pour cette adresse. Rien d’autre n’est envoyé.
firstrun-password-link = Vérifier aussi un mot de passe (facultatif)
firstrun-password-label = Mot de passe à vérifier
firstrun-password-note = Seule une petite partie d’une copie brouillée est envoyée. Jamais le mot de passe.
simple-check = Vérifier
simple-checking = Vérification… Cela prend quelques secondes.
simple-ready-title = Prêt à vérifier vos adresses courriel
simple-result-low = Bonne nouvelle : peu de vos renseignements circulent.
simple-result-medium = Une partie de vos renseignements a fuité. Quelques étapes vont aider.
simple-result-high = Vos renseignements ont fuité à plusieurs endroits. Commençons par le plus important.
simple-result-none = Votre adresse n’a pas été trouvée dans les fuites connues.
simple-result-incomplete = Nous n’avons pas pu tout vérifier. Réessayez plus tard. Ce n’est pas un résultat propre.
simple-status-unknown = Non vérifié
simple-why = Pourquoi?
simple-why-score = Votre score : { $score } sur 100
simple-password-leaked = Ce mot de passe était dans une fuite. Changez-le partout où vous l’utilisez.
simple-password-fine = Ce mot de passe n’a pas été trouvé dans les fuites connues.
simple-next-step = Votre prochaine étape
simple-show-me = Me montrer comment
simple-all-done = Vous avez fait toutes les étapes. Vérifiez de nouveau dans quelques mois.
simple-check-again = Vérifier de nouveau
simple-profile-line = Adresses vérifiées : { $emails }
simple-change = Modifier
simple-username-card = Vérifier aussi un nom d’utilisateur
simple-past-checks = Voir les vérifications passées
simple-nav-home = Accueil
simple-nav-plan = Mon plan
simple-plan-title = Mon plan
simple-plan-progress = { $done } sur { $total } faites
simple-done = C’est fait
simple-not-done = Pas encore fait
simple-help-link = Page d’aide officielle
simple-go-home = Aller à l’accueil pour vérifier

## Mode simple v2, lot B : les autres pages, filtres avancés, texte plus gros
simple-nav-history = Vérifications passées
simple-nav-computer = Mon ordinateur
simple-nav-generator = Créer un mot de passe
simple-nav-learn = Apprendre
simple-nav-ledger = Demandes envoyées
simple-trust-requests = { $count ->
    [0] Vestige n’a encore rien envoyé.
    [one] Vestige a envoyé 1 demande depuis son ouverture.
   *[other] Vestige a envoyé { $count } demandes depuis son ouverture.
}
simple-requests-count = { $count ->
    [one] 1 demande
   *[other] { $count } demandes
}
simple-history-title = Vérifications passées
simple-trend-better = Mieux que la dernière fois.
simple-trend-worse = Moins bien que la dernière fois. Votre plan montre quoi faire.
simple-trend-same = Comme la dernière fois.
simple-back-home = Retour à l’accueil
simple-where-top = La plupart des connexions vont vers : { $countries }.
simple-where-none = Aucune connexion à Internet en ce moment.
simple-wifi-fine = Votre Wi-Fi est protégé par un mot de passe.
simple-wifi-open = Votre Wi-Fi n’a pas de mot de passe. Les gens à proximité pourraient voir ce que vous envoyez.
simple-other-programs = Autres programmes ({ $count })
simple-length-short = Court
simple-length-normal = Normal
simple-length-long = Long
simple-another = En faire un autre
simple-topic-count = { $count ->
    [one] { $count } conseil
   *[other] { $count } conseils
}
simple-all-topics = Tous les sujets
simple-username-found = { $count ->
    [0] Trouvé sur aucun site.
    [one] Trouvé sur 1 site. Est-ce vous?
   *[other] Trouvé sur { $count } sites. Est-ce vous?
}
simple-username-not-checked = { $count ->
    [one] Non vérifié sur { $count } site. Ce n’est pas un résultat propre.
   *[other] Non vérifié sur { $count } sites. Ce n’est pas un résultat propre.
}
simple-save-report = Enregistrer mon rapport (PDF)
settings-bigger-text = Texte plus gros
settings-bigger-text-help = Agrandit tout le texte, dans les deux affichages.
filter-all = Tous
filter-no-match = Rien ne correspond à ces filtres.
history-filter = Filtrer par niveau
plan-filter = Afficher les étapes
plan-filter-to-do = À faire
plan-filter-done = Faites
conn-search = Chercher un programme
conn-filter-tag = Filtrer par type
conn-filter-reach = Filtrer par destination
conn-filter-system = Système
conn-filter-internet = Internet
conn-filter-local = Réseau local
ledger-search = Chercher un hôte
ledger-filter-purpose = Filtrer par raison
bp-search = Chercher
bp-filter-category = Filtrer par section
bp-filter-open-source = Code source ouvert seulement
sites-search = Chercher un site
simple-computer-fine = Tout semble normal.
simple-computer-look = { $count ->
    [one] { $count } programme mérite un coup d’œil. Cela ne veut pas dire qu’il est dangereux.
   *[other] { $count } programmes méritent un coup d’œil. Cela ne veut pas dire qu’ils sont dangereux.
}
