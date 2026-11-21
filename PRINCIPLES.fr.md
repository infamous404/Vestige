# Principes

*[English version](PRINCIPLES.md)*

À quoi sert Vestige, et les promesses que chaque changement doit respecter.

## Pour qui

Vestige aide n’importe qui à comprendre et à réduire son exposition numérique : un enfant, une
personne âgée peu à l’aise avec la technologie, ou un professionnel de la sécurité.

- **Mode simple** : peu de mots, une prochaine étape claire, rien d’inquiétant sauf si c’est réel.
- **Mode avancé** : tous les détails et tout le contrôle.

## Promesses

1. **Vos propres données seulement.** Vestige vous vérifie vous, jamais d’autres personnes. Un
   profil par installation, au plus 10 adresses courriel et 10 noms d’utilisateur. Aucune
   recherche en lot ni sur plusieurs personnes, jamais.
2. **Tout reste sur votre ordinateur.** Pas de compte, pas de télémétrie, pas de statistiques
   d’utilisation, pas de rapports de plantage, pas de vérification de mise à jour. Vos données
   sont chiffrées sur le disque, et leur clé est gardée dans le trousseau de votre système,
   jamais dans un fichier.
3. **Rien ne part sans que vous le demandiez.** Une recherche n’a lieu que lorsque vous appuyez
   sur un bouton. Chaque connexion de Vestige est listée dans le journal réseau et dans
   `docs/egress.md`. Le mode hors ligne les bloque toutes.
4. **Nous n’affirmons que ce que nous avons mesuré.** Si quelque chose n’a pas été testé ou
   mesuré, la documentation le dit. Vestige utilise WebView2 de Microsoft sous Windows : il
   n’affirme donc jamais « sans Microsoft ».
5. **Chaque nombre est expliqué.** Le score de risque montre combien de points ajoute chaque
   constat. Aucune formule cachée, aucune IA qui décide.
6. **Gratuit pour toujours, libre.** Apache-2.0. Aucun service payant, aucun lien d’affiliation,
   aucun commanditaire.
7. **Windows et Linux, français et anglais.** Chaque fonction de base marche sur les deux
   systèmes et dans les deux langues.
8. **La qualité avant la quantité.** Une fonction n’est livrée que lorsqu’elle est testée,
   traduite et expliquée.

## Ce que cela veut dire pour un changement

- Seulement des données fictives dans les tests, les exemples et les captures d’écran
  (`example.com`, noms inventés).
- Rien sur une personne qui contribue ni sur son ordinateur dans le dépôt ou une version
  compilée.
- Un nouvel hôte réseau, une nouvelle dépendance ou un bloc `unsafe` est une décision de la
  personne responsable du projet, à demander d’abord.
- En cas de doute, choisir l’option qui envoie moins, garde moins et affirme moins.
