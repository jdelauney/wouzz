# Variante v2 – v2-vignette-au-centre

**Thèse** : « Vignette au centre » — fenêtre centrée sur l'écran enregistré, avec une vignette (première image fictive : un classeur Excel « Ventes 2026 ») et la durée posée dessus, le nom en titre, actions empilées sous la vignette ; donne envie de vérifier la vidéo tout de suite.

- **Type** : maquette d'écrans
- **Axes de différence** : organisation (fenêtre centrée sur l'écran enregistré, au lieu d'une carte près de l'horloge comme en v1) ; hiérarchie (la vignette et le nom en titre d'abord, actions empilées en pleine largeur dessous, au lieu d'actions en ligne) ; interaction (renommage par un mode dédié, ouvert par « Renommer » et fermé par « Valider le nom » ou « Annuler », au lieu d'un nom toujours modifiable comme en v3)
- **Écrans couverts** : la fenêtre de fin d'enregistrement (US-006), posée sur l'écran enregistré (Excel « Ventes 2026 »)
- **États montrés** : prête (normal) ; finalisation (chargement : « Finalisation de la vidéo… », boutons inactifs) ; renommage en cours ; nom déjà pris (erreur) ; caractère interdit ; nom vide ; vidéo introuvable (vide : déplacée ou supprimée). En plus : survol, pression et focus clavier (contour violet clair sur le champ pendant le renommage)
- **S'appuie sur** : docs/design.md et docs/design/identite/retenue/brandkit.json
- **Origine** (pour `retenue/`) : v2, sans hybride

## Ce qui la distingue

À l'arrêt, la fenêtre se pose au milieu de l'écran qu'on vient d'enregistrer. La vignette occupe le haut : la première image de la vidéo, avec un bouton de lecture rond au centre et la durée « 4 min 12 s » en chasse fixe dans le coin ; un clic dessus lit la vidéo, comme « Ouvrir ». Dessous, le nom en titre, puis « Ouvrir » en violet (avec Entrée écrit dessus), « Afficher dans le dossier » et « Renommer », empilés en pleine largeur. « Fermer » est dans la barre de titre, avec Échap écrit à côté de la croix.

Au renommage, la vignette reste en place ; seul le titre devient un champ, avec « .mp4 » écrit à droite, hors saisie. Une erreur s'affiche sous le champ, en rouge avec une icône et le mot « Erreur », et rappelle que la vidéo garde son nom actuel.

Le compromis : c'est la variante la plus grande des trois (440 px de large sur environ 540 px de haut sur un écran 1920 × 1080). Elle couvre le centre de l'écran, donc l'application qu'on vient de montrer, jusqu'à ce qu'on la ferme.

**À propos de `mobile.html`** : Wouzz fonctionne seulement sous Windows 11. Ce fichier montre donc la fenêtre sur un petit ordinateur portable de 1366 × 768 à l'échelle 150 % de Windows (le réglage « Mise à l'échelle » des paramètres d'affichage), soit 911 × 512 pixels logiques (les pixels que voit l'application après mise à l'échelle), en taille réelle, et non sur un téléphone. Sur cet écran, la fenêtre se resserre (340 px de large, vignette de 316 × 178 px, actions rapprochées) et tient en environ 455 px sur les 464 px libres au-dessus de la barre des tâches, sans barre de défilement. Le fichier s'ouvre au mieux dans une fenêtre d'au moins 911 px de large ; plus étroite, la vue se recadre sur le centre de l'écran, là où se trouve la fenêtre de fin. Les captures automatiques à 390 px montrent donc l'écran recadré : c'est voulu.

**Points à trancher** :
- Échap pendant le renommage : la maquette l'emploie pour annuler le renommage (un second appui ferme la fenêtre). La spec dit seulement « Fermer (et Échap) ».
- Vidéo introuvable : la maquette grise « Ouvrir » et « Renommer » et propose « Afficher le dossier Wouzz » comme action principale. La spec demande que « Ouvrir » et « Renommer » le disent clairement ; le bouton du dossier est un ajout à valider.
- La vignette suppose que Wouzz extrait la première image de la vidéo. C'est un travail de plus pour le plan (US-006 ne le prévoit pas encore).

## Plan de composition (maquette)

| Section | Composition (`composition.md`) | Pourquoi |
|---|---|---|
| Écran enregistré (Excel « Ventes 2026 ») et fenêtre de fin | Plein cadre | La fenêtre se juge en situation, centrée sur l'écran qu'on vient d'enregistrer |
| Intérieur de la fenêtre | Une colonne : vignette, nom en titre, actions empilées | La thèse : l'image d'abord, puis le nom, puis les actions, dans l'ordre de lecture |
| Légende de l'état | Éditoriale asymétrique (4/8) | Le nom de l'état à gauche, ce qui se passe à droite |
| Au clavier (ordinateur) ; ce qui change sur un petit portable (portable) | Index à filets | Une ligne par touche ou par contrainte, nom à gauche, détail à droite |

**Mouvement** : la fenêtre arrive en 200 ms (léger glissement vers le haut, échelle de 0,98 à 1, fondu). Pendant la finalisation, un segment violet balaie la piste à vitesse constante. Micro-interactions : au survol de la vignette, l'image grossit à peine (1,02) et la pastille de lecture passe au violet (1,06), puis se resserre à la pression ; les boutons montent de 1 px au survol et se resserrent à 0,98 à la pression ; l'icône des boutons secondaires glisse de 2 px dans le sens de l'action ; le champ prend un contour violet et le contour de focus au focus. Avec « Réduire les animations », tout reste fixe.

## Vérifications

- `pulse-aidd maquettes verifier` : aucun anti-pattern détectable.
- `pulse-aidd maquettes capturer` : aucun défaut détecté (1280 px et 390 px, sept états). Une correction après lecture des captures : l'anneau du curseur, dans la vignette, touchait la pastille de lecture ; il a été déplacé.
- Contrastes mesurés hors brandkit : texte secondaire sur la surface relevée (finalisation) 6,94:1 ; contour d'erreur du champ sur son fond 9,46:1 ; contour violet du champ au focus 5,54:1 ; pastille de lecture sombre sur la vignette claire 18,22:1. Les couleurs d'Excel reprennent celles mesurées pour US-004 v2.
