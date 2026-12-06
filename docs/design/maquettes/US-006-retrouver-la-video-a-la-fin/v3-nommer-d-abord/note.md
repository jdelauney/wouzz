# Variante v3 – v3-nommer-d-abord

**Thèse** : « Nommer d'abord » — le nom est toujours un champ éditable, focus dessus à l'ouverture, texte présélectionné : on tape le nouveau nom et Entrée suffit (ou la perte du focus) ; « Renommer » est le bouton qui valide ; « Ouvrir » et « Afficher dans le dossier » en dessous. Pensée pour nommer chaque épisode tout de suite.

- **Type** : maquette d'écrans
- **Axes de différence** : interaction (pas de mode renommage : le nom est un champ dès l'ouverture, au clavier, contre le crayon de v1) ; organisation (le champ du nom en tête, le plus grand élément, les actions de lecture en dessous ; ni vignette comme v2, ni carte compacte en bas à droite comme v1) ; position (fenêtre en haut au centre de l'écran)
- **Écrans couverts** : la fenêtre de fin d'enregistrement (US-006)
- **États montrés** : prête (normal : focus dans le nom, texte sélectionné) ; finalisation (chargement : « Finalisation de la vidéo… », champ et boutons inactifs) ; nom déjà pris (erreur) ; caractère interdit ; nom vide ; vidéo introuvable ; renommée (retour discret en vert sous le champ, focus passé sur « Ouvrir »). L'état « vide » est sans objet (spec § 3).
- **S'appuie sur** : `docs/design.md` et `docs/design/identite/retenue/brandkit.json`
- **Origine** (pour `retenue/`) : v3

## Ce qui la distingue

La fenêtre s'ouvre le curseur déjà dans le nom, avec « 2026-12-06 14-32 » sélectionné : la première touche remplace tout. Claire tape « TCD – épisode 1 », appuie sur Entrée, et la vidéo est renommée sans un clic. « .mp4 » reste affiché à droite du champ, hors saisie. Les refus s'affichent sous le champ, en rouge avec une icône, suivis de « La vidéo garde son nom : 2026-12-06 14-32.mp4 » ; le focus reste dans le champ pour corriger.

## Plan de composition (maquette)

| Section | Composition (`composition.md`) | Pourquoi |
|---|---|---|
| Écran juste après l'arrêt (Excel « Ventes 2026 » derrière) | Plein cadre | Juger la fenêtre en situation, à sa taille réelle, sur l'application qu'on vient d'enregistrer |
| La fenêtre de fin | Pile verticale : nom (champ + « Renommer »), détails, filet, actions | L'ordre de lecture suit la thèse : nommer, puis ouvrir ou retrouver |
| Clavier (desktop : colonne étroite à droite, 8/4 ; mobile : sous l'écran) | Éditoriale asymétrique, en index à filets | Une ligne par touche (ouverture, Entrée, Tab, Échap), à lire d'un coup d'œil |

**Mouvement** : aucune séquence d'ouverture (registre outil). Messages sous le champ : fondu et glissement de 4 px en `--duree-moyenne` (200 ms), `--courbe-entree`. Roue de finalisation : rotation à vitesse constante (800 ms par tour, 2 × `--duree-lente`). Boutons : fond plus clair et élévation de 1 px au survol, échelle 0,98 à la pression, en `--duree-rapide` (120 ms). Champ : contour plus clair au survol, contour violet clair de 2 px au focus. Avec « Réduire les animations », tout devient immédiat.

## Points à savoir

- **« mobile.html » n'est pas un téléphone** : Wouzz est réservé à Windows 11. La page montre la fenêtre sur un petit portable 1366 × 768 à l'échelle 150 % (environ 911 × 512 px utiles). Sous 400 px de large (vérification à 390 px), « Renommer » passe sous le champ et les actions s'empilent.
- **Validation par la perte du focus** : quitter le champ (Tab, clic ailleurs) renomme aussi, seulement si le nom a changé. Échap ferme la fenêtre et abandonne un nom refusé ; la vidéo garde son ancien nom.
- **« Renommer » reste en bouton secondaire** : « Ouvrir » garde la couleur d'accent (une seule action principale), Entrée suffit pour renommer.
- **Vidéo introuvable** : le champ, « Renommer » et « Ouvrir » sont inactifs ; le seul bouton restant est « Ouvrir le dossier Vidéos\Wouzz ».
- **Dans la maquette** : Entrée dans le champ simule la validation (vide, caractère interdit, « TCD – épisode 1 » déjà pris, sinon renommée).
- **Contrastes mesurés** (`pulse-aidd contraste`) hors brandkit : texte des touches sur leur fond 15,87:1 ; texte secondaire sur fond de la finalisation 6,94:1 ; titre d'Excel 5,68:1. Les autres paires viennent du brandkit (`docs/design.md` § 6).
- Vérifications : `pulse-aidd maquettes verifier` et `pulse-aidd maquettes capturer` sans défaut relevé.
