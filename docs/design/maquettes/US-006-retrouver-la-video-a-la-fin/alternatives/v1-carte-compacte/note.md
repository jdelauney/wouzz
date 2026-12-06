# Variante v1 – v1-carte-compacte

**Thèse** : « Carte compacte près de l'horloge » — petite fenêtre en bas à droite, au-dessus de la zone de notification, façon notification riche : nom et durée sur deux lignes, trois actions en ligne ; le crayon à côté du nom ouvre le champ.

- **Type** : maquette d'écrans
- **Axes de différence** : organisation (carte de 384 points de large, posée en bas à droite à 12 points de la barre des tâches, à la place d'une fenêtre centrée comme en v2) ; densité (aucune vignette : nom sur une ligne, durée et statut sur la suivante, trois boutons sur une seule ligne) ; interaction (un mode renommage distinct, ouvert par le crayon, à la différence de v3 où le nom reste toujours un champ)
- **Écrans couverts** : la fenêtre de fin d'enregistrement de US-006, posée sur une capture fictive d'Excel (classeur « Ventes 2026 », feuille « TCD »)
- **États montrés** : vidéo prête (état normal) ; finalisation (« Finalisation de la vidéo… », Ouvrir, Afficher dans le dossier et le crayon inactifs) ; renommage en cours ; nom déjà pris ; caractère interdit (« TCD : épisode 1 ») ; nom vide ; nom changé (« TCD – épisode 1.mp4 ») ; vidéo introuvable. Plus bas : Ouvrir, les boutons secondaires, le crayon et le champ au survol, au focus, pressés et inactifs
- **S'appuie sur** : `docs/design.md` et `docs/design/identite/retenue/brandkit.json`
- **Origine** (pour `retenue/`) : v1-carte-compacte

## Ce qui la distingue

La carte reprend la place et la forme d'une notification de Windows 11 : le créateur la trouve là où il attend un message du système, sans qu'elle couvre le contenu au centre de l'écran. Le nom de la vidéo occupe la première ligne, en gros. La durée (en chasse fixe, c'est-à-dire des chiffres de même largeur) et le statut occupent la seconde. Seul « Ouvrir » porte le violet. Le crayon à côté du nom remplace les deux lignes par un champ étiqueté. L'extension `.mp4` reste affichée à droite du champ, hors de la saisie. Les erreurs s'écrivent sous le champ, avec une icône et un mot (« Nom déjà pris : »), et rappellent le nom gardé.

## Pourquoi `mobile.html` montre un ordinateur portable

Wouzz fonctionne seulement sous Windows 11 : aucun téléphone n'affiche cette fenêtre. `mobile.html` montre donc la carte sur un **petit portable 1366 × 768 avec la mise à l'échelle Windows à 150 %**, soit un écran de 911 × 512 points (un point = un pixel CSS). À cette taille, la carte occupe environ 42 % de la largeur. La page reste lisible à 390 px de large : l'écran d'Excel est alors recadré, et la carte garde sa taille, à 12 points des bords. `desktop.html` montre un écran 1920 × 1080 à 150 %, soit 1280 × 720 points, à taille réelle dans une fenêtre de 1 280 px.

## Plan de composition (maquette)

| Section | Composition (`composition.md`) | Pourquoi |
|---|---|---|
| En-tête et sélecteur d'états | Éditoriale asymétrique (7/5) sur ordinateur, une colonne en largeur étroite | Le titre et le contexte à gauche, la phrase d'appui à droite ; le sélecteur dessous, sur toute la largeur |
| Écran du créateur (Excel, barre des tâches, carte) | Plein cadre | La carte se juge à taille réelle, à sa place près de l'horloge, sur le contenu qu'elle recouvre |
| Les commandes de la carte, une à une | Index à filets (4/8) | Une ligne par commande, le rôle à gauche, ses états à droite : on compare d'un coup d'œil |

**Mouvement** : la carte monte de 16 points en fondu, en 300 ms (courbe d'entrée), comme une notification. Pendant la finalisation, une petite roue tourne à vitesse constante à côté du texte. Micro-interactions : boutons au fond plus clair et soulevés d'un point au survol (120 ms), resserrés à 0,98 à la pression ; « Ouvrir » passe du violet au violet clair au survol puis à la pression ; le crayon s'éclaire, pivote de 8 degrés et affiche l'infobulle « Renommer » au survol et au focus ; le champ prend un contour violet et un contour de focus de 2 px. Avec « Réduire les animations » (préférence du système), la carte apparaît sans glissement et la roue reste fixe : le texte « Finalisation de la vidéo… » suffit.

## Choix à confirmer

- **Fermer reste actif pendant la finalisation** : fermer la carte n'arrête pas l'écriture de la vidéo. Seuls Ouvrir, Afficher dans le dossier et le crayon sont inactifs, comme le veut la spec (« boutons inactifs »).
- **Vidéo introuvable** : le message s'affiche dans la carte après le clic sur Ouvrir. Ouvrir et le crayon deviennent inactifs ; le bouton du dossier devient « Ouvrir le dossier » (rien à sélectionner).
- **Échap** : ferme la carte ; pendant le renommage, Échap annule le renommage et garde l'ancien nom. Le rappel s'affiche en haut à droite de la carte.

## Vérifications

- `pulse-aidd maquettes verifier` : aucun anti-pattern détecté. `pulse-aidd maquettes capturer` : aucun défaut de rendu après trois corrections (cibles de 43 px, champs d'exemple sans étiquette visible, barre des tâches poussée hors de l'écran de 1 280 px).
- Couleurs de la carte : seulement les rôles du brandkit (contrastes mesurés dans `docs/design.md` : texte 17,24:1 et texte secondaire 7,54:1 sur surface, erreur 8,95:1 sur surface et 6,70:1 sur fond d'erreur, texte sur accent 5,54:1, succès 11,95:1 sur fond). Contour des boutons secondaires mesuré sur la surface relevée (survol) : 4,03:1, au-dessus de 3:1.
- Couleurs de la capture d'Excel et de Windows (vert d'Excel, gris du ruban, barre des tâches) : variables `--capture-*` propres à la maquette, en OKLCH, reprises de la maquette US-004 v1 ; elles ne font pas partie de l'identité de Wouzz.
