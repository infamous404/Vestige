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

factor-exposed-data-help = Les types de données trouvées dans des fuites. Les mots de passe, les données de banque et les pièces d’identité pèsent le plus.
factor-exposed-password-help = Si un mot de passe que vous avez vérifié figure dans des listes de fuites connues. Seule une petite partie d’une empreinte brouillée de ce mot de passe quitte votre ordinateur. Jamais le mot de passe.
factor-recency-help = Les fuites récentes comptent plus : leurs données sont plus neuves et plus utiles aux fraudeurs.
factor-breach-count-help = Chaque fuite où est votre courriel ajoute des points, et chaque fuite de plus un peu moins. Les listes de fuites circulent chez les fraudeurs pendant des années.
factor-public-profiles-help = Les profils publics trouvés sous vos noms d’utilisateur, une fois cette recherche faite.

note-factor-capped = Compté jusqu’à { $cap } points au plus pour ce groupe.
note-total-capped = Le score est plafonné à 100.

## Fuites non vérifiées (toujours affichées, comptées pour moitié)

breach-unverified = { $name } (non vérifiée)
note-unverified-breach = Cette fuite n’est pas vérifiée : elle compte pour la moitié des points.
note-unverified-only = Ce constat ne provient que de fuites non vérifiées : il compte pour la moitié des points.

## Raisons : types de données exposées

reason-data-passwords = Des mots de passe, indices ou réponses de sécurité liés à votre courriel figurent dans { $count ->
        [one] une fuite
       *[other] { $count } fuites
    } ({ $breaches }). Les fraudeurs essaient ces mots de passe sur d’autres sites.
reason-data-financial = Des données de paiement ou de banque figurent dans { $count ->
        [one] une fuite
       *[other] { $count } fuites
    } ({ $breaches }). Elles peuvent servir à la fraude.
reason-data-government-id = Un numéro d’identité officiel (NAS, passeport ou permis de conduire, par exemple) figure dans { $count ->
        [one] une fuite
       *[other] { $count } fuites
    } ({ $breaches }). C’est une pièce clé du vol d’identité.
reason-data-sensitive = Des données privées (santé ou messages, par exemple) figurent dans { $count ->
        [one] une fuite
       *[other] { $count } fuites
    } ({ $breaches }). Elles peuvent servir au chantage ou à des arnaques ciblées.
reason-data-phone = Votre numéro de téléphone figure dans { $count ->
        [one] une fuite
       *[other] { $count } fuites
    } ({ $breaches }). Attendez-vous à de faux appels et à de faux textos.
reason-data-address = Votre adresse postale figure dans { $count ->
        [one] une fuite
       *[other] { $count } fuites
    } ({ $breaches }). Elle rend les arnaques plus crédibles et aide la fraude par la poste.
reason-data-birth-date = Votre date de naissance figure dans { $count ->
        [one] une fuite
       *[other] { $count } fuites
    } ({ $breaches }). Elle sert souvent à prouver qui vous êtes.
reason-data-name = Votre nom figure dans { $count ->
        [one] une fuite
       *[other] { $count } fuites
    } ({ $breaches }). Il rend les faux courriels plus personnels et crédibles.
reason-data-username = Un de vos noms d’utilisateur figure dans { $count ->
        [one] une fuite
       *[other] { $count } fuites
    } ({ $breaches }). Il peut relier vos comptes d’un site à l’autre.
reason-data-location = Votre adresse Internet ou votre position figure dans { $count ->
        [one] une fuite
       *[other] { $count } fuites
    } ({ $breaches }). Elle montre à peu près où vous êtes.

## Raisons : vérification du mot de passe (Pwned Passwords)

reason-password-exposed = Un mot de passe que vous avez vérifié figure { $count ->
        [one] une fois
       *[other] { $countText } fois
    } dans des listes de fuites connues. Cessez de l’utiliser partout.
reason-password-common = Un mot de passe que vous avez vérifié figure { $countText } fois dans des listes de fuites connues. C’est l’un des premiers que les fraudeurs essaient. Cessez de l’utiliser partout.

## Raisons : âge et nombre de fuites

reason-recent-under-1-year = La fuite { $breach } ({ $date }) date de moins d’un an. Les données récentes sont les plus utiles aux fraudeurs.
reason-recent-1-to-2-years = La fuite { $breach } ({ $date }) date d’un à deux ans. Ses données sont encore assez neuves pour servir.
reason-recent-2-to-4-years = La fuite { $breach } ({ $date }) date de deux à quatre ans. Une partie des données peut encore être exacte.
reason-recent-4-to-8-years = La fuite { $breach } ({ $date }) date de quatre à huit ans. Les vieilles données comptent moins, mais elles circulent encore.
reason-breach-listed = Votre courriel figure dans la fuite { $breach } ({ $date }).

## Raisons : profils publics (étape 4)

reason-profile-public = Un profil public sous votre nom d’utilisateur a été trouvé sur { $site }.
reason-profile-sensitive = Un profil public sur { $site } pourrait révéler des choses privées sur vous.

## Coquille de l’application

loading = Chargement…
skip-link = Passer au contenu principal
preview-banner = Aperçu dans le navigateur : rien n’est enregistré et aucune recherche n’est faite.
test-data-banner = Dossier de test : cette fenêtre n’ouvre pas vos vraies données Vestige.
webview-notice-title = À propos de WebView2, le moteur de la fenêtre
webview-notice-body = La fenêtre de Vestige utilise WebView2. C’est une pièce de Windows, faite par Microsoft. Vestige n’envoie rien à Microsoft et ne donne rien à envoyer à WebView2. Mais WebView2 peut envoyer ses données de diagnostic à Microsoft. Cela dépend de vos réglages Windows.
webview-notice-tip = Si vous voulez : dans Windows, ouvrez Paramètres > Confidentialité et sécurité > Diagnostics et commentaires. Coupez les données en option. Seules les données requises partiront. (Noms de menus non vérifiés sur un Windows en français : ils peuvent un peu changer.)
webview-notice-dismiss = J’ai compris
error-save = Un problème est survenu pendant l’enregistrement. Réessayez.
error-load = Un élément n’a pas pu être lu sur cet ordinateur. Fermez Vestige et rouvrez-le. Si le problème reste, il peut manquer des résultats à l’écran.
error-dismiss = Fermer
lang-label = Langue
lang-fr = Français
lang-en = English
theme-label = Thème
theme-dark = Sombre
theme-light = Clair

## Consentement (premier lancement)

consent-title = Avant de commencer
consent-intro = Vestige vous aide à vérifier votre propre exposition en ligne : les fuites de données qui contiennent votre courriel, si un mot de passe que vous utilisez a fuité et les profils publics qui utilisent vos noms d’utilisateur.
consent-own-only = Utilisez-le pour vous seulement. Chercher sur d’autres gens sans leur accord peut être illégal. C’est aussi contre le but de cet outil.
consent-local = Tout reste sur cet ordinateur, chiffré. Aucun compte, aucun pistage. Vestige ne contacte des services de recherche que lorsque vous lancez une vérification.
consent-checkbox = Ce sont mes propres données. Je vérifierai seulement des renseignements qui m’appartiennent.
consent-continue = Continuer

## Visite guidée (premier lancement)

walkthrough-1-title = Bienvenue dans Vestige
walkthrough-1-body = Voyez où vos renseignements ont fui et obtenez un plan clair pour réduire ce qui est exposé.
walkthrough-2-title = Ce que vous inscrivez
walkthrough-2-body = Vos adresses courriel, vos noms d’utilisateur et, si vous le voulez, un mot de passe à vérifier. Le mot de passe n’est jamais gardé.
walkthrough-3-title = Ce qui quitte votre ordinateur
walkthrough-3-body = Une vérification envoie chaque courriel à XposedOrNot pour chercher les fuites. Pour un mot de passe, seuls les 5 premiers signes de son empreinte partent, jamais le mot de passe. La recherche par nom est à part et au choix. Elle demande à quelques centaines de sites s’il y a un profil public à votre nom. Chaque site voit la demande. Vos résultats restent ici, chiffrés.
walkthrough-4-title = Votre score et votre plan
walkthrough-4-body = Vous obtenez un score de 0 à 100 qui explique chaque point. Vous avez aussi des étapes en ordre pour réduire ce qui est exposé.

## Navigation

nav-label = Navigation principale
nav-menu = Menu
nav-settings = Paramètres
nav-group-check = Vérifier
nav-group-tools = Outils

## Tableau de bord

dashboard-new-scan = Vérifier mon exposition
card-score-title = Score de risque
card-score-empty = Aucun score pour l’instant
card-summary-title = Résumé du rapport
card-key-exposures = Principales expositions
card-profiles-title = Profils trouvés

## Problèmes de stockage

storage-error-title = Impossible d’ouvrir vos données Vestige
storage-error-key-missing = La clé qui ouvre vos données manque dans le Gestionnaire d’identification de Windows. Sans elle, on ne peut pas ouvrir les données.
storage-error-key-missing-linux = La clé qui ouvre vos données manque dans votre trousseau (Secret Service, comme GNOME Keyring ou KWallet). Sans elle, on ne peut pas ouvrir les données.
storage-error-wrong-key = La clé du Gestionnaire d’identification de Windows ne va pas avec vos données.
storage-error-wrong-key-linux = La clé de votre trousseau (Secret Service) ne va pas avec vos données.
storage-error-keychain = Vestige n’a pas pu ouvrir le Gestionnaire d’identification de Windows. C’est là qu’il garde sa clé.
storage-error-keychain-linux = Vestige n’a pas pu joindre de trousseau (Secret Service). C’est là qu’il garde sa clé sous Linux. Lancez le trousseau de votre bureau (GNOME Keyring ou KWallet), ou ouvrez une session, puis réessayez. Vestige ne met jamais la clé dans un simple fichier.
storage-error-too-new = Vos données viennent d’une version plus neuve de Vestige. Mettez Vestige à jour.
storage-error-other = Vestige n’a pas pu ouvrir son dossier de données.
storage-error-help = Rien n’a été supprimé.

## Jauge et niveaux

level-badge-low = Risque faible
level-badge-medium = Risque moyen
level-badge-high = Risque élevé
gauge-label = Score de risque : { $score } sur 100, { $level }.

## Tableau de bord, états vides

dashboard-view-plan = Voir le plan d’action
plan-eyebrow = Plan d’action
plan-title = Réduisez votre exposition, étape par étape
plan-empty = Votre plan d’action viendra ici après votre première vérification.
history-empty = Aucun résultat pour l’instant. Chaque vérification ajoute une ligne ici.
action-resolved = Résolu

## Paramètres

