# Fiche de test – US-032 – Placer la bulle d'un raccourci

> À faire par vous, dans l'application, comme un futur utilisateur. Durée : environ 20 minutes.
> L'assistant a déjà lancé les contrôles automatiques (règles du code et types : 0 erreur · toute la suite de tests : verte, dont les quatre coins dans la zone de travail (barre des tâches, second écran, ombre, trois formes), la bulle masquée ou en cours d'ouverture qui ignore les raccourcis, le plein écran sur tout l'écran de la bulle, le plein écran qui ne se quitte que par un coin, le retour à la taille d'avant, le plein écran jamais gardé, les raccourcis réglables et leurs conflits, les anciennes combinaisons migrées, le bandeau des sous-titres qui reste en bas quand la bulle couvre l'image) : vous n'avez aucune commande à taper.

- **Ce que cette US apporte** : **Ctrl + Alt + pavé numérique** place la bulle caméra, comme la disposition des touches : **7** en haut à gauche, **9** en haut à droite, **1** en bas à gauche, **3** en bas à droite, sur l'écran où elle se trouve. **Ctrl + Alt + pavé 0** met la webcam sur tout l'écran, à l'écran et dans la vidéo ; seul un raccourci de coin la ramène, à sa taille d'avant. **Ctrl + Maj + C** allume ou éteint la bulle (T74). Ces raccourcis sont réglables dans Réglages > Raccourcis.
- **Date** : 2026-12-09 (mise à jour du test groupé : Ctrl + Alt + pavé à la place de Ctrl + Maj + 1 à 4 et 0, car avec Verr Num allumé Windows relâche Maj sur le pavé ; Ctrl + Maj + C)
- **Documents** : [la spec](SPEC-US-032-placer-la-bulle-d-un-raccourci.md) · [le plan](PLAN-SPEC-US-032-placer-la-bulle-d-un-raccourci.md) · [le rapport de relecture](revues/PLAN-SPEC-US-032-placer-la-bulle-d-un-raccourci/US-2026-12-08.md)

## Avant de commencer

- **Ouvrir l'application** : Wouzz installé depuis l'installeur du 2026-12-09 (12:41). Attendez l'icône Wouzz près de l'horloge, puis allumez le général **Effets** dans le panneau (coupé au lancement).
- **Mettre vos vrais fichiers de côté** : Wouzz fermé, renommez `%APPDATA%\Wouzz\settings.json` en `settings.garde.json`. Au lancement, terminez l'accueil.
- **Compte à utiliser** : aucun
- **Ce qu'il vous faut** : une webcam ; un clavier avec pavé numérique ; un lecteur vidéo ; un second écran si possible.

## Les étapes

### Étape 1 – Allumer et les quatre coins (critère 1)

1. Pressez **Ctrl + Maj + C** : la bulle s'allume. Activez l'ombre (Réglages > Bulle caméra).
2. **Verr Num allumé**, pressez Ctrl + Alt + pavé 7, 9, 1 puis 3.
3. **Verr Num éteint**, recommencez.
4. Quittez Wouzz (icône > **Quitter**), relancez, allumez **Effets** puis la bulle (Ctrl + Maj + C).

**Vous devez voir** : 1. la bulle apparaît ; un second Ctrl + Maj + C l'éteint, un troisième la rallume ; 2 et 3. la bulle va dans chaque coin, au-dessus de la barre des tâches, ombre entière, un petit espace au bord, dans les deux états de Verr Num ; 4. la bulle est à sa dernière place (en bas à droite).

### Étape 2 – Second écran (si disponible)

1. Glissez la bulle sur l'autre écran, pressez Ctrl + Alt + pavé 9.

**Vous devez voir** : elle va en haut à droite de cet écran, sans revenir sur l'écran principal.

### Étape 3 – Bulle masquée (critère 3)

1. Éteignez la bulle (Ctrl + Maj + C). Pressez Ctrl + Alt + pavé 9, puis Ctrl + Alt + pavé 0. Rallumez la bulle.

**Vous devez voir** : rien ne se passe tant qu'elle est éteinte ; la bulle revient à sa dernière place.

### Étape 4 – Plein écran (critère 2)

1. Bulle en bas à droite, pressez Ctrl + Alt + pavé 0.
2. Pressez de nouveau Ctrl + Alt + pavé 0, puis Échap ; essayez de glisser l'image et de tourner la molette.
3. Pressez Ctrl + Alt + pavé 7.

**Vous devez voir** : 1. la webcam couvre tout l'écran, sans bordure ni coins ni ombre, image recadrée sans déformation ; notez si la barre des tâches reste par-dessus ; 2. rien ne change ; 3. la bulle revient à sa taille d'avant, en haut à gauche, avec sa forme et son ombre.

### Étape 5 – Plein écran dans la vidéo (critère 2)

1. Sous-titres actifs. Lancez un enregistrement, dites une phrase, pressez Ctrl + Alt + pavé 0, dites une autre phrase, pressez Ctrl + Alt + pavé 3, arrêtez. Créez la version sous-titrée et ouvrez-la.

**Vous devez voir** : pendant le plein écran, la vidéo ne montre que la webcam (notez si l'anneau ou l'affichage des touches s'y dessinent) ; la phrase dite en plein écran est en bas de l'image, lisible ; ensuite la bulle en bas à droite, à sa taille. (Le retard des sous-titres incrustés est connu et en cours d'analyse : ne notez que la place du bandeau.)

### Étape 6 – Relance après un plein écran

1. Ctrl + Alt + pavé 1, puis Ctrl + Alt + pavé 0. Quittez Wouzz par l'icône près de l'horloge, relancez, allumez **Effets** puis la bulle.

**Vous devez voir** : la bulle en bas à gauche, à sa taille, pas en plein écran.

### Étape 7 – Rubrique « Raccourcis »

1. Réglages > **Raccourcis**.
2. Donnez Ctrl + Alt + 9 (rangée du haut) à « Bulle caméra en plein écran », essayez-le, puis **Rétablir**.
3. Donnez Ctrl + Maj + C au « Zoom en direct ».

**Vous devez voir** : 1. six lignes pour la bulle : « Bulle caméra » (Ctrl + Maj + C), « Bulle caméra en haut à gauche », « … en haut à droite », « … en bas à gauche », « … en bas à droite » et « Bulle caméra en plein écran », avec leurs combinaisons du pavé ; 2. Ctrl + Alt + 9 met en plein écran, puis un coin ramène la bulle ; après « Rétablir », Ctrl + Alt + pavé 0 refonctionne ; 3. refus : déjà pris par « Bulle caméra ».

Pour finir, Wouzz fermé : supprimez `settings.json`, puis remettez `settings.garde.json` à son nom d'origine.

## Choix faits par Pulse, à confirmer

- Coin à 24 px du bord de la zone de travail (ou la marge d'ombre si elle est plus grande).
- Plein écran sur l'écran entier de la bulle, barre des tâches comprise ; ni bordure, ni coins arrondis, ni ombre.
- Une forme ou une ombre changée pendant le plein écran s'applique au retour dans un coin.
- Raccourci ignoré pendant l'ouverture ou la fermeture de la bulle ; les raccourcis de la bulle passent l'un après l'autre.
- Les anciennes combinaisons de la bulle (Ctrl + Maj + 1 à 4 et 0, puis Ctrl + Maj + pavé) gardées dans un `settings.json` reviennent aux nouvelles origines.

## Résultat

- [ ] Tout est conforme
- [ ] Problème constaté (décrivez l'étape et ce que vous avez vu) :
