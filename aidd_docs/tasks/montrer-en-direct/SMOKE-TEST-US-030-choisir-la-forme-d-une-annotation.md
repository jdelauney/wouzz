# Fiche de test – US-030 – Choisir la forme d'une annotation

> À faire par vous, dans l'application, comme un futur utilisateur. Durée : environ 25 minutes.
> L'assistant a déjà lancé les contrôles automatiques (règles du code et types : 0 erreur · toute la suite de tests : verte, dont la zone inscrite dans tous les sens, la forme trop petite écartée pour les six formes, la pointe de flèche bornée, la molette qui change la forme en boucle seulement pendant le maintien, les chiffres plus retenus, le trait effacé après le délai, « Jamais » qui garde les traits, la forme et le délai gardés à la relance et portés par un préréglage) : vous n'avez aucune commande à taper.

- **Ce que cette US apporte** : six formes d'annotation (libre, ligne, flèche, rectangle, rectangle arrondi, cercle ou ellipse). Pendant que vous maintenez le raccourci d'annotation, **la molette** change de forme (vers l'avant : la suivante ; vers l'arrière : la précédente, en boucle), et le crayon en montre le signe. La forme suit la souris pendant le glisser et reste affichée, à l'écran comme dans la vidéo. Elle se choisit aussi dans Réglages > Annotations, avec le réglage **Effacer après** (Jamais, ou 2 à 10 s, avec un fondu). Les deux sont gardés à la relance et font partie des préréglages.
- **Date** : 2026-12-09 (mise à jour du test groupé : molette à la place des chiffres, T76 ; « Effacer après », T72)
- **Documents** : [la spec](SPEC-US-030-choisir-la-forme-d-une-annotation.md) · [le plan](PLAN-SPEC-US-030-choisir-la-forme-d-une-annotation.md) · [le rapport de relecture](revues/PLAN-SPEC-US-030-choisir-la-forme-d-une-annotation/US-2026-12-08.md)

## Avant de commencer

