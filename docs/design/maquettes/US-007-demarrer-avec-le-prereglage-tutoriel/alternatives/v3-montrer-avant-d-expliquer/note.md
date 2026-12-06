# Variante v3 – v3-montrer-avant-d-expliquer

**Thèse** : « Montrer avant d'expliquer » — fenêtre à deux colonnes : à gauche les étapes (1 / 2) et leurs contrôles, à droite un aperçu animé sur fond d'écran fictif (anneau violet autour du curseur, onde de clic, bandeau « Ctrl + T » en chasse fixe) qui montre ce que « Tutoriel » produira dans la vidéo.

- **Type** : maquette d'écrans
- **Axes de différence** : organisation (deux colonnes fixes, contrôles à gauche, aperçu à droite, au lieu d'un assistant compact (v1) ou d'un écran unique empilé (v2)) ; interaction (aperçu animé en boucle, avec pause ; le survol d'une ligne de la carte isole l'effet correspondant dans l'aperçu) ; densité (fenêtre plus large, qui donne la moitié de sa surface à l'image)
- **Écrans couverts** : accueil du premier lancement, étape 1 (préréglage « Tutoriel ») et étape 2 (micro, rappel du raccourci), enchaînés dans la page (ancres `#etape-1`, `#etape-2`)
- **États montrés** (sélecteur en haut de page, ils changent l'étape 2) : normal = micro trouvé (« Micro-casque USB », jauge qui bouge, « Voix captée ») ; vide = aucun micro trouvé (alerte ambre, « vous pourrez enregistrer sans voix », « Chercher à nouveau ») ; chargement = vérification en cours (roue + texte, squelette de jauge, « Terminer » désactivé) ; erreur = accès au micro refusé par Windows (marche à suivre et bouton « Ouvrir les paramètres du micro », « Terminer » reste possible)
- **S'appuie sur** : docs/design.md et docs/design/identite/retenue/brandkit.json (variables collées telles quelles depuis `pulse-aidd brandkit css`)
- **Origine** (pour `retenue/`) : v3

## Ce qui la distingue

Le créateur voit d'abord le résultat : un écran Excel fictif où l'anneau rejoint une cellule, l'onde marque le clic, puis le bandeau « Ctrl + T » apparaît et le tableau se met en forme. La colonne de droite garde sa place d'une étape à l'autre et change de scène : à l'étape 2, le curseur rejoint l'icône de Wouzz près de l'horloge (le rappel du raccourci, montré) et une piste de voix sous l'écran suit la jauge du micro, ou devient une ligne plate « Vidéo sans voix » quand il n'y a pas de micro.

**À propos de `mobile.html`** : Wouzz fonctionne seulement sous Windows 11 ; aucune version téléphone n'existe. `mobile.html` montre donc l'accueil sur un petit écran d'ordinateur portable : 1366 × 768 avec une mise à l'échelle de 150 % (le réglage qui agrandit tout l'affichage de Windows), soit 911 × 512 px utiles. La fenêtre y garde ses deux colonnes, plus serrées : les effets de la carte passent sur deux colonnes, l'aperçu prend un peu moins de la moitié de la largeur. Sous 704 px de large (cas de secours, et la largeur des captures à 390 px), l'aperçu passe au-dessus des contrôles : on montre toujours avant d'expliquer.

## Plan de composition (maquette)

| Section | Composition (`composition.md`) | Pourquoi |
|---|---|---|
| En-tête de la maquette | Titre et sélecteur d'états sur une ligne | Repère pour la relecture seulement, hors de la fenêtre de Wouzz |
| Fenêtre, étape 1 | Défilement narratif (colonne d'image fixe, colonne de texte qui change), en 5/7 | L'aperçu reste à droite pendant que la colonne de gauche passe d'une étape à l'autre ; l'image change de scène à chaque étape |
| Carte « Tutoriel » | Index à filets dans une seule carte, déjà choisie | Les cinq réglages actifs se lisent comme une liste ; une seule carte, sans carte dans la carte |
| Fenêtre, étape 2 | Défilement narratif, même grille, scène suivante | La même fenêtre change d'étape : la grille stable est le parti pris de la thèse ; l'aperçu montre l'icône près de l'horloge et la piste de la voix |

La composition reste la même d'une étape à l'autre, volontairement : ce sont deux états successifs d'une même fenêtre de contrôle, pas deux sections d'une page vitrine.

**Mouvement** :
- Aperçu : une boucle de 6 s, sans fin, avec un bouton « Mettre en pause » / « Reprendre l'aperçu ». Le curseur et l'anneau arrivent (`--courbe-entree`) ; l'onde de clic s'agrandit et s'efface en moins d'une demi-seconde ; le bandeau des touches monte de 8 px puis s'efface ; la plage du tableau se colore pendant que le bandeau est visible.
- Étape 2 : jauge du micro qui suit une voix fictive (2,4 s, vitesse constante) ; barres de la piste de voix décalées de `--decalage` ; roue de vérification à vitesse constante ; squelette qui pulse.
- Micro-interactions : bouton principal (fond plus clair, élévation de 1 px, flèche de « Suivant » qui avance de 3 px au survol, échelle 0,98 à la pression) ; bouton secondaire (fond au survol, échelle 0,98) ; ligne d'effet de la carte (décalage de 2 à 4 px, et l'effet correspondant ressort dans l'aperçu, les autres passent à 20 %) ; bouton fermer (fond rouge sombre au survol, comme sous Windows) ; focus clavier : contour `--focus` de 2 px, la carte entière s'entoure quand son bouton radio a le focus.
- « Réduire les animations » : toutes les animations s'arrêtent ; l'aperçu montre une image fixe qui réunit les trois effets (anneau sur la cellule, onde, bandeau « Ctrl + T »), la jauge reste à 58 %, et le bouton de pause disparaît.

## Points à trancher

- Fermer l'accueil ferme Wouzz (règle de la spec) : le bouton × le dit dans son nom accessible et son info-bulle (« l'accueil reviendra au prochain lancement ») ; aucune confirmation n'est ajoutée.
- Pendant la vérification du micro, « Terminer » est désactivé quelques secondes. Si vous préférez ne jamais bloquer, il peut rester actif ; Wouzz finirait alors la vérification en arrière-plan.
