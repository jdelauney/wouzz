# Fiche de test – US-009 – Zoomer en direct

> À faire par vous, dans l'application, comme un futur utilisateur. Durée : environ 15 minutes.
> L'assistant a déjà lancé les contrôles automatiques (règles du code et types : 0 erreur · toute la suite de tests : verte) : vous n'avez aucune commande à taper.

- **Ce que cette US apporte** : effets allumés, Ctrl + Maj + G grossit l'écran du curseur en douceur ; la zone grossie suit la souris ; un clic ramène l'écran à la normale (votre décision Q1) ; la molette avec Ctrl + Maj règle de 1,5 à 4 fois ; la vidéo montre le zoom comme à l'écran.
- **Date** : 2026-12-07
- **Documents** : [la spec](SPEC-US-009-zoomer-en-direct.md) · [le plan](PLAN-SPEC-US-009-zoomer-en-direct.md) · [le rapport de relecture](revues/PLAN-SPEC-US-009-zoomer-en-direct/US-2026-12-07.md)

## Avant de commencer

- **Ouvrir l'application** : Wouzz installé depuis l'installeur du 2026-12-09 (12:41). Attendez l'icône Wouzz près de l'horloge.
- **Au lancement, les effets sont coupés** : allumez-les depuis l'icône avant l'étape 1.
- **Compte à utiliser** : aucun
- **Ce qu'il vous faut** : Word (Fichier > Options > Affichage), une page web longue, l'Explorateur de fichiers ; si possible un second écran placé **à gauche** de l'écran principal.

## Les étapes

### Étape 1 – Zoomer et suivre la souris (critère 1)

1. Dans Word, ouvrez **Fichier > Options > Affichage** et placez le curseur sur la case « Marques de mise en forme ».
2. Pressez **Ctrl + Maj + G**.
3. Déplacez lentement la souris vers le bouton **OK**.

**Vous devez voir** : l'écran grossit 2 fois autour du curseur, en douceur (environ 0,3 s) ; la zone grossie suit la souris sans saccade.

- [ ] C'est bien ce que je vois

### Étape 2 – Un clic ramène à la normale (votre décision Q1)

1. Zoom actif, cliquez sur la case grossie.
2. Recommencez avec un clic droit, puis un clic de molette.
3. Zoom actif, faites un double-clic rapide sur un fichier de l'Explorateur.

**Vous devez voir** : à chaque fois, l'écran revient à la normale en douceur ; la case reste non cochée ; aucun menu ne s'ouvre ; au double-clic, le fichier ne s'ouvre pas et rien d'autre ne reçoit de clic.

- [ ] C'est bien ce que je vois

### Étape 3 – Bords et double appui

1. Réglez le zoom à 3 fois (étape 4), puis placez le curseur tout en bas à droite, puis tout en haut à gauche.
2. Pressez **Ctrl + Maj + G** deux fois très vite.

**Vous devez voir** : aucune bande noire aux bords ; au double appui, le zoom fait demi-tour sans à-coup.

- [ ] C'est bien ce que je vois

### Étape 4 – La molette (critère 2)

1. Zoom actif sur une page web longue, tenez **Ctrl + Maj** et tournez la molette d'un cran vers l'avant, puis de plusieurs crans.
2. Tournez vers l'arrière jusqu'au minimum, puis un cran de plus.
3. Tournez la molette seule, sans touche.
4. Arrêtez le zoom, puis relancez **Ctrl + Maj + G**.
5. Zoom arrêté, tenez **Ctrl + Maj** et tournez la molette dans le navigateur.

**Vous devez voir** : un cran fait passer de 2 à 2,5 fois ; le zoom plafonne à 4 et ne descend pas sous 1,5 ; la page ne défile pas avec Ctrl + Maj ; elle défile avec la molette seule ; le zoom relancé repart au dernier niveau ; zoom arrêté, le navigateur reçoit la molette.

- [ ] C'est bien ce que je vois

### Étape 5 – Dans la vidéo (critère 3)

1. Pressez **Ctrl + Maj + R**, zoomez sur la case de Word, déplacez-vous 5 secondes, arrêtez le zoom, puis pressez **Ctrl + Maj + R**.
2. Ouvrez la vidéo (dossier Vidéos\Wouzz).
3. Faites aussi une courte vidéo sans zoom.

**Vous devez voir** : la vidéo montre la même zone grossie qu'à l'écran, **une seule fois** grossie (pas 4 fois au lieu de 2), puis le retour à la normale ; le texte grossi reste lisible ; la vidéo sans zoom est comme avant. Si le grossissement est doublé, dites-le : c'est un réglage à basculer.

- [ ] C'est bien ce que je vois

### Étape 6 – Deux écrans (si possible)

1. Avec un second écran placé à gauche de l'écran principal, zoom actif, passez le curseur d'un écran à l'autre.

**Vous devez voir** : le zoom suit le curseur sur l'écran où il se trouve ; la zone grossie est bien autour du curseur (pas décalée).

- [ ] C'est bien ce que je vois

### Étape 7 – Effets coupés, sortie, annotations

1. Zoom actif, coupez les effets depuis l'icône près de l'horloge, puis pressez **Ctrl + Maj + G**.
2. Réactivez les effets. Zoom actif, maintenez **Ctrl + Maj + D** et tournez la molette, puis cliquez.
3. Zoom actif, quittez Wouzz par le menu de l'icône, puis relancez-le.

**Vous devez voir** : effets coupés, l'écran revient à la normale et Ctrl + Maj + G ne fait rien ; avec Ctrl + Maj + D tenus, la molette change la forme d'annotation (pas le niveau du zoom) ; le clic arrête le zoom (dites si ce comportement vous convient) ; après « Quitter », l'écran est normal, et il le reste au relancement, effets coupés.

- [ ] C'est bien ce que je vois

### Étape 7 bis – La bulle caméra pendant le zoom (ajout T77)

1. Allumez la bulle (**Ctrl + Maj + C**) et placez-la en bas à droite (**Ctrl + Alt + pavé 3**, Verr Num allumé).
2. Pressez **Ctrl + Maj + G**, déplacez la souris, puis montez le zoom à 3 fois avec **Ctrl + Maj + molette**.
3. Arrêtez le zoom.

**Vous devez voir** : pendant le zoom, la bulle reste en bas à droite, à sa taille habituelle, image un peu plus floue ; elle suit sans tremblement gênant ; à l'arrêt du zoom, elle ne bouge pas.

- [ ] C'est bien ce que je vois

### Étape 8 – Raccourci déjà pris (facultatif)

1. Quittez Wouzz. Lancez un outil qui réserve Ctrl + Maj + G, puis relancez Wouzz.

**Vous devez voir** : une notification « Raccourci indisponible » parle de Ctrl + Maj + G ; Ctrl + Maj + R, S et D marchent toujours.

- [ ] C'est bien ce que je vois

## Si quelque chose ne va pas

- Notez le numéro de l'étape et ce que vous voyez à la place ; une capture d'écran aide beaucoup.
- Répondez « Non, il y a un problème » à la question de l'assistant, en citant l'étape : il s'occupe de la correction et vous redonne la fiche à refaire.
