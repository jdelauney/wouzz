# Fiche de test – US-030 – Choisir la forme d'une annotation

> À faire par vous, dans l'application, comme un futur utilisateur. Durée : environ 20 minutes.
> L'assistant a déjà lancé les contrôles automatiques (règles du code et types : 0 erreur · toute la suite de tests : verte, dont la zone inscrite dans tous les sens, la forme trop petite écartée pour les six formes, la pointe de flèche bornée, les touches 1 à 6 retenues seulement pendant le maintien, un raccourci d'annotation sur un chiffre qui ne change pas la forme, la valeur inconnue lue comme « libre », la forme gardée à la relance et portée par un préréglage) : vous n'avez aucune commande à taper.

- **Ce que cette US apporte** : six formes d'annotation (libre, ligne, flèche, rectangle, rectangle arrondi, cercle ou ellipse). Pendant que vous maintenez le raccourci d'annotation, les touches 1 à 6 choisissent la forme, et le crayon en montre le signe. La forme suit la souris pendant le glisser et reste affichée, à l'écran comme dans la vidéo. Elle se choisit aussi dans Réglages > Annotations, est gardée à la relance et fait partie des préréglages.
- **Date** : 2026-12-08
- **Documents** : [la spec](SPEC-US-030-choisir-la-forme-d-une-annotation.md) · [le plan](PLAN-SPEC-US-030-choisir-la-forme-d-une-annotation.md) · [le rapport de relecture](revues/PLAN-SPEC-US-030-choisir-la-forme-d-une-annotation/US-2026-12-08.md)

## Avant de commencer

- **Ouvrir l'application** : dans un terminal du dossier du projet, tapez `npm run tauri dev` puis **Entrée** (aucun autre cargo en cours). Attendez l'icône Wouzz près de l'horloge. Pour l'arrêter : **Ctrl + C** dans ce terminal.
- **Mettre vos vrais fichiers de côté** : Wouzz fermé, renommez dans `%APPDATA%\Wouzz\` `settings.json` en `settings.garde.json` et `presets.json` (s'il existe) en `presets.garde.json`. Au lancement, terminez l'accueil.
- **Compte à utiliser** : aucun
- **Ce qu'il vous faut** : Word (ou le Bloc-notes) ; un lecteur vidéo. Raccourci d'annotation par défaut : **Ctrl + Maj + D** (à maintenir).

## Les étapes

### Étape 1 – Les six formes (critères 1 et 2)

1. Maintenez Ctrl + Maj + D. Sans lâcher, pressez **1**, glissez sur l'écran, relâchez la souris. Recommencez avec 2, 3, 4, 5 et 6.
2. Avec 4 puis 6, glissez de droite à gauche, de bas en haut, puis en diagonale.

**Vous devez voir** : 1. trait libre, ligne droite, flèche (pointe à l'arrivée), rectangle, rectangle aux coins arrondis, ellipse inscrite dans la zone parcourue ; chaque forme suit la souris pendant le geste et reste au relâchement ; 2. la forme est correcte dans chaque sens.

### Étape 2 – Le signe du crayon

1. Maintenez Ctrl + Maj + D et pressez 1 à 6 l'un après l'autre, sans bouger la souris.

**Vous devez voir** : un crayon avec un signe différent pour chaque forme, qui change dès la touche pressée.

### Étape 3 – Aucun chiffre écrit (critère 1)

1. Cliquez dans un document Word vide. Maintenez Ctrl + Maj + D, pressez 3, relâchez tout.
2. Maintenez Ctrl + Maj + D, pressez 7, 8, 9 puis le 3 du pavé numérique.
3. Sans maintenir le raccourci, tapez 1 puis 6.

**Vous devez voir** : 1. aucun « 3 » dans Word ; 2. Wouzz ne retient pas ces touches et la forme ne change pas (Word peut réagir à Ctrl + Maj + chiffre à sa façon) ; 3. « 1 » et « 6 » écrits, forme inchangée.

### Étape 4 – Clic sans glisser (critère 3)

1. Forme 4. Maintenez Ctrl + Maj + D, faites un clic simple, puis un glisser d'à peine 2 px. Même chose avec 3 et 6.

**Vous devez voir** : rien n'est dessiné.

### Étape 5 – Flèche courte, Échap

1. Forme 3, glissez sur une dizaine de pixels.
2. Dessinez deux formes, relâchez le raccourci, pressez **Échap**.

**Vous devez voir** : 1. une pointe lisible qui ne dépasse pas le trait ; 2. tout disparaît.

### Étape 6 – Dans la vidéo

1. Lancez un enregistrement, dessinez un rectangle arrondi (5) autour d'une zone et une flèche (3), arrêtez et ouvrez le MP4.

**Vous devez voir** : les deux formes dans la vidéo ; le crayon et les fenêtres de Wouzz n'y sont pas.

### Étape 7 – Réglages > Annotations

1. Ouvrez Réglages > **Annotations**.
2. Cliquez **Flèche**, puis dessinez sans presser de chiffre.
3. Réglages laissés ouverts, maintenez le raccourci et pressez 4, puis relâchez.

**Vous devez voir** : 1. six formes, chacune avec son signe et son chiffre (1 · Libre … 6 · Cercle ou ellipse) ; 2. « Flèche » mise en évidence, le glisser dessine une flèche ; 3. « Rectangle » mis en évidence sans rouvrir la fenêtre.

### Étape 8 – Relance et préréglage

1. Quittez Wouzz (icône > **Quitter**), relancez, ouvrez Réglages > Annotations.
2. Choisissez le préréglage « Tutoriel », puis pressez 3 pendant un maintien et relâchez.
3. Choisissez de nouveau « Tutoriel ».

**Vous devez voir** : 1. « Rectangle » toujours choisi ; 2. « Tutoriel (modifié) » ; 3. la forme revient à « Libre », « (modifié) » disparaît.

### Étape 9 – Raccourci d'annotation sur un chiffre

1. Réglages > Raccourcis : donnez **Ctrl + Alt + 4** à « Annoter (maintenir) ».
2. Réglages > Annotations : choisissez **Flèche**. Maintenez Ctrl + Alt + 4 et dessinez.
3. Pour finir, cliquez **Rétablir** sur « Annoter (maintenir) ».

**Vous devez voir** : 2. une flèche, pas un rectangle.

Pour finir, Wouzz fermé : supprimez `settings.json` et `presets.json`, puis remettez `settings.garde.json` et `presets.garde.json` à leur nom d'origine.

## Choix faits par Pulse, à confirmer

- Seuls les chiffres de la rangée du haut choisissent la forme ; ceux du pavé numérique passent à l'application.
- Le relâchement d'une touche 1 à 6 est retenu aussi pendant le maintien ; une touche 1 à 6 n'est retenue que si les touches de modification du raccourci sont enfoncées.
- Une touche retenue n'apparaît pas dans l'affichage des touches.
- Pointe de flèche : longueur max(4 × épaisseur, 14 px), bornée par le trait, ouverture 28° ; coins arrondis : 3 × épaisseur ; une forme est gardée à partir de 3 px de glisser.
- La forme choisie aux touches est gardée une fois, au relâchement du raccourci, même pendant un enregistrement (les Réglages, eux, y restent refusés) ; elle lève « (modifié) » sur le préréglage actif.
- La forme fait partie de l'apparence, donc des préréglages ; « Tutoriel » utilise « Libre ».

## Résultat

- [ ] Tout est conforme
- [ ] Problème constaté (décrivez l'étape et ce que vous avez vu) :