settings-appearance = Apparence
settings-theme-help = Le thème sombre est utilisé par défaut.
settings-language-help = Vestige est offert en entier en français et en anglais.
settings-privacy = Confidentialité et stockage
settings-encrypted = Vos données restent sur cet ordinateur seulement, dans une base de données chiffrée ({ $cipher }).
settings-key-location = La clé qui chiffre vos données est dans le Gestionnaire d’identification de Windows, jamais dans un fichier.
settings-key-location-linux = La clé qui chiffre vos données est dans votre trousseau (Secret Service : GNOME Keyring ou KWallet), jamais dans un fichier.
settings-no-telemetry = Aucun compte et aucune télémétrie. Vestige ne joint un service de recherche que quand vous lancez une vérification.
settings-data = Vos données
settings-delete-all = Supprimer toutes mes données
settings-delete-all-body = Supprime tout ce que Vestige garde ici. Cela veut dire votre profil, vos résultats, vos vieux résultats, vos recherches et vos choix. Supprime aussi ses deux clés du Gestionnaire d’identification Windows.
settings-delete-all-body-linux = Supprime tout ce que Vestige garde ici. Cela veut dire votre profil, vos résultats, vos vieux résultats, vos recherches et vos choix. Supprime aussi ses deux clés de votre trousseau (Secret Service).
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
storage-reset-body = Si vous n’avez plus besoin des vieilles données, Vestige peut les supprimer avec leur clé. Puis il repart avec une base de données vide. C’est irréversible.
storage-reset-confirm = Je comprends que mes données Vestige sur cet ordinateur seront supprimées.
storage-reset-button = Effacer ces données et repartir à zéro
storage-reset-failed = Les données n’ont pas pu être remises à zéro. Fermez Vestige et réessayez.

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
summary-password-exposed = Un mot de passe que vous avez vérifié apparaît { $countText } fois dans des listes de fuites. Changez-le partout où vous l’utilisez.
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
summary-emails-not-checked = Vos adresses courriel n’ont pas encore été vérifiées. Utilisez « Vérifier » sur l’accueil.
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

profile-email-placeholder = nom@example.com
profile-add = Ajouter
profile-remove = Retirer { $item }
profile-username-placeholder = utilisateur_exemple
profile-password-help = Jamais gardé. Seule une petite partie d’une empreinte brouillée de ce mot de passe quitte votre ordinateur. Jamais le mot de passe.
error-invalid-email = Cette adresse courriel n’est pas valide.
error-invalid-username = Un nom d’utilisateur compte de 1 à 64 caractères, sans espaces.
error-already-added = Cet élément est déjà dans votre profil.
error-profile-full = Votre profil est plein (10 au plus). Vestige vérifie une seule personne : retirez une entrée pour en ajouter une autre.
error-no-emails = Ajoutez d’abord une adresse courriel.
error-scan-in-progress = Une vérification est déjà en cours.
error-storage = Le stockage local n’est pas disponible.
error-internal = Ça n’a pas marché. Réessayez.
scan-running = Vérification en cours…
scan-running-body = Vérification de { $count ->
        [one] votre adresse
       *[other] vos { $count } adresses
    } avec XposedOrNot. Cela prend quelques secondes.
scan-checked-at = Vérifié le { $when }
offline-banner = Le mode hors ligne est activé. Rien n’est cherché : les résultats viennent de ce qui est gardé sur cet ordinateur.
demo-banner = Mode démo : ces résultats sont des exemples inventés, pour les captures d’écran. Rien n’est cherché et vos données ne sont pas montrées.
degraded-title = Certains résultats n’ont pas pu être mis à jour
outcome-offline = { $email } : mode hors ligne, le résultat enregistré le { $when } est donc affiché.
outcome-offline-none = { $email } : mode hors ligne, et aucun résultat n’a encore été enregistré.
outcome-limited = { $email } : la limite par heure de XposedOrNot est atteinte, alors le résultat gardé le { $when } est affiché. Après { $retry }, vérifiez de nouveau pour le mettre à jour.
outcome-limited-none = { $email } : la limite par heure de XposedOrNot est atteinte, et rien n’a encore été gardé. Après { $retry }, vérifiez de nouveau.
outcome-down = { $email } : XposedOrNot ne répond pas, le résultat enregistré le { $when } est donc affiché.
outcome-down-none = { $email } : XposedOrNot ne répond pas et aucun résultat n’a encore été enregistré. Réessayez plus tard.
password-outcome-offline = Le mot de passe n’a pas été vérifié : le mode hors ligne est activé.
password-outcome-limited = Le mot de passe n’a pas pu être vérifié : trop de demandes. Après { $retry }, vérifiez de nouveau.
password-outcome-down = Le mot de passe n’a pas pu être vérifié : Pwned Passwords n’a pas répondu.
why-title = Pourquoi ce score
why-factor-points = { $points } sur { $cap } points
why-intro = Chaque point vient d’un constat plus bas. Chaque constat de plus dans un groupe compte un peu moins.

## Attribution (partout où des résultats sont affichés)

attribution-xon = Données de fuites : XposedOrNot (xposedornot.com)
attribution-pwned = Vérification du mot de passe : Pwned Passwords (haveibeenpwned.com)
attribution-notice = Vestige est gratuit pour un usage personnel, et son code est libre (Apache-2.0). Les données de fuites proviennent de XposedOrNot, dont les conditions exigent une licence de XposedOrNot pour toute utilisation commerciale de leurs données. Le fournisseur de données sur les fuites peut être remplacé.

## Paramètres : hors ligne et démo

settings-modes = Modes
settings-offline = Mode hors ligne
settings-offline-help = Aucune recherche. Les vérifications se font avec les résultats gardés sur cet ordinateur.
settings-username-check = Vérification des noms d’utilisateur
settings-host-sites = Vérifier aussi les sites qui affichent le nom d’utilisateur dans leur adresse
settings-host-sites-help = Désactivé par défaut. Certains sites donnent à chaque membre une adresse comme nomdutilisateur.example.com.
settings-host-sites-warning = { $count } sites de la liste marchent ainsi. Si vous activez ceci, d’autres verront votre nom d’utilisateur quand Vestige vérifie ces sites. Par exemple votre service DNS (souvent votre fournisseur Internet), ou qui regarde votre réseau. Cette partie d’une adresse Web n’est pas chiffrée. Vestige utilise le DNS de votre système. Il n’a pas de DNS chiffré à lui. Un RPV (VPN) avec son propre DNS protège le mieux.
settings-demo = Mode démo
settings-demo-help = Montre l’exemple inventé « Typique » au lieu de vos résultats, pour les captures d’écran.
settings-attribution = Sources de données

## Tableau de bord : vérification des noms d’utilisateur

profiles-cancel = Annuler
profiles-about = Vestige cherche un profil public sous chaque nom d’utilisateur sur { $sites } sites Web de la liste WhatsMyName. Seules des pages de profil publiques sont demandées, sans connexion ni mot de passe.
profiles-archived = Le projet WhatsMyName a pris fin le 2026-11-09, certaines détections vieilliront donc peu à peu.
notice-title = Avant la première vérification des noms d’utilisateur
notice-body = Pour chaque nom d’utilisateur, Vestige demandera une page de profil publique à { $sites } sites Web. Les demandes partent de votre connexion Internet. Chaque site verra que votre adresse Internet a demandé ce nom.
notice-body-2 = Aucun mot de passe ni compte n’est utilisé. Vestige ne tente jamais de passer les tests anti-robots comme les CAPTCHA. Une vérification prend quelques minutes, et vous pouvez l’arrêter quand vous voulez.
notice-confirm = Je comprends que chaque site verra une demande pour mon nom d’utilisateur.
notice-start = Lancer la vérification
notice-cancel = Pas maintenant
progress-title = Vérification des sites…
progress-count = { $done } vérifications sur { $planned } effectuées
progress-outcomes = Trouvés jusqu’ici : { $found } · Incertains : { $uncertain }
profiles-checked = Vérifié le { $when } · { $sites } sites par nom d’utilisateur
profiles-stopped-cancelled = La vérification a été arrêtée avant la fin. Les sites non vérifiés ne comptent ni comme trouvés ni comme sans résultat.
profiles-stopped-offline = La vérification s’est arrêtée, car le mode hors ligne a été mis en marche. Les sites non vérifiés ne comptent ni comme trouvés ni comme sans résultat.
profiles-none-found = Aucun profil public n’a été confirmé pour vos noms d’utilisateur.
profiles-possible-match = Peut-être vous. Vérifiez que ce profil est bien le vôtre, car quelqu’un d’autre peut avoir le même nom d’utilisateur.
profiles-risk-title = Pourquoi c’est important
profiles-risk-public = Les profils publics aident à relier vos comptes et à en savoir plus sur vous. Cela rend les arnaques ciblées plus crédibles.
profiles-risk-sensitive = Ce site est dans une catégorie sensible. Le simple fait d’y avoir un profil peut révéler des choses privées.
profiles-steps-title = Ce que vous pouvez faire
profiles-step-generic = Allez dans les réglages de confidentialité de ce compte et limitez ce que le profil montre à tous. Cherchez la page d’aide du site. Vestige n’a pas de guide vérifié pour ce site, alors il ne montre aucun chemin de menu.
profiles-step-generic-delete = Si vous n’utilisez plus ce compte, supprimez-le : un vieux compte peut quand même laisser fuir des données. La page d’aide du site dit comment faire.
profiles-url = Adresse du profil
profiles-sensitive-tag = Sensible
profiles-uncertain-title = { $count ->
        [one] Un site n’a pas pu être vérifié de façon fiable
       *[other] { $count } sites n’ont pas pu être vérifiés de façon fiable
    }
