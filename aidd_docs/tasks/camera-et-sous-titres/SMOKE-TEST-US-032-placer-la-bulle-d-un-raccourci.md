# Fiche de test – US-032 – Placer la bulle d'un raccourci

> À faire par vous, dans l'application, comme un futur utilisateur. Durée : environ 20 minutes.
> L'assistant a déjà lancé les contrôles automatiques (règles du code et types : 0 erreur · toute la suite de tests : verte, dont les quatre coins dans la zone de travail (barre des tâches, second écran, ombre, trois formes), la bulle masquée ou en cours d'ouverture qui ignore les raccourcis, le plein écran sur tout l'écran de la bulle, Ctrl + Maj + 0 sans effet en plein écran, le retour à la taille d'avant, le plein écran jamais gardé, les cinq raccourcis réglables et leurs conflits, le bandeau des sous-titres qui reste en bas quand la bulle couvre l'image) : vous n'avez aucune commande à taper.

- **Ce que cette US apporte** : Ctrl + Maj + 1 à 4 placent la bulle caméra dans un coin (1 en haut à gauche, 2 en haut à droite, 3 en bas à gauche, 4 en bas à droite) de l'écran où elle se trouve. Ctrl + Maj + 0 met la webcam sur tout l'écran, à l'écran et dans la vidéo ; seul un raccourci de coin la ramène, à sa taille d'avant. Les cinq raccourcis sont réglables dans Réglages > Raccourcis.
- **Date** : 2026-12-08
- **Documents** : [la spec](SPEC-US-032-placer-la-bulle-d-un-raccourci.md) · [le plan](PLAN-SPEC-US-032-placer-la-bulle-d-un-raccourci.md) · [le rapport de relecture](revues/PLAN-SPEC-US-032-placer-la-bulle-d-un-raccourci/US-2026-12-08.md)

## Avant de commencer

- **Ouvrir l'application** : l'installeur généré, ou `npm run tauri dev` dans un terminal du dossier du projet (aucun autre cargo en cours). Attendez l'icône Wouzz près de l'horloge.
- **Mettre vos vrais fichiers de côté** : Wouzz fermé, renommez `%APPDATA%\Wouzz\settings.json` en `settings.garde.json`. Au lancement, terminez l'accueil.
- **Compte à utiliser** : aucun
- **Ce qu'il vous faut** : une webcam ; un lecteur vidéo ; un second écran si possible.

## Les étapes

### Étape 1 – Les quatre coins (critère 1)

1. Allumez la bulle caméra, activez l'ombre (Réglages > Bulle caméra). Pressez Ctrl + Maj + 1, 2, 3 puis 4.
2. Quittez Wouzz (icône > **Quitter**), relancez.

**Vous devez voir** : 1. la bulle va dans chaque coin, au-dessus de la barre des tâches, ombre entière, un petit espace au bord ; 2. la bulle est en bas à droite.

### Étape 2 – Second écran (si disponible)

1. Glissez la bulle sur l'autre écran, pressez Ctrl + Maj + 2.

**Vous devez voir** : elle va en haut à droite de cet écran, sans revenir sur l'écran principal.

### Étape 3 – Bulle masquée (critère 3)

1. Coupez la bulle caméra. Pressez Ctrl + Maj + 2, puis Ctrl + Maj + 0. Rallumez la bulle.

**Vous devez voir** : rien ne se passe ; la bulle revient à sa dernière place.

### Étape 4 – Plein écran (critère 2)

1. Bulle en bas à droite, pressez Ctrl + Maj + 0.
2. Pressez de nouveau Ctrl + Maj + 0, puis Échap ; essayez de glisser l'image et de tourner la molette.
3. Pressez Ctrl + Maj + 1.

**Vous devez voir** : 1. la webcam couvre tout l'écran, sans bordure ni coins ni ombre, image recadrée sans déformation ; notez si la barre des tâches reste par-dessus ; 2. rien ne change ; 3. la bulle revient à sa taille d'avant, en haut à gauche, avec sa forme et son ombre.

### Étape 5 – Plein écran dans la vidéo (critère 2)

1. Sous-titres actifs. Lancez un enregistrement, dites une phrase, pressez Ctrl + Maj + 0, dites une autre phrase, pressez Ctrl + Maj + 4, arrêtez. Ouvrez la vidéo sous-titrée.

**Vous devez voir** : pendant le plein écran, la vidéo ne montre que la webcam (notez si l'anneau ou l'affichage des touches s'y dessinent) ; la phrase dite en plein écran est en bas de l'image, lisible ; ensuite la bulle en bas à droite, à sa taille.

### Étape 6 – Relance après un plein écran

1. Ctrl + Maj + 3, puis Ctrl + Maj + 0. Quittez Wouzz par l'icône près de l'horloge, relancez.

**Vous devez voir** : la bulle en bas à gauche, à sa taille, pas en plein écran.

### Étape 7 – Rubrique « Raccourcis »

1. Réglages > **Raccourcis**.
2. Donnez Ctrl + Maj + 9 à « Bulle caméra en plein écran », essayez-le, puis **Rétablir**.
3. Donnez Ctrl + Maj + 1 au « Zoom en direct ».

**Vous devez voir** : 1. cinq lignes de plus : « Bulle caméra en haut à gauche », « … en haut à droite », « … en bas à gauche », « … en bas à droite » (Ctrl + Maj + 1 à 4) et « Bulle caméra en plein écran » (Ctrl + Maj + 0) ; 2. Ctrl + Maj + 9 met en plein écran, puis Ctrl + Maj + 0 revient ; 3. refus : déjà pris par « Bulle caméra en haut à gauche ».

Pour finir, Wouzz fermé : supprimez `settings.json`, puis remettez `settings.garde.json` à son nom d'origine.

## Choix faits par Pulse, à confirmer

- Coin à 24 px du bord de la zone de travail (ou la marge d'ombre si elle est plus grande).
- Plein écran sur l'écran entier de la bulle, barre des tâches comprise ; ni bordure, ni coins arrondis, ni ombre.
- Une forme ou une ombre changée pendant le plein écran s'applique au retour dans un coin.
- Raccourci ignoré pendant l'ouverture ou la fermeture de la bulle ; les raccourcis de la bulle passent l'un après l'autre.
- Un raccourci personnalisé déjà réglé sur Ctrl + Maj + 1 à 4 ou 0 revient à son origine (ces combinaisons sont désormais prises par la bulle).

## Résultat

- [ ] Tout est conforme
- [ ] Problème constaté (décrivez l'étape et ce que vous avez vu) :
