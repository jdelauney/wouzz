# Variante v1 – v1-pilule-compacte

**Thèse** : « Pilule compacte » — le strict nécessaire sur une seule ligne (voyant, REC, chrono, bouton carré Arrêter avec libellé accessible) et une poignée de déplacement discrète à gauche ; la plus petite empreinte possible au-dessus du tutoriel.

- **Type** : maquette d'écrans
- **Axes de différence** : densité (une seule ligne de 44 px de haut, environ 195 px de large, aucun libellé visible), organisation (poignée à gauche, bouton Arrêter rond au bout droit, infobulle seulement au survol ou au focus), interaction (la barre ne change jamais de taille, à la différence de v3 ; aucun texte d'écran ni raccourci affiché en permanence, à la différence de v2)
- **Écrans couverts** : le compte à rebours et la barre d'enregistrement de US-004, posés sur une capture fictive d'Excel (classeur « Ventes 2026 ») avec l'anneau autour du curseur
- **États montrés** : en cours (04:12, état normal), démarrage (00:00, état vide), compte à rebours « 3 », « 2 », « 1 » (état chargement), disque plein avec la notification Windows (état erreur), focus clavier sur Arrêter ; plus bas, la pilule sur fond clair et sur fond sombre, puis Arrêter au survol, au focus, pressé, et la pilule en cours de déplacement
- **S'appuie sur** : `docs/design.md` et `docs/design/identite/retenue/brandkit.json`
- **Origine** (pour `retenue/`) : v1-pilule-compacte, retenue par vous le 2026-12-06 ; ajout de l'icône du micro entre le chrono et Arrêter (US-005 : barrée, classe `est-coupe`, quand la vidéo est sans voix)

## Ce qui la distingue

La barre se réduit à une pilule sombre de 44 px de haut et d'environ 195 px de large. Elle couvre à peine le haut de la fenêtre Excel. Seuls le voyant et le mot REC portent le violet. Le libellé « Arrêter l'enregistrement » et le raccourci Ctrl + Maj + R restent lus par les lecteurs d'écran (logiciels qui lisent l'écran à voix haute) et s'affichent dans une infobulle au survol ou au focus.

## Pourquoi `mobile.html` montre un ordinateur portable

Wouzz fonctionne seulement sous Windows 11 : aucun téléphone n'affiche cette barre. `mobile.html` montre donc la même barre sur un **petit écran de portable, 1366 × 768 à 100 %**. Pour la voir à l'échelle réelle, ouvrez la page dans un navigateur en plein écran (F11) sur un écran de cette taille. La page reste lisible à 390 px de large : l'écran d'Excel est alors recadré au centre, et la barre garde sa taille réelle. `desktop.html` montre un écran de 1920 × 1080 avec la mise à l'échelle Windows à 150 %, soit 1280 × 720 points.

## Plan de composition (maquette)

| Section | Composition (`composition.md`) | Pourquoi |
|---|---|---|
| En-tête et sélecteur d'états | Éditoriale asymétrique (7/5) sur ordinateur, une colonne sur portable étroit | Le titre et le contexte à gauche, la phrase d'appui à droite ; le sélecteur dessous, sur toute la largeur |
| Écran enregistré (Excel, barre, compte à rebours, notification) | Plein cadre | La barre se juge à taille réelle, sur le contenu qu'elle recouvre : la capture occupe toute la largeur |
| La pilule, état par état | Index à filets (4/8) | Une ligne par état, le nom à gauche, la pilule à droite sur fond clair ou sombre : on compare d'un coup d'œil |

**Mouvement** : la barre entre en 200 ms par un glissement de 8 px vers le bas et un fondu ; le voyant pulse lentement (2,4 s, opacité et échelle) ; chaque chiffre du compte à rebours apparaît puis s'efface en fondu avec une légère mise à l'échelle, une seconde chacun ; la notification « disque plein » monte en 300 ms. Micro-interactions : poignée qui s'éclaire au survol de la pilule ; pilule soulevée de 2 px pendant le déplacement (curseur main fermée) ; bouton Arrêter au fond plus clair au survol (120 ms), resserré à 0,97 à la pression ; focus : contour violet clair de 2 px, décalé, cerclé de noir pour rester visible sur un fond blanc. Avec « Réduire les animations », le voyant reste fixe et le compte à rebours s'affiche sans transition.

## Vérifications

- `pulse-aidd maquettes verifier` : aucun anti-pattern détecté. `pulse-aidd maquettes capturer` : aucun défaut de rendu après correction (infobulle qui débordait à 320 px de large).
- Contrastes mesurés hors brandkit : REC violet sur la pilule 5,24:1 ; texte blanc sur la barre de titre verte d'Excel 6,38:1 ; texte gris de la capture 6,52:1 ; texte secondaire sur la notification 6,94:1 ; « Erreur » rouge sur la notification 8,24:1 ; texte du fond sombre de VS Code 11,20:1.
- Couleurs de la capture d'Excel et de Windows (vert d'Excel, gris du ruban, barre des tâches) : variables `--capture-*` propres à la maquette, en OKLCH ; elles ne font pas partie de l'identité de Wouzz.