profiles-uncertain-help = Ils ne comptent ni comme trouvés ni comme sans résultat. Ils n’ajoutent aucun point. Le site peut bloquer les demandes d’un logiciel, demander d’aller moins vite, ou avoir changé.
profiles-all = Tous
profile-group-social = Réseaux sociaux
profile-group-professional = Professionnels
profile-group-hobbies = Jeux et loisirs
profile-group-sensitive = Sensibles
profile-group-other = Autres
uncertain-blocked = Le site refuse les vérifications d’un logiciel (demande bloquée ou page anti-robots). Vestige ne tente jamais de passer outre.
uncertain-rate-limited = Le site a demandé de ralentir
uncertain-unreachable = Aucune réponse utile : le site a mis trop de temps, ne répondait pas ou a eu une erreur de serveur.
uncertain-unexpected = Le site a répondu, mais pas comme la liste le prévoit. Il a sans doute changé depuis la dernière mise à jour de la liste (archivée).
uncertain-ambiguous = La réponse correspondait à la fois à « trouvé » et à « introuvable ».
uncertain-redirected = Le site a envoyé Vestige vers une autre page, souvent une page de connexion ou d’accueil. Vestige ne la suit pas.
skipped-not-applicable = Non demandé : ce nom d’utilisateur ne peut pas figurer dans l’adresse de ce site.
skipped-username-in-host = Non demandé : ce site met le nom d’utilisateur au début de son adresse Web. C’est coupé par défaut (Paramètres).
skipped-not-reached = Non demandé : la vérification s’est arrêtée avant ce site.
once-help = Aucun courriel ni profil nécessaire. Chaque site de la liste voit une demande pour ce nom. Le résultat reste sur cette page seulement. Il n’est pas gardé, pas mis dans votre historique et ne change pas votre score.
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
profiles-host-sites-on = La recherche par nom va aussi sur les sites qui mettent ce nom dans leur adresse. Votre fournisseur Internet et votre réseau peuvent voir le nom pour ces sites. Vous pouvez couper cette option dans les Paramètres.
profiles-list-technical = Liste : { $dataset }. Entrées que Vestige n’utilise jamais : { $broken } marquées brisées, { $post } demandent l’envoi d’un formulaire, { $headers } demandent des témoins ou des en-têtes particuliers, { $http } non chiffrées, { $challenge } derrière un mur anti-robots.
display-label = Niveau de détail
display-simple = Simple
display-advanced = Avancé
settings-display-help = Simple parle clairement et montre les choses les plus utiles à faire. Avancé ajoute des détails techniques. Ce choix change seulement ce que vous voyez.
why-weights-version = Pondérations du score, version { $version }. La méthode est décrite dans docs/scoring.md, dans le code source de Vestige.
confidence-confirmed = confirmé
confidence-unverified = non vérifié
plan-step-key = Clé de l’étape : { $key }
history-none = aucun
history-row-technical = Pondérations version { $version } · Fuites : { $breaches } · Sites : { $sites }
settings-export-schema = Format, dans le code source de Vestige : docs/export-format.md; schéma : docs/schema/vestige-export-v1.schema.json.
sites-http-status = HTTP { $code }
sites-approximate = Approximatif, jamais une preuve. Un profil trouvé sous ce nom peut être à quelqu’un d’autre. Un site peut aussi avoir changé depuis que la liste a été faite.
attribution-wmn = Liste des sites : WhatsMyName, par Micah Hoffman et ses contributeurs (CC BY-SA 4.0), version finale du 2026-11-09
error-no-usernames = Ajoutez d’abord au moins un nom d’utilisateur.
error-notice-required = Veuillez d’abord confirmer l’avis.
error-offline = Le mode hors ligne est activé. Désactivez-le dans les paramètres pour lancer une vérification.
profiles-new-usernames = Certains noms d’utilisateur ont été ajoutés après cette vérification. Ils n’ont pas encore été vérifiés.

## Plan d’action (étape 5)

plan-intro = Des étapes tirées de vos derniers résultats, les plus importantes d’abord. Marquer une étape comme faite ne change pas votre score : seule une nouvelle vérification peut montrer un changement.
plan-progress = { $done } étapes faites sur { $total }
plan-no-steps = Vos derniers résultats ne demandent rien à faire.
plan-demo = Mode démo : étapes tirées du faux exemple. Les étapes faites ne sont pas enregistrées.
plan-mark-resolved = Marquer comme faite
plan-mark-unresolved = Marquer comme non faite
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
step-breach-generic-3 = Vérifiez les connexions récentes et les appareils ou applis liés.
step-breach-generic-4 = Si vous n’utilisez plus le compte, supprimez-le.
step-breach-generic-note = Vestige n’a pas encore de guide pour { $service }, alors ce sont des étapes de base. Cherchez-les dans les réglages ou les pages d’aide du service.
step-profile-title = Vérifiez votre profil { $site }
step-profile-body = Un profil public sur { $site } correspond à l’un de vos noms d’utilisateur ({ $username }). S’il est à vous, vérifiez ce qu’il montre publiquement, et supprimez-le si vous ne l’utilisez plus. S’il n’est pas à vous, il n’y a rien à faire.
step-profile-body-sensitive = Un profil public sur { $site }, un site sensible, correspond à l’un de vos noms d’utilisateur ({ $username }). S’il est à vous, pensez à le masquer ou à le supprimer, car son existence seule peut révéler des renseignements privés. S’il n’est pas à vous, il n’y a rien à faire.
step-profile-url = Adresse du profil
card-guide-title = Étapes chez { $service }
card-unverified = Non vérifié
card-unverified-help = Aucune page d’aide officielle en français ne confirme cette étape. Les noms de menus viennent de la page en anglais et peuvent changer un peu à l’écran. Suivez-la avec soin.
card-menus-change = Les menus changent souvent. Si une étape ne correspond pas à ce que vous voyez, voyez la page d’aide officielle plus bas.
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
history-intro = Chaque vérification ajoute une entrée : le score, le niveau, la date, et le nom des fuites et des sites trouvés. Aucune adresse courriel, aucun nom d’utilisateur, aucune adresse de profil et aucun mot de passe n’est conservé dans l’historique. Les entrées sont supprimées automatiquement après { $months } mois.
history-demo = Mode démo : un historique fictif pour les captures d’écran. Rien ici ne vous appartient.
history-trend-title = Tendance
history-trend-one = Un seul résultat pour l’instant. La tendance viendra après la prochaine vérification.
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
settings-export-body = Met vos derniers résultats dans un fichier PDF, dans votre dossier Téléchargements. Le fichier est fait ici ; rien n’est envoyé ailleurs.
settings-export-warning = Ce fichier est sensible : il dit où vos données ont fui et quels comptes sont à risque. Il n’est pas chiffré. Gardez-le en lieu sûr. Ne l’envoyez pas par courriel ni par clavardage. Effacez-le quand vous n’en avez plus besoin.
settings-export-full = Mettre mes adresses courriel et les adresses de mes profils en entier (cachées par défaut)
settings-export-button = Exporter en PDF
settings-export-saved = Enregistré dans votre dossier Téléchargements sous le nom
settings-data-profile = Vos adresses courriel, vos noms d’utilisateur et vos numéros de téléphone, jusqu’à ce que vous les retiriez. En retirer un efface aussi ses résultats.
settings-data-latest = Vos derniers résultats en entier, jusqu’à la prochaine vérification.
settings-data-history = Une entrée d’historique par vérification (score, date, nom des fuites et des sites), pendant 24 mois.
settings-data-lookups = Les recherches de fuites gardées 30 jours, pour quand le service ne répond pas.
settings-data-password = Un mot de passe que vous vérifiez n’est jamais enregistré.
settings-data-traffic = Trafic : un résumé par jour et le nom des programmes, seulement si vous les avez activés.
settings-delete-all-note = Le cache de la fenêtre (WebView2) est effacé quand Vestige se ferme, et encore avant qu’il ne s’ouvre. Puis Vestige repart comme la première fois, avec une base de données vide. Les PDF que vous avez faits sont à vous : effacez-les vous-même.
settings-delete-all-note-linux = Puis Vestige repart comme la première fois, avec une base de données vide. Les PDF que vous avez faits sont à vous : effacez-les vous-même.
settings-delete-all-confirm = Je comprends que cela supprime tout ce que Vestige a gardé, et qu’on ne peut pas revenir en arrière.
error-no-results = Il n’y a pas encore de résultats. Lancez d’abord une vérification.
error-export = Le fichier PDF n’a pas pu être mis dans votre dossier Téléchargements.

## Registre réseau

ledger-intro-title = Ce que Vestige a envoyé sur le réseau
ledger-intro = Chaque requête que Vestige a lui-même envoyée depuis son ouverture : à quel hôte, quand, pourquoi, quel type de donnée elle contenait et sa taille. Vestige ne contacte un service que lorsque vous lancez une vérification.
ledger-session-only = Gardé en mémoire le temps de cette session : fermer Vestige l’efface. Aucune adresse, aucun nom d’utilisateur, aucun mot de passe et aucune adresse Web n’est noté ici. Seulement des noms d’hôtes, des heures, des motifs et des tailles.
ledger-webview-note = Cette liste montre seulement les demandes de Vestige. La fenêtre vient de Microsoft Edge WebView2, une pièce de Windows. Ce que WebView2 envoie de lui-même n’est pas ici : Vestige n’y a pas accès. Vestige ne donne rien à envoyer à WebView2.
ledger-webview-note-linux = Cette liste montre seulement les demandes de Vestige. La fenêtre vient de WebKitGTK, une pièce de votre système Linux. Ce qu’il envoie de lui-même n’est pas ici : Vestige n’y a pas accès. Vestige ne lui donne rien à envoyer.
ledger-requests-title = Demandes de cette session
ledger-empty = Vestige n’a encore rien envoyé.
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
size-b = { $n } o
size-kb = { $n } ko
size-mb = { $n } Mo
size-gb = { $n } Go
ledger-allowed-title = Hôtes que Vestige peut contacter
ledger-allowed-intro = Vestige refuse d’envoyer une requête à tout hôte absent de cette liste, avant que quoi que ce soit ne quitte l’ordinateur.
ledger-allowed-lookups = Vérifications de fuites (adresses courriel et mots de passe)
ledger-allowed-line = { $purpose } : reçoit { $data }, et votre adresse IP.
ledger-allowed-usernames = Vérifications de noms d’utilisateur
ledger-allowed-usernames-intro = { $count } hôtes de la liste WhatsMyName (certains sites partagent un hôte). Chacun reçoit une demande pour la page publique de votre nom d’utilisateur, et votre adresse IP.
ledger-allowed-show-sites = Afficher les { $count } hôtes
ledger-allowed-host-sites = Sites qui affichent le nom d’utilisateur dans leur adresse
ledger-host-sites-off = Désactivé (par défaut) : Vestige ne peut pas contacter ces { $count } sites. Leurs adresses sont du type nomdutilisateur.example.com : votre résolveur DNS et votre réseau verraient donc le nom d’utilisateur. Vous pouvez les activer dans les Paramètres.
ledger-host-sites-on = Activé : « Vérifier les noms d’utilisateur » contacte aussi ces { $count } sites. Leurs adresses contiennent votre nom d’utilisateur : votre résolveur DNS et votre réseau le voient donc. Vous pouvez les désactiver dans les Paramètres.
ledger-allowed-nothing-else = Rien d’autre : aucune vérification de mise à jour, aucune télémétrie, aucun rapport de plantage, aucune police ni aucun script provenant d’Internet.

## Générateur de mots de passe

