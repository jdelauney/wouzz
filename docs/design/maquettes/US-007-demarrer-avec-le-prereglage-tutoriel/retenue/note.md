# Variante v1 – v1-assistant-pas-a-pas

**Thèse** : « Assistant pas à pas » — une petite fenêtre centrée, un indicateur d'étape « 1 / 2 » en haut, un seul sujet par écran, bouton principal violet en bas à droite, « Précédent » discret.

- **Type** : maquette d'écrans
- **Axes de différence** : organisation (deux écrans successifs, un sujet chacun, au lieu d'un écran empilé en v2 ou de deux colonnes en v3) ; interaction (navigation « Suivant » / « Précédent » avec indicateur « 1 / 2 ») ; densité (fenêtre étroite, sans aperçu animé des effets)
- **Écrans couverts** : accueil du premier lancement de US-007, étape 1 (le préréglage « Tutoriel ») et étape 2 (le micro, avec le rappel de démarrage)
- **États montrés** : à l'étape 2, micro trouvé avec jauge animée (normal), aucun micro trouvé (vide), vérification du micro en cours (chargement), accès au micro refusé par Windows (erreur) ; bouton « Terminer » désactivé pendant la vérification
- **S'appuie sur** : `docs/design.md` et `docs/design/identite/retenue/brandkit.json`
- **Origine** (pour `retenue/`) : variante v1

## Ce qui la distingue

Chaque étape tient dans une petite fenêtre de contrôle centrée sur le bureau, avec un seul sujet : d'abord le préréglage, puis le micro. En haut, l'indicateur « 1 / 2 » (chiffres en IBM Plex Mono et deux traits de progression) situe le créateur. En bas à droite, un seul bouton violet fait avancer (« Suivant », puis « Terminer ») ; « Précédent » reste un bouton texte gris, à gauche.

## Écran simulé

- **mobile.html** : Wouzz est une app Windows 11 seulement, il n'existe donc pas d'écran téléphone. Le fichier montre l'accueil sur un petit portable : 1366 × 768 avec la mise à l'échelle de Windows à 150 %, soit 911 × 512 px utiles. La fenêtre fait 480 px de large et 440 px de haut au plus ; si le contenu dépasse (état « accès refusé »), seul le milieu de la fenêtre défile, l'indicateur d'étape et les boutons restent visibles. Les captures automatiques sont prises à 390 px de large : la scène s'y adapte (la fenêtre prend toute la largeur), mais elles ne montrent pas le format 911 × 512. Pour le voir, ouvrez le fichier dans une fenêtre de navigateur d'environ 950 px de large.
- **desktop.html** : écran Full HD 1920 × 1080 à 150 %, soit 1280 × 720 px utiles ; même contenu, fenêtre de 544 px de large avec plus d'air.
- Les deux étapes sont enchaînées dans la page ; « Suivant » et « Précédent » mènent de l'une à l'autre (ancres). Le sélecteur en haut de page change la situation du micro à l'étape 2.

## Plan de composition (maquette)

| Section | Composition (`composition.md`) | Pourquoi |
|---|---|---|
| Étape 1 : le préréglage | Index à filets, dans la carte « Tutoriel » | Les cinq éléments activés (anneau, effets de clic, affichage des touches, micro, vidéo 1080p) se lisent en lignes séparées par des filets : le nom à gauche, le détail à droite. Une liste, plutôt qu'une grille de blocs identiques |
| Étape 2 : le micro | Tableau de bord hiérarchisé | Un bloc principal (le micro trouvé et sa jauge, ou le message de l'état), puis un bloc secondaire plus discret sous un filet : le rappel « Démarrez un enregistrement… » |

**Mouvement** : pas de séquence d'ouverture (registre outil). La fenêtre apparaît en fondu avec un léger glissement vers le haut (400 ms, courbe d'entrée). Au changement d'état du micro, le nouveau bloc arrive en 250 ms (fondu et glissement de 4 px). La jauge bouge par paliers, comme une voix qui parle ; pendant la vérification, une roue tourne à vitesse constante et la jauge vide pulse doucement. Micro-interactions : bouton principal plus clair et levé de 1 px au survol, échelle 0,98 à la pression, flèche de « Suivant » qui avance de 2 px ; « Précédent » prend un fond au survol et sa flèche recule ; le bouton de fermeture passe sur fond d'erreur au survol ; la carte « Tutoriel » porte le contour de focus quand son choix reçoit le focus clavier. Avec « Réduire les animations », la jauge reste fixe et les glissements disparaissent.

## Points vérifiés

- `pulse-aidd maquettes verifier` : aucun 🔴 ni 🟠. Il reste un 🟢 « Icône seule sans nom accessible » sur le bouton « Vérifier de nouveau » : ce bouton porte pourtant son texte visible (l'icône est cachée aux lecteurs d'écran). C'est un faux positif.
- `pulse-aidd maquettes capturer` : aucun défaut de rendu, à 390 px comme à 1280 px.
- Contrastes mesurés hors du brandkit : texte secondaire sur la carte choisie (accent doux) 6,76:1 ; texte secondaire sur surface relevée 6,94:1 ; contour violet de la carte sur accent doux 4,69:1 ; jauge violette sur son rail 4,82:1 ; texte du bureau fictif 10,29:1.
- Le violet reste réservé à ce qui est actif : la carte choisie, la progression, la jauge, le bouton principal et le focus.
- Contenus fictifs tirés de la spec : « Micro-casque USB », chemin des paramètres de Windows, rappel exact « Démarrez un enregistrement depuis l'icône près de l'horloge, ou avec Ctrl + Maj + R ».
- La croix de la barre de titre a un nom accessible qui dit ce qu'elle fait : fermer l'accueil ferme Wouzz, et l'accueil revient au prochain lancement (règle de la spec).