- **Ouvrir l'application** : Wouzz installé depuis l'installeur du 2026-12-09 (12:41). Attendez l'icône Wouzz près de l'horloge, puis allumez le général **Effets** dans le panneau (coupé au lancement).
- **Mettre vos vrais fichiers de côté** : Wouzz fermé, renommez dans `%APPDATA%\Wouzz\` `settings.json` en `settings.garde.json` et `presets.json` (s'il existe) en `presets.garde.json`. Au lancement, terminez l'accueil.
- **Compte à utiliser** : aucun
- **Ce qu'il vous faut** : une souris à molette ; Word (ou le Bloc-notes) ; une page web longue ; un lecteur vidéo. Raccourci d'annotation par défaut : **Ctrl + Maj + D** (à maintenir).

## Les étapes

### Étape 1 – Les six formes à la molette (critères 1 et 2)

1. Maintenez Ctrl + Maj + D. Sans lâcher, glissez sur l'écran (forme « Libre »), relâchez la souris.
2. Toujours en maintenant, tournez la molette d'un cran vers l'avant, glissez ; recommencez jusqu'à revenir à « Libre ».
3. Avec le rectangle puis l'ellipse, glissez de droite à gauche, de bas en haut, puis en diagonale.

**Vous devez voir** : 2. dans l'ordre : ligne droite, flèche (pointe à l'arrivée), rectangle, rectangle aux coins arrondis, ellipse inscrite dans la zone parcourue, puis de nouveau libre ; chaque forme suit la souris et reste au relâchement ; 3. la forme est correcte dans chaque sens.

### Étape 2 – Le signe du crayon, dans les deux sens

1. Maintenez Ctrl + Maj + D, tournez la molette cran par cran vers l'avant, puis vers l'arrière, sans bouger la souris.

**Vous devez voir** : un crayon avec un signe différent pour chaque forme, qui change à chaque cran ; vers l'arrière, l'ordre s'inverse (de « Libre », un cran arrière donne « Cercle ou ellipse »).

### Étape 3 – Rien ne défile, rien ne s'écrit (critère 1)

1. Ouvrez une page web longue. Maintenez Ctrl + Maj + D et tournez la molette.
2. Relâchez le raccourci, tournez la molette.
3. Cliquez dans un document Word vide. Maintenez Ctrl + Maj + D, pressez 3, puis 5, relâchez tout. Puis, sans maintenir, tapez 1 et 6.

**Vous devez voir** : 1. la page ne défile pas, seule la forme change ; 2. la page défile normalement ; 3. Wouzz ne retient plus les chiffres (Word peut réagir à Ctrl + Maj + chiffre à sa façon) et la forme ne change pas ; « 1 » et « 6 » écrits.

### Étape 4 – Zoom en direct et molette

1. Déclenchez le zoom en direct (Ctrl + Maj + G). Tournez la molette.
2. Zoom toujours actif, maintenez Ctrl + Maj + D et tournez la molette.

**Vous devez voir** : 1. le grossissement change ; 2. la forme change, le grossissement ne bouge pas.

### Étape 5 – Clic sans glisser (critère 3)

1. Forme « Rectangle ». Maintenez Ctrl + Maj + D, faites un clic simple, puis un glisser d'à peine 2 px. Même chose avec « Flèche » et « Cercle ou ellipse ».

**Vous devez voir** : rien n'est dessiné.

### Étape 6 – Flèche courte, Échap

1. Forme « Flèche », glissez sur une dizaine de pixels.
2. Dessinez deux formes, relâchez le raccourci, pressez **Échap**.

**Vous devez voir** : 1. une pointe lisible qui ne dépasse pas le trait ; 2. tout disparaît.

### Étape 7 – Effacer après (T72)

1. Réglages > **Annotations** > **Effacer après** : choisissez **3 s**. Dessinez un trait, puis un second une seconde plus tard.
2. Choisissez **Jamais**, dessinez un trait, attendez 15 s, puis pressez **Échap**.

**Vous devez voir** : 1. chaque trait s'efface en fondu environ 3 s après son tracé, le second après le premier ; 2. le trait reste jusqu'à Échap.

### Étape 8 – Dans la vidéo

1. Effacer après sur **Jamais**. Lancez un enregistrement, dessinez un rectangle arrondi autour d'une zone et une flèche, arrêtez et ouvrez le MP4.
2. Effacer après sur **3 s**, enregistrez un trait, arrêtez, ouvrez le MP4.

**Vous devez voir** : 1. les deux formes dans la vidéo ; le crayon et les fenêtres de Wouzz n'y sont pas ; 2. le trait s'efface en fondu dans la vidéo aussi.

### Étape 9 – Réglages > Annotations

1. Ouvrez Réglages > **Annotations**.
2. Cliquez **Flèche**, puis dessinez sans toucher à la molette.
3. Réglages laissés ouverts, maintenez le raccourci, tournez la molette d'un cran vers l'avant, puis relâchez.

**Vous devez voir** : 1. six formes, chacune avec son signe, dans l'ordre de la molette, et **Effacer après** (Jamais, 2 à 10 s) ; 2. « Flèche » mise en évidence, le glisser dessine une flèche ; 3. « Rectangle » mis en évidence sans rouvrir la fenêtre. Réglages > **Raccourcis** dit que la forme se choisit à la molette pendant Annoter.

### Étape 10 – Relance et préréglage

1. Effacer après sur **5 s**. Quittez Wouzz (icône > **Quitter**), relancez, ouvrez Réglages > Annotations.
2. Choisissez le préréglage « Tutoriel », puis, pendant un maintien, tournez la molette d'un cran et relâchez.
3. Choisissez de nouveau « Tutoriel ».

**Vous devez voir** : 1. « Rectangle » toujours choisi, Effacer après sur 5 s ; 2. « Tutoriel (modifié) » ; 3. la forme revient à « Libre », le délai à celui du « Tutoriel », « (modifié) » disparaît.

Pour finir, Wouzz fermé : supprimez `settings.json` et `presets.json`, puis remettez `settings.garde.json` et `presets.garde.json` à leur nom d'origine.

## Choix faits par Pulse, à confirmer

- Un cran de molette = une forme ; sur un pavé tactile, les petits mouvements s'additionnent jusqu'à un cran ; changer de sens repart de zéro.
- La molette tournée pendant le maintien n'apparaît pas dans l'affichage des touches et ne fait rien défiler.
- Pointe de flèche : longueur max(4 × épaisseur, 14 px), bornée par le trait, ouverture 28° ; coins arrondis : 3 × épaisseur ; une forme est gardée à partir de 3 px de glisser.
- La forme choisie à la molette est gardée une fois, au relâchement du raccourci, même pendant un enregistrement (les Réglages, eux, y restent refusés) ; elle lève « (modifié) » sur le préréglage actif.
- La forme et « Effacer après » font partie de l'apparence, donc des préréglages ; « Tutoriel » utilise « Libre » et « Jamais ».

## Résultat

- [ ] Tout est conforme
- [ ] Problème constaté (décrivez l'étape et ce que vous avez vu) :