generator-output-title = Mot de passe généré
generator-announce-new = Nouveau mot de passe généré.
generator-timed-out = Le mot de passe a été effacé de cette page après { $minutes } minutes. Créez-en un nouveau au besoin.
generator-legend-letters = Lettres
generator-legend-digits = Chiffres (soulignés)
generator-legend-symbols = Symboles (gras)
generator-bits-short = { $bits } bits
generator-strength-basic = De base
generator-strength-basic-help = Pourrait être deviné avec beaucoup de calcul si la liste de mots de passe d’un site fuit. Ajouter des signes aide le plus.
generator-strength-good = Bon
generator-strength-good-help = Hors de portée des essais en ligne. Coûteux à deviner, même avec une liste de mots de passe qui a fuité.
generator-strength-strong = Fort
generator-strength-strong-help = Plus fort que ce que les essais peuvent atteindre aujourd’hui.
generator-strength-very-strong = Très fort
generator-strength-very-strong-help = Aussi dur à deviner qu’une clé de chiffrement moderne.
generator-bits-explained = { $length } caractères, chacun tiré au hasard parmi { $chars } : { $bits } bits. Chaque bit de plus double le nombre d’essais nécessaires. Cela ne vaut que si vous utilisez ce mot de passe sur un seul site.
generator-new = Nouveau mot de passe
generator-copy = Copier
generator-copied = Copié. Le presse-papiers sera vidé dans { $secs } secondes s’il contient encore ce mot de passe.
generator-clipboard-cleared = Délai écoulé : Vestige a vidé le presse-papiers, sauf si vous avez copié autre chose depuis.
generator-copy-failed = Le mot de passe n’a pas pu être copié. Un autre programme utilise peut-être le presse-papiers ; réessayez.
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
generator-privacy-random = Il est créé sur cet ordinateur par le générateur sûr du système. Rien n’est envoyé sur le réseau.
generator-privacy-nothing-saved = Il n’est jamais gardé, noté, ni mis dans l’historique ou le PDF. Il part de cette page quand vous la quittez, quand vous en faites un autre, ou après { $minutes } minutes. Seules vos options sont gardées. On ne peut pas vider à coup sûr la mémoire de la fenêtre : fermez Vestige quand vous avez fini.
generator-privacy-clipboard = La copie garde le mot de passe hors de l’historique du presse-papiers de Windows (Win+V) et du presse-papiers en ligne. Le presse-papiers est vidé après { $secs } secondes. D’autres outils peuvent en garder une copie ; Vestige n’a pas de prise sur eux.
generator-privacy-clipboard-linux = La copie marque le mot de passe comme secret. Les outils qui gardent l’historique et suivent cette marque, comme Klipper de KDE, le laissent de côté. Après { $secs } secondes, le presse-papiers est vidé s’il a encore ce mot de passe. D’autres outils peuvent en garder une copie ; Vestige n’a pas de prise sur eux.
generator-privacy-manager = Vestige n’a pas de coffre-fort. Gardez le mot de passe dans un gestionnaire de mots de passe.
error-clipboard = Le presse-papiers n’a pas pu être utilisé. Réessayez.

## Mes connexions

conn-intro = Quels programmes de cet ordinateur sont connectés à d’autres ordinateurs en ce moment. Vestige prend cet instantané seulement si vous le demandez. Rien n’est enregistré, conservé ni recherché en ligne.
conn-refresh = Actualiser
conn-taken-at = Instantané pris { $time }
conn-normal-title = Est-ce normal?
conn-normal-why = Pourquoi?
conn-normal-counts = Connus : { $known } · Pas encore sur la liste de Vestige : { $notOnList } · À examiner : { $toCheck }.
conn-normal-not-on-list-help = C’est normal de ne pas être sur la liste de Vestige. La liste est courte et grandit, et la plupart des programmes vont bien. Cela ne dit rien de mal sur un programme.
conn-normal-to-check = { $count ->
        [one] Un programme a quelque chose d’inhabituel.
       *[other] { $countText } programmes ont quelque chose d’inhabituel.
    } Ce peut être un nom connu dans un drôle de dossier, ou un nom qui copie le système. Il peut aussi tourner depuis un dossier temporaire ou Téléchargements. Voyez plus bas. Cela seul ne prouve rien de mal.
conn-normal-open-help = Souvent, c’est normal. Par exemple : partager des fichiers ou une imprimante, mettre une vidéo sur la télé, jouer, ou relier vos appareils.
conn-tag-not-on-list = Pas encore sur la liste de Vestige
conn-name-undocumented = L’éditeur ne documente pas ce nom de programme.
conn-note-not-on-list = Ce programme n’est pas encore sur la liste de Vestige. C’est normal pour la plupart des programmes : la liste est courte. Si vous ne le connaissez pas, cherchez son nom et qui l’a fait.
conn-note-name-match-only = Connu par son nom seulement. La liste ne dit pas où ce programme est installé, alors son dossier n’est pas vérifié.
conn-note-imitates-system = Son nom ressemble à une partie du système, mais il est un peu différent. Ce peut être sans danger. Mais des programmes prennent parfois des noms connus : voyez où il est et qui l’a fait.
conn-note-temporary-folder = Il tourne depuis un dossier temporaire ou Téléchargements. D’habitude, les programmes n’y sont pas. Les installateurs le font souvent. Si vous n’installez rien, voyez ce que c’est.
conn-normal-none = Aucun programme n’est connecté à Internet en ce moment.
conn-normal-online = { $count ->
        [one] Un programme est connecté
       *[other] { $countText } programmes sont connectés
    } à Internet, vers { $serverCount ->
        [one] une adresse
       *[other] { $servers } adresses
    }.
conn-normal-open = { $count ->
        [one] Un programme laisse
       *[other] { $countText } programmes laissent
    } d’autres appareils de votre réseau se connecter.
conn-normal-unidentified-windows = Windows n’a pas dit quel programme a { $count ->
        [one] une connexion.
       *[other] { $countText } connexions.
    } Il faudrait les droits d’administrateur. Vestige ne les demande pas.
conn-normal-unidentified-linux = Linux n’a pas dit quel programme a { $count ->
        [one] une connexion.
       *[other] { $countText } connexions.
    } Pour les autres comptes et le système, il faut les droits root. Vestige ne les demande pas.
conn-limits = Vestige compare le nom des programmes à une courte liste. Un nom connu n’est pas une preuve. Vestige montre ce que le système dit, jamais ce qui est envoyé. Il ne ferme ni ne bloque aucun programme.
conn-programs-title = Programmes connectés en ce moment
conn-empty = Aucun programme n’est connecté à un autre ordinateur en ce moment.
conn-error = La liste des connexions n’a pas pu être lue.
conn-demo = Données d’exemple (mode démo) : ce ne sont pas les connexions de cet ordinateur.
wifi-demo = Données d’exemple (mode démo) : ce n’est pas le Wi-Fi de cet ordinateur.
firewall-demo = Données d’exemple (mode démo) : ce ne sont pas les règles de pare-feu de cet ordinateur.
conn-recently-closed = { $count ->
        [one] Une connexion qui vient de se fermer n’est pas montrée.
       *[other] { $count } connexions qui viennent de se fermer ne sont pas montrées.
    }
conn-tag-take-a-look = À vérifier
conn-tag-unidentified = Non identifié
conn-tag-system-windows = Fait partie de Windows
conn-tag-system-linux = Fait partie de Linux
conn-tag-known = Programme connu
conn-unidentified-name = Programme inconnu
conn-note-unusual-folder = Le nom est sur la liste de Vestige, mais cette copie tourne depuis un autre dossier que d’habitude. Ce peut être sans danger (une copie portable). Ce peut aussi être un programme qui prend un nom connu.
conn-note-name-only = Son dossier n’a pas pu être lu sans droits d’administrateur ou root, alors seul le nom a été vérifié.
conn-row-internet = { $count ->
        [one] { $count } connexion
       *[other] { $count } connexions
    } vers Internet
