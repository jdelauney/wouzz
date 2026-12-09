# Fiche de test – US-031 – Choisir la forme de la bulle

> À faire par vous, dans l'application, comme un futur utilisateur. Durée : environ 20 minutes.
> L'assistant a déjà lancé les contrôles automatiques (règles du code et types : 0 erreur · toute la suite de tests : verte, dont la largeur du rectangle 16:9, la bulle ramenée dans l'écran après un changement de forme, la bulle et son ombre entières contre chaque bord, la forme et l'ombre inconnues lues comme « rond » et « sans ombre » sans perdre le reste du fichier, la forme et l'ombre gardées à la relance) : vous n'avez aucune commande à taper.

- **Ce que cette US apporte** : dans Réglages > Bulle caméra, une « Forme » (rond, carré, rectangle 16:9) et un interrupteur « Ombre ». La bulle change aussitôt, l'image de la webcam est recadrée au centre sans être étirée, et la bulle reste entière à l'écran, ombre comprise. Forme et ombre sont gardées à la relance et portées par les préréglages.
- **Date** : 2026-12-08
- **Documents** : [la spec](SPEC-US-031-choisir-la-forme-de-la-bulle.md) · [le plan](PLAN-SPEC-US-031-choisir-la-forme-de-la-bulle.md) · [le rapport de relecture](revues/PLAN-SPEC-US-031-choisir-la-forme-de-la-bulle/US-2026-12-08.md)

## Avant de commencer

- **Ouvrir l'application** : Wouzz installé depuis l'installeur du 2026-12-09 (12:41). Attendez l'icône Wouzz près de l'horloge, puis allumez le général **Effets** dans le panneau (coupé au lancement). La bulle s'allume aussi par **Ctrl + Maj + C**.
- **Mettre vos vrais fichiers de côté** : Wouzz fermé, renommez dans `%APPDATA%\Wouzz\` `settings.json` en `settings.garde.json` et `presets.json` (s'il existe) en `presets.garde.json`. Au lancement, terminez l'accueil.
- **Compte à utiliser** : aucun
- **Ce qu'il vous faut** : une webcam ; un lecteur vidéo ; un second écran si possible (d'une autre échelle, idéalement).

## Les étapes

### Étape 1 – Les trois formes (critère 1)

1. Allumez la bulle caméra. Réglages > **Bulle caméra** > **Forme** : Rond, puis Carré, puis Rectangle. Placez votre visage au centre de la webcam.

**Vous devez voir** : un disque, un carré aux coins arrondis, un rectangle large (16:9) aux coins arrondis ; changement immédiat ; visage recadré, jamais étiré.

### Étape 2 – L'ombre (critère 1) — à regarder en priorité

1. Forme « Rectangle », activez **Ombre**, puis désactivez-la. Recommencez avec Rond et Carré.

**Vous devez voir** : une ombre douce tout autour de la bulle ; autour, le fond reste transparent (aucun cadre noir ou gris) ; l'ombre disparaît quand l'interrupteur est coupé.

### Étape 3 – Dans la vidéo (critère 1)

1. Rectangle + Ombre. Enregistrez 10 secondes, arrêtez, ouvrez le MP4.

**Vous devez voir** : le rectangle ombré dans la vidéo, visage non étiré, aucune fenêtre de Wouzz, aucun flash à l'apparition de la bulle.

### Étape 4 – Bords de l'écran (critère 2)

1. Rectangle + Ombre. Glissez la bulle contre le bord droit, lâchez, attendez une demi-seconde. Même chose à gauche, en haut et en bas.
2. Molette sur la bulle jusqu'à la taille maximale, puis contre le bord droit.
3. Bulle ronde près du bord droit, passez à Rectangle.
4. Cliquez juste à côté de la bulle, dans la zone d'ombre, sur une fenêtre dessous.

**Vous devez voir** : 1 à 3. bulle et ombre toujours entières (un dépassement bref pendant le glisser est attendu, elle revient à la pause) ; la molette garde le 16:9 ; 4. notez si le clic atteint la fenêtre dessous (une bande d'environ 21 px autour de la bulle peut le retenir).

### Étape 5 – Sous-titres au-dessus du rectangle

1. Sous-titres actifs, Rectangle posé en bas de l'écran. Enregistrez en parlant 10 secondes.

**Vous devez voir** : dans la vidéo, le bandeau posé au-dessus du rectangle, sans le recouvrir.

### Étape 6 – Relance (critère 3)

1. Carré + Ombre. Icône > **Quitter**, relancez, allumez **Effets** puis la bulle (Ctrl + Maj + C).

**Vous devez voir** : la bulle carrée et ombrée, à la même place.

### Étape 7 – Préréglage

1. Choisissez le préréglage « Tutoriel », puis changez la forme, puis l'ombre. Cliquez **Rétablir** dans « Bulle caméra ».

**Vous devez voir** : « Tutoriel » donne une bulle ronde sans ombre ; « (modifié) » apparaît au changement ; « Rétablir » ramène rond sans ombre et « (modifié) » disparaît.

### Étape 8 – Second écran (si disponible)

1. Glissez la bulle Rectangle + Ombre sur l'autre écran, contre ses bords, et changez de forme.

**Vous devez voir** : la bulle reste entière, ombrée, à la bonne taille (le dessin et la zone de la bulle coïncident), sans sauter d'un écran à l'autre.

Pour finir, Wouzz fermé : supprimez `settings.json` et `presets.json`, puis remettez `settings.garde.json` et `presets.garde.json` à leur nom d'origine.

## Choix faits par Pulse, à confirmer

- La forme se choisit par boutons (même composant que les autres choix des Réglages) ; « Carré » garde l'identifiant `rounded_square` des fichiers existants.
- Rectangle en 16:9, dont la « taille » (molette, 120 à 400 px) est la hauteur ; coins arrondis à 22 % de la hauteur (44 px pour une bulle de 200 px).
- Ombre : noire à 50 %, dans une marge de 21 px autour de la bulle (réduite de 32 à 21 px pour retenir moins de clics : l'ombre est un peu plus petite) ; « Tutoriel » est sans ombre.
- La bulle est ramenée dans l'écran entier (elle peut passer sous la barre des tâches), à l'ouverture, au changement de forme, à la molette et 80 ms après un glisser.
- Forme et ombre ne changent pas pendant un enregistrement : les Réglages y sont refusés, comme pour tout réglage (US-016).

## Résultat

- [ ] Tout est conforme
- [ ] Problème constaté (décrivez l'étape et ce que vous avez vu) :
