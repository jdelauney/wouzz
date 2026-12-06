# Variante v3 – v3-pastille-qui-se-deploie

**Thèse** : « Pastille qui se déploie » — au repos, une petite pastille (voyant violet qui pulse + chrono) qui se fait oublier ; au survol de la souris ou au focus clavier, elle se déploie pour montrer « REC » et le bouton « Arrêter » ; montrez les deux états (repliée, déployée) et la transition (durées de docs/design.md § 8).

- **Type** : maquette d'écrans
- **Axes de différence** : interaction (la barre change de taille selon la souris et le clavier, au lieu de rester ouverte comme v1) ; densité (32 px de haut au repos, contre une pilule toujours dépliée en v1 et une barre « régie » large en v2) ; organisation (le voyant et le chrono restent fixes au centre, seuls les côtés s'ouvrent)
- **Écrans couverts** : la barre d'enregistrement (US-004), avec le compte à rebours, le menu de l'icône près de l'horloge et la notification Windows « disque plein »
- **États montrés** : en cours (normal, pastille repliée, à survoler) ; prêt (vide : aucune pastille, menu de l'icône ouvert sur « Démarrer l'enregistrement ») ; compte à rebours (chargement : « 3 », « 2 », « 1 » qui défilent) ; disque plein (erreur : notification Windows avec le chemin de la vidéo gardée). Plus, en images fixes : repliée, déployée au survol, focus clavier sur « Arrêter », mi-chemin de la transition.
- **S'appuie sur** : `docs/design.md` et `docs/design/identite/retenue/brandkit.json`
- **Origine** (pour `retenue/`) : v3

## Ce qui la distingue

Au repos, la barre se réduit à une pastille de 96 × 32 px : un voyant violet qui pulse toutes les 1,6 s et le chrono « 04:12 » en IBM Plex Mono (police à chasse fixe : chaque chiffre a la même largeur). Au survol ou quand le focus clavier arrive sur « Arrêter », elle s'ouvre en 200 ms sur 52 px de haut : « REC » glisse à gauche, le bouton « Arrêter » (44 px de haut) à droite. Le voyant et le chrono ne bougent pas pendant l'ouverture, ce qui évite de faire sauter le regard.

## Plan de composition (maquette)

| Section | Composition (`composition.md`) | Pourquoi |
|---|---|---|
| Écran enregistré (Excel « Ventes 2026 ») | Plein cadre | Juger la pastille en situation réelle, sur un fond clair, avec l'anneau et « Ctrl + T » ; la pastille de cette scène réagit vraiment au survol et à Tab |
| Repliée, déployée, repliée | Index à filets | Une ligne par état, explication à gauche, image à droite : on compare les états d'un coup d'œil |
| La transition, en trois images | Éditoriale asymétrique (5/7) | Les durées en colonne étroite, les trois images (0, 100, 200 ms) en colonne large |

**Mouvement** : aucune séquence d'ouverture (registre outil). Déploiement : `clip-path` (le découpage visible de la pastille) en `--duree-moyenne` 200 ms, `--courbe-entree` ; « REC » et « Arrêter » en fondu `--duree-rapide` 120 ms, avec `--decalage` 40 ms. Repli : attente `--duree-lente` 400 ms, puis 200 ms en `--courbe-sortie`, pour que la pastille ne clignote pas quand la souris l'effleure. Voyant : pulsation de 1,6 s (4 × `--duree-lente`). Bouton « Arrêter » : fond plus clair au survol, échelle 0,98 à la pression, contour violet clair de 2 px au focus. Avec « Réduire les animations », le voyant reste fixe et l'ouverture devient un fondu.

## Points à savoir

- **« mobile.html » n'est pas un téléphone** : Wouzz est réservé à Windows 11. La page montre la même barre sur l'écran d'un petit portable (1366 × 768). Sous 768 px de large, la capture d'Excel prend plus de hauteur pour laisser la place au menu et à la notification.
- **Échelle** : la capture d'Excel, l'anneau et le bandeau des touches sont dessinés à l'échelle de l'écran fictif ; la pastille, elle, garde sa taille réelle, pour juger sa lisibilité.
- **Clavier** : la pastille repliée n'a qu'un élément atteignable, le bouton « Arrêter ». Tab l'atteint et ouvre la pastille. À vérifier au moment du code : une fenêtre de contrôle flottante doit pouvoir recevoir le focus clavier sans prendre la main sur l'application enregistrée.
- **Déplacement** : toute la pastille se glisse à la souris (curseur « main ») ; la poignée à six points, visible une fois déployée, le signale.
- **Contrastes mesurés** (`pulse-aidd contraste`) : « REC » violet sur la pastille 5,24:1 ; texte secondaire sur la pastille 7,54:1 ; focus sur la pastille 10,42:1 ; « Arrêter » au survol 12,07:1 ; titre d'Excel 5,68:1.
- **Pas de pause ni de son** : hors de US-004 (US-015, US-005). Le raccourci Ctrl + Maj + R n'est pas affiché dans la pastille : c'est l'axe de v2.
- Vérifications : `pulse-aidd maquettes verifier` et `pulse-aidd maquettes capturer` sans défaut relevé.