conn-row-local = { $count ->
        [one] { $count } connexion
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
conn-note-windows-system = C’est le programme « System » de Windows. Il fait marcher le cœur de Windows et ses pilotes. Vestige n’a pas de page de Microsoft à citer, alors il n’est pas marqué connu. C’est souvent le partage de fichiers et d’imprimantes. Si vous ne partagez rien sur ce réseau, vous pouvez couper le partage dans les Paramètres de Windows.

## Mes connexions, revue 2 : où elles vont, Wi-Fi

attribution-dbip = Pays et propriétaires de réseau : IP Geolocation by DB-IP (db-ip.com), CC BY 4.0, édition 2026-12; une partie des données de DB-IP provient de GeoNames (geonames.org), CC BY 3.0
conn-attribution = IP Geolocation by DB-IP (db-ip.com), CC BY 4.0, édition 2026-12. Une partie des données de DB-IP provient de GeoNames (geonames.org), CC BY 3.0. Recherche faite sur cet ordinateur : aucune adresse n’en sort.
conn-approximate = Approximatif, jamais une preuve : le pays est celui où une adresse est située ou inscrite. Il ne dit pas à qui est le serveur ni qui le gère. Les réseaux de contenu, le nuage et les RPV le rendent souvent trompeur.
conn-where-title = Où vont vos connexions?
conn-where-countries = Par pays
conn-where-networks = Par opérateur de réseau
conn-where-unknown = Absent de la base de données
conn-where-row = { $connections ->
        [one] { $connections } connexion
       *[other] { $connections } connexions
    } vers { $addresses ->
        [one] { $addresses } adresse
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
wifi-internet-elsewhere = Le Wi-Fi est connecté. Mais Windows dit qu’une autre connexion, comme un RPV (VPN) ou un câble, porte votre trafic Internet.
wifi-protection = Protection
wifi-encryption = Chiffrement
wifi-signal = Signal
wifi-bars = { $bars } barres sur 5
wifi-not-reported = Non indiqué
wifi-protection-linux = Pas encore disponible sous Linux : il faudrait un accès à NetworkManager, que Vestige n’a pas.
wifi-no-name = Vestige ne lit pas le nom du réseau, l’adresse du routeur, le canal ni votre position.
wifi-protection-open = Sans mot de passe
wifi-protection-open-help = Les gens près de vous peuvent voir ce qui n’est pas chiffré autrement. Les sites en HTTPS restent chiffrés.
wifi-protection-enhanced-open = Ouvert amélioré (sans mot de passe, chiffré)
wifi-protection-enhanced-open-help = Aucun mot de passe n’est demandé, mais le trafic de chaque appareil est chiffré.
wifi-protection-wep = WEP (désuet)
wifi-protection-wep-help = Le WEP peut être cassé vite avec des outils gratuits. Si votre routeur offre le WPA2 ou le WPA3, passez-y.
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

bp-intro = Après une vérification, ces outils, ces habitudes et ces sources sûres peuvent vous aider à réduire ce qui est exposé. Vestige ne lance, n’installe et ne télécharge rien depuis cette page.
bp-how-title = Comment nous choisissons
bp-how-1 = Une vraie licence libre chaque fois que possible, indiquée sur chaque entrée.
bp-how-2 = Les audits de sécurité ou certifications publics sont donnés ; s’il n’y en a pas, nous le disons.
bp-how-3 = Suivi : nous disons qui s’en occupe et sa dernière version ou modification, avec la date.
bp-how-4 = Aucune pub, aucun lien d’affiliation, aucun commanditaire. Nous ne classons pas les entrées.
bp-how-5 = Des sources officielles de plusieurs régions pour vos droits et pour la cybersécurité, chacune avec sa région.
bp-how-6 = Chaque entrée donne les pages lues et la date où nous les avons lues. Les choses changent : vérifiez de nouveau avant de vous y fier.
bp-how-7 = Une bonne réputation et aucun problème de sécurité connu. Les outils qui modifient votre appareil ne sont listés que s’ils sont connus et suivis.
bp-cat-accounts = Mots de passe et comptes
bp-cat-browser = Navigateurs
bp-cat-network = Réseau et DNS
bp-cat-messaging-email = Messagerie et courriel
bp-cat-devices = Appareils
bp-cat-phone-family = Android, téléphones et famille
bp-cat-checking-tools = Outils de vérification
bp-cat-cloud-files = Nuage et fichiers
bp-cat-office-creative = Bureautique et création
bp-cat-music-media = Musique et médias
bp-cat-tv = Télé
bp-cat-rights = Vos droits sur vos renseignements
bp-platform-windows = Windows
bp-platform-macos = macOS
bp-platform-linux = Linux
bp-platform-android = Android
bp-platform-ios = iOS
bp-platform-tv = Télé
bp-platform-web = Navigateur Web
bp-platforms = Fonctionne sur
bp-replaces = Remplace : { $names }
bp-last-activity = Dernière activité
bp-region = Région : { $region }
bp-draft = Brouillon : en attente de révision
bp-changes-device = Ceci modifie votre appareil; faites d’abord une sauvegarde.
bp-filter-topic = Sujet
bp-filter-platform = Plateforme
bp-filter-platform-all = Toutes les plateformes
bp-rights-title = Des droits que bien des lois vous donnent
bp-rights-1 = Voir les renseignements qu’une organisation a sur vous.
bp-rights-2 = Faire corriger les renseignements inexacts.
bp-rights-3 = Faire effacer vos renseignements, dans bien des cas.
bp-rights-4 = Refuser leur vente, leur partage ou leur usage pour la publicité.
bp-rights-5 = Demandez d’abord à l’organisation. Sans réponse, contactez l’autorité de l’endroit où vous vivez.
bp-rights-6 = Vos droits dépendent de l’endroit où vous vivez. Ceci est une information générale, pas un avis juridique.
bp-cat-learning = Pour apprendre
bp-cat-debloat = Allègement et confidentialité du système
bp-debloat-title = Avant de modifier votre système
bp-debloat-1 = Sauvegardez d’abord vos fichiers.
bp-debloat-2 = Créez un point de retour (Windows) ou un instantané (Linux) pour pouvoir revenir en arrière.
bp-debloat-3 = Lisez tout script avant de l’exécuter, et n’exécutez jamais un script que vous n’avez pas examiné.
bp-debloat-4 = Ces outils changent des réglages du système. Certains peuvent nuire aux mises à jour ou aux applis. Cette page ne vous dit de retirer aucune appli.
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
bp-open-named = Ouvrir la page : { $name }
bp-leave = Cela ouvre { $host } dans votre navigateur Web et quitte Vestige. Vestige ne se connecte nulle part lui-même.
bp-continue = Ouvrir dans mon navigateur
bp-cancel = Annuler
bp-opened = Envoyé à votre navigateur Web.
settings-export-json-button = Exporter en JSON
settings-export-json-note = Le fichier JSON suit un format documenté (vestige-export, version 1) pour que d’autres outils puissent le lire. Il masque toujours les adresses courriel et les noms d’utilisateur, ne contient jamais de mot de passe et n’ajoute les adresses des profils que si la case ci-dessus est cochée.
trust-help = Chaque demande faite par Vestige est dans Demandes envoyées. Cliquez pour l’ouvrir.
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
cli-help-privacy = Seul votre propre profil est utilisé (au plus 10 adresses et 10 noms d’utilisateur). La sortie est masquée sauf si vous ajoutez --full. Les recherches ne vont qu’aux services listés dans la page Demandes envoyées de Vestige.

## Mode simple v2 (docs/design/simple-mode-v2.md) : premier lancement, accueil, Pourquoi?, mon plan
how-it-works-title = Comment fonctionne Vestige
firstrun-welcome-title = Bienvenue dans Vestige
firstrun-welcome-body = Vestige montre ce que vos adresses courriel, noms d’utilisateur et numéros de téléphone révèlent, et quoi faire. Vos résultats restent sur cet ordinateur.
firstrun-agree = Ce sont mes propres renseignements. Je ne vérifierai pas d’autres personnes.
firstrun-password-label = Mot de passe à vérifier
simple-check = Vérifier
simple-result-low = Bonne nouvelle : peu de vos renseignements circulent.
simple-result-medium = Une partie de vos renseignements a fuité. Quelques étapes vont aider.
simple-result-high = Vos renseignements ont fuité à plusieurs endroits. Commençons par le plus important.
simple-result-none = Votre adresse n’a pas été trouvée dans les fuites connues.
simple-result-incomplete = Nous n’avons pas pu tout vérifier. Réessayez plus tard. Ce n’est pas un résultat propre.
simple-status-unknown = Non vérifié
simple-why = Pourquoi?
simple-why-score = Votre score : { $score } sur 100
simple-password-leaked = Le mot de passe vérifié était dans une fuite. Changez-le partout où vous l’utilisez.
simple-password-fine = Le mot de passe vérifié n’a pas été trouvé dans les fuites connues.
simple-next-step = Votre prochaine étape
simple-show-me = Me montrer comment
simple-all-done = Vous avez fait toutes les étapes. Vérifiez de nouveau dans quelques mois.
simple-past-checks = Voir l’historique
simple-nav-home = Accueil
simple-nav-plan = Mon plan
simple-plan-progress = { $done } sur { $total } faites
simple-done = C’est fait
simple-not-done = Pas encore fait
simple-help-link = Page d’aide officielle
simple-go-home = Aller à l’accueil pour vérifier

## Mode simple v2, lot B : les autres pages, filtres avancés, texte plus gros
simple-nav-history = Historique
simple-nav-computer = Mon ordinateur
simple-nav-generator = Mot de passe
simple-nav-learn = Apprendre
simple-nav-ledger = Demandes envoyées
simple-trust-requests = { $count ->
    [0] Vestige n’a encore rien envoyé.
    [one] Vestige a envoyé { $count } demande depuis son ouverture.
   *[other] Vestige a envoyé { $count } demandes depuis son ouverture.
}
simple-requests-count = { $count ->
    [one] { $count } demande
   *[other] { $count } demandes
}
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
    [one] Trouvé sur { $count } site. Est-ce vous?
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
bp-filter-open-source = Code source ouvert seulement
sites-search = Chercher un site
simple-computer-fine = Tout semble normal.
simple-computer-look = { $count ->
    [one] { $count } programme mérite un coup d’œil. Cela ne veut pas dire qu’il est dangereux.
   *[other] { $count } programmes méritent un coup d’œil. Cela ne veut pas dire qu’ils sont dangereux.
}

## Mon ordinateur ne lit rien avant qu’on le demande (propriétaire, 2026-11-21)
conn-ask-title = Ce que cette page regarde
conn-ask-body = Vestige peut montrer quels programmes de cet ordinateur sont connectés. Il peut aussi montrer comment votre Wi-Fi est protégé et vers quels pays vont les connexions. Il regarde seulement si vous le demandez. Tout reste sur cet ordinateur : rien n’est gardé ni envoyé.
conn-ask-button = Regarder mon ordinateur
conn-remember = Retenir mon choix
conn-remember-help = Vestige regardera alors chaque fois que vous ouvrez cette page. Vous pouvez arrêter cela dans les Paramètres.
conn-auto-refresh = Regarder de nouveau toutes les 30 secondes tant que cette page est ouverte
settings-computer-remember = Regarder quand la page s’ouvre
settings-computer-remember-help = Choisi avec « Retenir mon choix ». Désactivé : la page attend votre clic.

## UI v3, lot 1 : raison d’être de chaque page et groupe Registres de la barre latérale
page-purpose-home = Votre résultat et quoi faire ensuite.
page-purpose-plan = Les étapes qui baissent votre risque, les plus importantes d’abord.
page-purpose-history = Vos résultats d’avant, pour voir si les choses vont mieux.
page-purpose-computer = Voyez quels programmes de cet ordinateur utilisent Internet. Rien n’est lu avant que vous le demandiez.
page-purpose-generator = Créez un mot de passe solide ou vérifiez celui que vous utilisez.
page-purpose-learn = Des outils, des habitudes et des sources sûres pour rester protégé.
page-purpose-ledger = Tout ce que Vestige a envoyé sur Internet depuis son ouverture.
page-purpose-settings = Choisissez l’apparence de Vestige et ce qu’il garde.
nav-group-records = Registres

## Accueil refait (docs/design/ui-v3.md, section 12)
home-info-title = Vos renseignements
home-info-intro = Vestige les vérifie pour vous. Ils restent sur cet ordinateur.
home-info-empty = Rien d’ajouté pour l’instant.
home-type = Quoi ajouter
home-type-email = Courriel
home-type-username = Nom d’utilisateur
home-type-phone = Téléphone
home-item-email = Courriel { $n }
home-removed = Retiré.
home-undo = Annuler
home-undo-label = Annuler : remettre { $item }
home-add-email = Ajouter une adresse courriel
home-add-username = Ajouter un nom d’utilisateur
home-add-phone = Ajouter un numéro de téléphone
home-phone-placeholder = 514 555 0123
home-why-empty = Ajoutez d’abord une adresse courriel, un nom d’utilisateur ou un numéro de téléphone.
home-why-running = Une vérification est en cours.
home-why-offline = Les noms d’utilisateur ne se vérifient pas en mode hors ligne.
home-what-sent = Les courriels vont à un service de fuites (XposedOrNot). Les noms vont à chaque site de la liste, après un avis.
home-empty-title = Rien de vérifié pour l’instant
home-empty-body = Ajoutez une adresse courriel, un nom d’utilisateur ou un numéro de téléphone dans Vos renseignements, plus bas. Puis appuyez sur Vérifier.
home-empty-ready = Votre liste est prête. Appuyez sur Vérifier quand vous voulez.
home-once-link = Vérifier un nom une fois, sans le garder
generator-check-title = Mon mot de passe est-il sûr?
generator-check-button = Vérifier ce mot de passe
generator-check-demo = Mode démo : rien n’a été vérifié.
generator-check-empty = Tapez d’abord un mot de passe.
generator-check-add-plan = Ajouter à mon plan
generator-check-added = Ajouté à votre plan. Le mot de passe lui-même n’est pas gardé.
gauge-caption = Score de risque
gauge-low = 0 · faible
gauge-high = 100 · élevé
summary-show-full = Voir le résumé complet
summary-show-short = Voir moins
page-sections = Sections de la page
conn-tab-connections = Connexions
conn-tab-wifi = Wi-Fi
conn-ask-connections = Regarder mes connexions
conn-ask-wifi = Regarder mon Wi-Fi
generator-tab-make = Nouveau mot de passe
settings-tab-general = Général
settings-tab-privacy = Confidentialité et données
settings-tab-reports = Rapports
settings-tab-about = À propos
history-axis = Score de risque (plus haut, plus de risque)
## Numéros de téléphone (docs/design/phone-lookup.md)
home-item-phone = Téléphone { $n }
home-phone-hint = Pour un autre pays, commencez par + et l’indicatif du pays.
home-phone-sent = Les numéros de téléphone sont lus sur cet ordinateur. Rien n’est envoyé.
error-invalid-phone = Vestige ne peut pas lire ce numéro de téléphone.
phone-yes = Oui
phone-no = Non
phone-valid = Numéro valide
phone-possible = Longueur possible pour ce pays
phone-format-international = International
phone-format-national = National
phone-format-e164 = E.164
phone-show-full = Afficher le numéro complet
phone-hide-full = Masquer le numéro complet
phone-country = Pays
phone-read-as-plus-one = Lu comme un numéro nord-américain (+1), car il ne commence pas par +. Pour un autre pays, ajoutez + et l’indicatif du pays.
phone-area = Région
phone-area-note = Là où le numéro a été attribué, pas là où vous vivez.
phone-area-data-name = Les noms de lieux sont écrits comme dans les données.
phone-type = Type de ligne
phone-type-fixed = Ligne fixe
phone-type-mobile = Cellulaire
phone-type-fixed-or-mobile = Ligne fixe ou cellulaire
phone-type-toll-free = Sans frais
phone-type-premium = Tarif majoré
phone-type-shared-cost = Coût partagé
phone-type-voip = Téléphone par Internet
phone-type-personal = Numéro personnel
phone-type-pager = Téléavertisseur
phone-type-uan = Numéro unique d’entreprise
phone-type-voicemail = Messagerie vocale
phone-type-unknown = Inconnu
phone-type-fixed-or-mobile-note = Les données ne font pas la différence pour ce pays.
phone-carrier = Fournisseur d’origine
phone-carrier-note = Le numéro a peut-être changé de fournisseur.
phone-not-in-data = Absent des données pour ce pays
phone-time-zones = Fuseaux horaires
phone-time-zones-many = { $count } fuseaux horaires, pour tout l’indicatif du pays
phone-data-date = Données téléphoniques : libphonenumber { $version } ({ $date })
phone-learn-title = Ce qu’on peut apprendre avec ce numéro
phone-learn-place = { $type ->
    [mobile] C’est un numéro cellulaire. Lieu : { $place }.
    [fixed] C’est un numéro de ligne fixe. Lieu : { $place }.
    [fixed-or-mobile] C’est un numéro fixe ou cellulaire. Lieu : { $place }.
    [toll-free] C’est un numéro sans frais. Lieu : { $place }.
    [premium] C’est un numéro à tarif majoré. Lieu : { $place }.
    [shared-cost] C’est un numéro à coût partagé. Lieu : { $place }.
    [voip] C’est un numéro de téléphone par Internet. Lieu : { $place }.
    [personal] C’est un numéro personnel. Lieu : { $place }.
    [pager] C’est un numéro de téléavertisseur. Lieu : { $place }.
    [uan] C’est un numéro d’entreprise. Lieu : { $place }.
    [voicemail] C’est un numéro de messagerie vocale. Lieu : { $place }.
   *[unknown] C’est un numéro de téléphone. Lieu : { $place }.
}
phone-learn-no-name = Le numéro seul ne montre pas votre nom ni votre adresse.
phone-learn-lists = Mais beaucoup de sites et de listes relient les numéros aux noms. Qui l’a peut vous appeler ou vous écrire.
phone-learn-codes = Un numéro cellulaire reçoit aussi des codes de connexion. Protégez-le chez votre fournisseur.
phone-learn-not-valid = Ce numéro n’est pas en service selon les données de Vestige. Il ne montre rien de plus.
phone-show-more = Afficher plus
phone-show-less = Afficher moins
phone-no-score = Les numéros de téléphone ne changent pas le score. Il n’y a pas de données de fuite pour eux.
phone-add-plan = Ajouter à mon plan
phone-added = Ajouté à votre plan.
phone-once-link = Vérifier un numéro une fois, sans le garder
phone-once-help = Le numéro reste sur cette page seulement. Il n’est pas gardé, pas ajouté à votre historique et ne change pas votre score. Rien n’est envoyé.
phone-once-label = Numéro de téléphone
phone-once-button = Vérifier ce numéro
phone-source = Page officielle (gouvernement du Canada) : { $url }
step-phone-pin-title = Protégez votre numéro chez votre fournisseur
step-phone-pin-body = Demandez à votre fournisseur un NIP, un code d’accès ou un verrouillage de transfert sur votre compte. Ainsi, personne ne peut déplacer votre numéro vers une autre carte SIM ou un autre fournisseur sans lui.
step-phone-app-codes-title = Recevez les codes de connexion par une application, pas par texto
step-phone-app-codes-body = Quand un site le permet, utilisez une application d’authentification ou une clé de sécurité. Les codes par texto peuvent être volés si quelqu’un prend votre numéro.
step-phone-dncl-title = Inscrivez-vous à la Liste nationale de numéros de télécommunication exclus
step-phone-dncl-body = C’est gratuit et cela réduit les appels de télévendeurs. Inscrivez-vous seulement sur le site officiel, ou par téléphone à partir du numéro lui-même.
pdf-phones = Numéros de téléphone
pdf-phones-masked = Les numéros sont masqués. La région, le fournisseur d’origine et les fuseaux horaires sont omis.
pdf-phone-carrier = fournisseur d’origine { $carrier }
cli-help-profile-add-phone = Ajouter un numéro de téléphone (lu sur l’entrée standard; sans +, lu comme +1)
cli-help-profile-remove-phone = Retirer le numéro de téléphone n
## Nettoyer un fichier (docs/design/metadata.md)
simple-nav-clean = Nettoyer
page-purpose-clean = Voyez ce qu’un fichier cache, puis enlevez-le. Tout se fait sur cet ordinateur.
clean-demo = Démo : trois fichiers d’exemple faits par Vestige, avec de faux détails. Rien n’est écrit.
clean-drop = Déposez des photos, des vidéos ou des documents ici, ou un dossier.
clean-formats = JPEG, PNG, WebP, HEIC, MP4, MOV, PDF, Word, Excel, PowerPoint, OpenDocument
clean-choose = Choisir des fichiers
clean-nothing-sent = Les fichiers sont lus sur cet ordinateur. Rien n’est envoyé.
clean-truncated = Vestige montre seulement les 200 premiers fichiers.
clean-button = { $count ->
    [0] Rien à nettoyer
    [one] Nettoyer { $count } fichier
   *[other] Nettoyer { $count } fichiers
}
clean-button-one = Nettoyer ce fichier
clean-busy = Nettoyage…
clean-nothing-to-do = Il ne reste rien à enlever dans ces fichiers.
clean-nothing-readable = Vestige n’a pas pu lire ces fichiers : voyez chacun plus haut.
clean-copy-note = Une copie propre est enregistrée à côté de chaque fichier. L’original ne change pas.
clean-clear = Vider la liste
clean-remove-file = Retirer { $name } de la liste
clean-group-place = Ce fichier dit où la photo a été prise.
clean-group-place-doc = Il contient un lieu : une position GPS ou une ville.
clean-group-place-video = Ce fichier dit où la vidéo a été filmée.
clean-group-dates = Il dit quand il a été créé et modifié.
clean-group-device = Il nomme l’appareil photo, le téléphone ou l’ordinateur.
clean-group-people = { $count ->
    [one] Il contient un nom.
   *[other] Il contient des noms : { $count } trouvés.
}
clean-group-software = Il dit quels programmes l’ont modifié.
clean-group-thumbnail = Il contient une petite copie cachée de l’image.
clean-group-comments = Il contient des commentaires ou des notes.
clean-group-changes = Il contient des modifications suivies. Elles restent dans la copie, signées « Auteur », sans date.
clean-group-versions = Il garde d’anciennes versions de lui-même.
clean-group-extras = Il contient d’autre contenu caché.
clean-group-download = Windows se souvient d’où vous l’avez téléchargé.
clean-group-colour = Il a un profil de couleur. Vestige le garde.
clean-nothing-found = Rien de personnel dans ce fichier.
clean-place-text = Lieu : { $place } (texte seulement, pas de carte)
clean-col-group = Quoi
clean-col-field = Champ
clean-col-value = Valeur
clean-col-where = Dans le fichier
clean-col-copy = Dans la copie propre
clean-will-remove = Sera enlevé
clean-removed = Enlevé
clean-kept = Gardé
clean-not-removable = Pas enlevé
clean-done = Copie propre enregistrée : { $name }
clean-done-demo = Copie propre faite (démo : rien n’est écrit).
clean-verified = Vérifié de nouveau : il ne reste rien que Vestige peut enlever.
clean-kept-count = { $count ->
    [one] { $count } détail gardé ou pas enlevé (voir le tableau).
   *[other] { $count } détails gardés ou pas enlevés (voir le tableau).
}
clean-name-place = Lieu
clean-name-dates = Dates
clean-name-device = Appareil
clean-name-people = Noms
clean-name-software = Programmes
clean-name-thumbnail = Copie cachée
clean-name-comments = Commentaires
clean-name-changes = Modifications suivies
clean-name-versions = Anciennes versions
clean-name-extras = Autre contenu
clean-name-download = Téléchargé depuis
clean-name-colour = Profil de couleur
# Libellés que Nettoyer un fichier écrit en anglais (I18n::clean_text). Les noms bruts du fichier restent tels quels.
clean-t-gps = Position GPS
clean-t-after-image = Données après l’image
clean-t-zip-dates = Dates des éléments ZIP
clean-t-zip-comment = Commentaire ZIP
clean-t-zip-extras = Champs ZIP supplémentaires
clean-t-comment-author = Auteur d’un commentaire
clean-t-comments = Commentaires
clean-t-comment-data = Données des commentaires
clean-t-rsid = Numéros des sessions de modification (rsid)
clean-t-template = Modèle attaché
clean-t-notes = Commentaires avec leurs auteurs
clean-t-changes = Modifications suivies
clean-t-markers = Repères de commentaires
clean-t-revisions = Révisions du classeur partagé
clean-t-change-author = Auteur d’une modification suivie
clean-t-change-dates = Dates des modifications suivies
clean-t-annotations = Annotations
clean-t-annotation-author = Auteur d’une annotation
clean-t-attachments = Fichiers joints
clean-t-form = Formulaire
clean-t-updates = Mises à jour ajoutées
clean-t-timed-track = Piste de métadonnées minutées
clean-t-unknown-block = Bloc inconnu (uuid)
clean-t-extra-block = Bloc supplémentaire (uuid)
clean-t-other-images = Autres images rangées après celle-ci
clean-t-file-ids = Identifiants du fichier (de nouveaux sont créés)
clean-t-program-data = Données du logiciel d’édition
clean-t-present = Présent
clean-t-end-of-file = fin du fichier
clean-t-end-of-file-in = { $x } : fin du fichier
clean-t-doc-info = informations du document
clean-t-comment = commentaire
clean-t-trailer = fin de la structure (trailer)
clean-t-pages = pages
clean-t-document = document
clean-t-file = fichier
clean-t-created = Création
clean-t-modified = Modification
clean-t-class = classe
clean-t-thumbnail = { $x } de la miniature
clean-t-custom-property = Propriété personnalisée { $x }
clean-t-object = objet { $x }
clean-t-credentials = Identifiants de contenu, { $x }
clean-t-colour = Profil de couleur, { $x }
clean-t-colour-class = Profil de couleur ({ $x })
clean-t-elsewhere = { $x } rangé ailleurs
clean-t-compressed = { $x } : texte compressé que Vestige n’a pas pu lire
clean-t-parts-dated = { $count ->
        [one] { $countText } partie datée
       *[other] { $countText } parties datées
    }
clean-t-parts = { $count ->
        [one] { $countText } partie
       *[other] { $countText } parties
    }
clean-unsupported = Vestige ne peut pas encore lire ce genre de fichier.
clean-too-big = Ce fichier est trop gros pour que Vestige le nettoie.
clean-unreadable = Vestige n’a pas pu lire ce fichier. Il est peut-être abîmé.
clean-not-found = Fichier introuvable. Il a peut-être été déplacé ou supprimé.
clean-encrypted = Ce fichier est protégé par un mot de passe. Vestige ne le nettoie pas.
clean-not-writable = Vestige ne peut pas écrire à côté de ce fichier.
clean-failed = Impossible de nettoyer ce fichier sans risque. Aucune copie n’a été enregistrée.
clean-limits-title = Ce que Vestige ne peut pas enlever
clean-limit-visible = Ce qu’on voit : visages, lieux, texte dans l’image, filigranes.
clean-limit-colour = Les profils de couleur sont gardés, pour que les couleurs restent justes.
clean-limit-copies = Les autres copies (nuage, courriel, sauvegardes) et le nom du fichier ne changent pas.
clean-limit-pdf = Les pages, notes, formulaires et fichiers joints d’un PDF restent tels quels.
clean-limit-office = Les modifications suivies sont gardées, ni acceptées ni refusées à votre place. Leurs noms deviennent « Auteur » et leurs dates sont enlevées.
clean-limit-video = Vidéos : une piste de données minutées reste. Certaines caméras y notent leur trajet.
clean-limit-download = Windows avertit encore que la copie vient d’Internet. Les adresses Web sont enlevées.

## Trafic sur Mon ordinateur (docs/design/traffic.md)
conn-tab-traffic = Tableau de bord
traffic-ask-title = Voir ce que font vos programmes
traffic-ask-body = Vestige regarde toutes les 2 secondes quels programmes vont sur Internet. Il arrête quand vous cliquez sur Arrêter. Il arrête aussi si vous quittez la page, ou après 60 minutes.
traffic-ask-private = Rien n’est gardé ni envoyé. Vestige ne fait aucune demande pour ça.
traffic-ask-private-saved = Seul le résumé du jour que vous avez choisi de garder est enregistré, sur cet ordinateur. Rien n’est envoyé.
traffic-limits-title = Limites
traffic-ask-windows = Sur Windows, Vestige montre l’activité de chaque programme. Il montre aussi les données de tout l’ordinateur. Les données par programme demandent la capture de paquets, en mode Avancé.
traffic-ask-linux = Sur Linux, Vestige compte aussi les données de chaque programme. Ce n’est pas encore vérifié sur un vrai ordinateur Linux.
traffic-start = Commencer à regarder
traffic-stop = Arrêter
traffic-again = Recommencer
traffic-watching = En cours, { $minutes } min
traffic-topbar = Trafic surveillé
topbar-demo = Démo : données inventées
traffic-waiting = En attente de la première lecture…
traffic-stopped-limit = La surveillance s’est arrêtée après 60 minutes.
traffic-error = Vestige n’a pas pu lire les connexions.
traffic-summary-title = Ce qui se passe
traffic-now-look = { $count ->
    [one] { $count } programme mérite un coup d’œil. Cela ne veut pas dire qu’il est dangereux.
   *[other] { $count } programmes méritent un coup d’œil. Cela ne veut pas dire qu’ils sont dangereux.
}
traffic-now-none = Aucun programme n’utilise Internet en ce moment.
traffic-now-active = { $count ->
    [one] { $count } programme utilise Internet en ce moment.
   *[other] { $count } programmes utilisent Internet en ce moment.
}
traffic-seen-programs = { $count ->
    [one] Depuis le début, { $count } programme est allé sur Internet.
   *[other] Depuis le début, { $count } programmes sont allés sur Internet.
}
traffic-seen-servers = { $count ->
    [one] Ils ont parlé à { $count } serveur.
   *[other] Ils ont parlé à { $countText } serveurs.
}
traffic-seen-countries = { $count ->
    [one] Ces serveurs sont dans { $count } pays.
   *[other] Ces serveurs sont dans { $count } pays.
}
traffic-first-time = { $count ->
    [one] { $count } programme est allé sur Internet pour la première fois depuis le début.
   *[other] { $count } programmes sont allés sur Internet pour la première fois depuis le début.
}
traffic-busy-help = Un programme très actif, c’est souvent une vidéo, une mise à jour ou une sauvegarde.
traffic-computer-title = Cet ordinateur
traffic-total = Environ { $received } reçus et { $sent } envoyés depuis le début.
traffic-total-wait = Le total s’affiche après la deuxième lecture.
traffic-total-note = Compté sur la connexion réseau la plus active : un VPN n’est pas compté deux fois.
traffic-chart-label = Données dans le temps. Barre la plus haute : { $received } reçus, { $sent } envoyés.
traffic-chart-caption = Chaque barre dure { $secs } secondes.
traffic-programs-title = Programmes
traffic-empty = Aucun programme n’a encore utilisé Internet.
traffic-activity-idle = Inactif
traffic-activity-quiet = Calme
traffic-activity-active = Actif
traffic-activity-busy = Très actif
traffic-first-time-tag = Première fois
traffic-first-time-help = Première fois sur Internet depuis le début de la surveillance.
traffic-data = Environ { $received } reçus, { $sent } envoyés
traffic-connections = Connexions ouvertes : { $open } · Nouvelles : { $new }
traffic-countries = Pays : { $names }
traffic-servers-title = Serveurs
traffic-servers-more = { $count } de plus, non affichés.
traffic-server-times = Vu pour la première fois à { $first }, la dernière fois à { $last }
traffic-server-open = Ouverte maintenant
traffic-large-upload = A envoyé plus de 50 Mo depuis le début. Une sauvegarde ou un appel vidéo peut faire ça.
traffic-filter = Afficher
traffic-filter-all = Tous
traffic-filter-now = En cours
traffic-filter-look = À regarder
traffic-filter-first = Première fois
traffic-sort = Trier par
traffic-sort-activity = Activité
traffic-sort-data = Données
traffic-sort-name = Nom
traffic-limits-linux = Compté : les connexions TCP et la connexion réseau. Pas compté : l’UDP, utilisé par certains appels vidéo, et les connexions de moins de 2 secondes.
traffic-limits-windows = Sur Windows, l’activité vient des connexions : celles qui sont ouvertes et les nouvelles. Les données par programme demandent la capture de paquets, en mode Avancé.
traffic-capped = La liste est pleine. Vestige n’ajoute plus de programmes ni de serveurs.
traffic-memory = Gardé en mémoire seulement. Arrêter ou quitter cette page l’efface.
traffic-memory-saved = Vos réglages gardent aussi un résumé par jour ou le nom des programmes. Vous pouvez arrêter cela dans Paramètres.
traffic-first-time-ever = { $count ->
    [one] { $count } programme est nouveau : Vestige ne l’avait jamais vu sur Internet.
   *[other] { $count } programmes sont nouveaux : Vestige ne les avait jamais vus sur Internet.
}
traffic-first-time-ever-help = Vestige n’avait jamais vu ce programme sur Internet.
traffic-days-title = Jours passés
traffic-days-help = Gardés selon votre choix dans Paramètres. Jamais d’adresses ni d’heures.
traffic-days-empty = Rien de gardé pour l’instant. Un résumé s’ajoute quand vous arrêtez de surveiller.
traffic-day-programs = { $count ->
    [one] { $count } programme
   *[other] { $count } programmes
}
traffic-day-line = Nouvelles connexions : { $new } · Serveurs : { $servers }
settings-traffic = Trafic
settings-traffic-keep = Garder un résumé par jour
settings-traffic-keep-help = Pour chaque programme : données (Linux seulement), nouvelles connexions, nombre de serveurs, pays. Jamais d’adresses ni d’heures. Chiffré sur cet ordinateur. Désactivé : tout est effacé.
settings-traffic-keep-label = Garder les résumés
settings-traffic-keep-off = Désactivé
settings-traffic-keep-days = { $count } jours
settings-traffic-remember = Retenir les programmes vus sur Internet
settings-traffic-remember-help = Garde le nom des programmes seulement. Vestige peut alors dire quand un programme va sur Internet pour la première fois. Désactivé : les noms sont supprimés.
settings-traffic-remember-note = Toute personne qui peut ouvrir vos données Vestige pourrait voir quels programmes vous utilisez.
settings-capture-title = Mode expert : capture de paquets
settings-capture-npcap = Npcap est installé sur cet ordinateur.
settings-capture-libpcap = libpcap est installé sur cet ordinateur.
settings-capture-missing = Aucune bibliothèque de capture trouvée. Vestige n’en installe jamais : le mode expert demande Npcap (Windows) ou libpcap (Linux), installé par vous.
settings-capture = Permettre la capture de paquets
settings-capture-help = Désactivé par défaut. Une fois activée, la capture fonctionne seulement pendant que vous observez le trafic, et s’arrête avec lui.
settings-capture-notice = La capture de paquets voit chaque paquet qui passe par la carte réseau de cet ordinateur. Cela comprend le nom des sites que vous visitez. Vestige lit seulement les tailles, les adresses, les ports et les noms DNS. Il les garde en mémoire, sans jamais les enregistrer ni les envoyer.
settings-capture-admin = La capture demande en général des droits d’administrateur. Avec Npcap, l’option d’installation « Restrict Npcap driver’s access to Administrators only » en décide. Sous Linux, il faut root ou des droits de capture. Vestige ne les demande jamais lui-même.
traffic-capture-title = Capture de paquets
traffic-capture-starting = Démarrage de la capture de paquets…
traffic-capture-packets = { $count ->
    [one] La capture de paquets est active. { $count } paquet lu.
   *[other] La capture de paquets est active. { $count } paquets lus.
}
traffic-capture-data = Tous les programmes ensemble, UDP compris : environ { $received } reçus et { $sent } envoyés.
traffic-capture-names = { $count ->
    [one] { $count } serveur a reçu son nom d’une réponse DNS.
   *[other] { $count } serveurs ont reçu leur nom de réponses DNS.
}
traffic-capture-not-loaded = Vestige n’a pas pu charger la bibliothèque de capture.
traffic-capture-no-adapter = La bibliothèque de capture n’a trouvé aucune carte réseau à ouvrir.
traffic-capture-needs-rights = La carte réseau n’a pas pu être ouverte. La capture demande en général des droits d’administrateur.
traffic-capture-failed = La capture de paquets s’est arrêtée à cause d’une erreur.
traffic-capture-recorded = Démo : des paquets inventés, lus par le même code. Rien n’est capturé.
traffic-capture-sees = Vestige lit seulement les tailles, les adresses, les ports et les noms DNS. Il ne garde jamais le contenu d’un paquet et n’enregistre rien.
traffic-capture-windows = Sur Windows, Vestige capture sur une seule carte réseau : la première qui est connectée.
traffic-capture-names-note = Les noms viennent des réponses DNS reçues par cet ordinateur. Ils peuvent être faux.
traffic-capture-on = La capture de paquets est active (mode expert).
traffic-stopped = Arrêté
traffic-detail-basic = Niveau de détail : De base
traffic-detail-detailed = Niveau de détail : Détaillé
traffic-detail-help = Le niveau détaillé demande la capture de paquets. Vous pouvez l’ajouter vous-même en mode Avancé.
traffic-chart-received = Reçu
traffic-chart-sent = Envoyé
traffic-chart-whole = Tout l’ordinateur, tous les programmes ensemble.
traffic-look-title = À regarder
traffic-look-none = Rien à regarder pour l’instant.
traffic-programs-activity = Sur Windows, les programmes montrent leur activité : leurs connexions ouvertes et nouvelles, pas leurs données. Voyez « Plus de détails » plus bas pour les données par programme.
traffic-where-title = Où ça va
traffic-where-empty = Aucun serveur placé pour l’instant.
traffic-where-line = { $servers ->
    [one] { $servers } serveur
   *[other] { $servers } serveurs
} · { $programs ->
    [one] { $programs } programme
   *[other] { $programs } programmes
}
traffic-where-note = Les pays viennent de la base de données hors ligne de Vestige : approximatif, jamais une preuve. Les très petits pays peuvent manquer sur la carte ; la liste les nomme tous.
traffic-map-credit = Carte : Natural Earth (domaine public).
traffic-map-label = { $count ->
    [one] Carte du monde : serveurs dans { $count } pays. La liste à côté le nomme.
   *[other] Carte du monde : serveurs dans { $count } pays. La liste à côté les nomme.
}
traffic-servers-count = { $count ->
    [one] { $count } serveur
   *[other] { $count } serveurs
}
traffic-services-title = Services
traffic-services-note = Devinés d’après le port de chaque serveur. Un port dit ce qu’un serveur offre d’habitude, pas ce qu’il a vraiment fait.
traffic-service-ports = Ports : { $ports }
service-secure-web = Web sécurisé (HTTPS)
service-web = Web sans chiffrement
service-dns = Recherche de noms (DNS)
service-secure-dns = Recherche de noms chiffrée (DNS sur TLS)
service-time = Heure de l’horloge (NTP)
service-mail-send = Envoi de courriels (SMTP)
service-mail-read = Lecture de courriels (IMAP, POP3)
service-remote-shell = Accès à distance (SSH)
service-vpn = RPV (VPN)
service-calls = Appels et vidéo (STUN, TURN)
service-other = Autres ports
traffic-events-title = Ce qui s’est passé
traffic-events-none = Rien de nouveau depuis le début.
traffic-filter-country = Nouveau pays
traffic-event-first = Première fois sur Internet : { $program }
traffic-event-look = À regarder : { $program }
traffic-event-country = Nouveau pays : { $country }, par { $program }
traffic-more-title = Plus de détails
traffic-more-body = Avec une bibliothèque de capture de paquets sur cet ordinateur, les mêmes cartes se remplissent davantage :
traffic-more-1 = Les données par programme et par serveur, sur Windows aussi.
traffic-more-2 = Le trafic UDP, comme les appels et la vidéo, dans les totaux.
traffic-more-3 = Le nom des serveurs, lu dans les réponses DNS que reçoit cet ordinateur.
traffic-more-never = Vestige ne l’installe jamais. Il ne la télécharge jamais et ne l’inclut jamais. Vous l’installez vous-même, depuis son site officiel.
traffic-more-windows = Sur Windows, la bibliothèque est Npcap. Sa licence gratuite permet jusqu’à 5 ordinateurs et aucune redistribution.
traffic-more-open = Ouvrir le site de Npcap
traffic-more-linux = Sur Linux, la bibliothèque est libpcap, dans les paquets de votre système. Elle est souvent déjà installée. Copiez la commande de votre système dans un terminal :
traffic-more-linux-ubuntu-new = Ubuntu 24.04 et plus récent, Debian 13
traffic-more-linux-ubuntu-old = Ubuntu et Debian plus anciens
traffic-more-linux-fedora = Fedora
traffic-more-linux-arch = Arch Linux
traffic-more-then = Activez ensuite « { $switch } » dans Paramètres. La capture fonctionne seulement pendant que vous regardez.
traffic-more-turn-on = Activez « { $switch } » dans Paramètres pour l’utiliser. La capture fonctionne seulement pendant que vous regardez.
traffic-strip-label = Activité des { $seconds } dernières secondes : très actif { $busy } fois, actif { $active } fois, calme { $quiet } fois.

## Pare-feu sur Mon ordinateur (lecture seulement, docs/design/traffic.md section 12)
conn-tab-firewall = Pare-feu
firewall-ask-title = Voir votre pare-feu
firewall-ask-body = Le pare-feu décide quelles connexions sont permises. Vestige lit seulement ses réglages. Il ne les change jamais.
firewall-ask-button = Regarder mon pare-feu
firewall-refresh = Actualiser
firewall-error = Vestige n’a pas pu lire les réglages du pare-feu.
firewall-title = Votre pare-feu
firewall-rule-windows = Règle sans nom lisible
firewall-state-on = Votre pare-feu est activé.
firewall-state-partly = Votre pare-feu est désactivé pour certains types de réseau.
firewall-state-off-public = Votre pare-feu est désactivé pour les réseaux publics, comme un café ou un aéroport.
firewall-state-off = Votre pare-feu semble désactivé.
firewall-state-unknown = Vestige ne peut pas savoir si votre pare-feu est activé.
firewall-inbound = { $count ->
    [one] { $count } règle permet à d’autres appareils de se connecter à cet ordinateur.
   *[other] { $countText } règles permettent à d’autres appareils de se connecter à cet ordinateur.
}
firewall-inbound-windows = Windows ajoute lui-même plusieurs de ces règles.
firewall-inbound-help = Les jeux, le clavardage et le partage de fichiers en ont souvent besoin. Enlevez une règle seulement si vous savez à quoi elle sert.
firewall-needs-admin = Certains réglages se lisent seulement avec des droits d’administrateur. Vestige ne les demande pas.
firewall-never-changes = Vestige ne change jamais une règle du pare-feu.
firewall-profiles-title = Types de réseau
firewall-profile-state = { $network } : { $state }
firewall-network-domain = Réseau de travail (domaine)
firewall-network-private = Réseau privé
firewall-network-public = Réseau public
firewall-on = Activé
firewall-off = Désactivé
firewall-unknown = Inconnu
firewall-blocks-inbound = Bloque les connexions entrantes qu’aucune règle ne permet
firewall-allows-inbound = Permet les connexions entrantes qu’aucune règle ne bloque
firewall-blocks-outbound = Bloque les connexions sortantes qu’aucune règle ne permet
firewall-rules-title = Règles
firewall-rules-none = Aucune règle n’a pu être lue.
firewall-rule-allow = Permet
firewall-rule-block = Bloque
firewall-rule-in = entrant
firewall-rule-out = sortant
firewall-rule-off = désactivée
firewall-rule-any-program = tout programme
firewall-rule-any-port = tout port
firewall-rule-networks-all = tous les réseaux
firewall-filter-direction = Sens
firewall-filter-all = Toutes
firewall-filter-in = Entrantes
firewall-filter-out = Sortantes
firewall-tools-title = Ce que Vestige a trouvé
firewall-tool-windows = Pare-feu Windows
firewall-tool-ufw-on = ufw : activé
firewall-tool-ufw-off = ufw : désactivé
firewall-tool-ufw-unknown = ufw : installé
firewall-tool-firewalld = firewalld, zone par défaut : { $zone }
firewall-tool-nftables = nftables : { $state }
firewall-nft-starts = une configuration démarre avec l’ordinateur
firewall-nft-config = une configuration existe, mais ne démarre pas avec l’ordinateur
firewall-nft-starts-only = réglé pour démarrer avec l’ordinateur
firewall-tools-none = Aucun outil de pare-feu n’a été trouvé aux endroits habituels.
