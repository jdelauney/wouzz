# Fiche de test – US-018 – Personnaliser les raccourcis

> À faire par vous, dans l'application, comme un futur utilisateur. Durée : environ 20 minutes.
> L'assistant a déjà lancé les contrôles automatiques (règles du code et types : 0 erreur · toute la suite de tests : verte, dont les combinaisons acceptées et refusées (lettre seule, Échap, Entrée), un raccourci pris par une autre action de Wouzz, les combinaisons réservées par Windows, « Rétablir », un échange de raccourcis entre deux actions retrouvé à la relance, l'entrée abîmée écartée seule, un raccourci bloqué au lancement qui n'empêche plus de changer les autres) : vous n'avez aucune commande à taper.

- **Ce que cette US apporte** : une rubrique « Raccourcis » dans les Réglages. Vous cliquez sur le raccourci d'une action, vous pressez la combinaison voulue, et elle marche aussitôt dans toutes les applications, même après une relance. Un raccourci déjà pris est refusé avec un message, l'ancien est gardé. « Rétablir » ramène celui d'origine. Wouzz a aussi sa propre icône.
- **Date** : 2026-12-08
- **Documents** : [la spec](SPEC-US-018-personnaliser-les-raccourcis.md) · [le plan](PLAN-SPEC-US-018-personnaliser-les-raccourcis.md) · [le rapport de relecture](revues/PLAN-SPEC-US-018-personnaliser-les-raccourcis/US-2026-12-08.md)

## Avant de commencer

- **Ouvrir l'application** : Wouzz installé depuis l'installeur du 2026-12-09 (12:41). Attendez l'icône Wouzz près de l'horloge. Allumez le général **Effets** dans le panneau (coupé au lancement) pour voir le zoom et le projecteur.
- **Mettre vos vrais fichiers de côté** : Wouzz fermé, renommez `%APPDATA%\Wouzz\settings.json` en `settings.garde.json`. Au lancement, terminez l'accueil.
- **Compte à utiliser** : aucun
- **Ce qu'il vous faut** : le Bloc-notes ; pour l'étape 5, un logiciel qui pose un raccourci global (outil de capture d'écran, gestionnaire de presse-papiers…).

## Les étapes

### Étape 1 – L'icône (T62)

1. Regardez la zone de notification près de l'horloge (flèche « Afficher les icônes cachées » si besoin), puis la barre des tâches, Réglages ouverts.

**Vous devez voir** : l'icône Wouzz (carré sombre arrondi, anneau violet, W clair, curseur), nette, coins transparents, sans liseré noir, dans les deux endroits. En 16 px, le curseur n'est plus lisible : c'est attendu.

### Étape 2 – La liste

1. Icône > **Réglages** > rubrique **Raccourcis** (la dernière).

**Vous devez voir** : en tête, « Enregistrer ou arrêter » (Ctrl + Maj + R), « Projecteur » (Ctrl + Maj + S), « Zoom en direct » (Ctrl + Maj + G), « Annoter (maintenir) » (Ctrl + Maj + D) ; puis les lignes ajoutées par les US-032 et suivantes : « Bulle caméra » (Ctrl + Maj + C) et les cinq places de la bulle (Ctrl + Alt + pavé 7, 9, 1, 3, 0) ; chacune dans une capsule ; chaque « Rétablir » grisé ; le texte d'aide parle de « F5 à F11 seule ».

### Étape 3 – Changer le zoom (critère 1)

1. Cliquez sur la capsule du **Zoom en direct**. Elle affiche « Pressez votre raccourci… ».
2. Pressez **Ctrl + Alt + Z**.
3. Mettez le Bloc-notes au premier plan, pressez **Ctrl + Alt + Z**, puis **Ctrl + Maj + G**.

**Vous devez voir** : 2. la capsule affiche « Ctrl + Alt + Z », « Rétablir » devient actif ; 3. le zoom en direct se déclenche avec Ctrl + Alt + Z, plus avec Ctrl + Maj + G.

### Étape 4 – Relance (critère 1)

1. Icône > **Quitter**, puis relancez Wouzz.
2. Réglages > Raccourcis, puis Ctrl + Alt + Z dans le Bloc-notes.

**Vous devez voir** : Ctrl + Alt + Z toujours sur le zoom, et il répond.

### Étape 5 – Refus (critère 2)

1. Capsule du zoom, pressez **Ctrl + Maj + S**.
2. Capsule du zoom, pressez **F12**.
3. Capsule du zoom, pressez **Z** seul.
4. Capsule du zoom, pressez **Ctrl + Maj + R**.
5. Capsule du zoom, pressez **Échap**.
6. Capsule du zoom, pressez la combinaison globale de votre autre logiciel.

**Vous devez voir** :
1. un message sous la capsule : déjà pris par « Projecteur » ;
2. « Ce raccourci est réservé par Windows. » ;
3. un message demandant d'ajouter Ctrl ou Alt ;
4. aucun enregistrement ne démarre, message : déjà pris par « Enregistrer ou arrêter » ;
5. la capsule revient sans message ;
6. un message « Le raccourci de « Zoom en direct » (…) est déjà pris par une autre application. L'ancien est gardé. ».

Chaque fois, le zoom garde Ctrl + Alt + Z.

### Étape 6 – Échanger deux raccourcis

1. Donnez **Ctrl + Maj + G** (libéré par le zoom) à **Enregistrer ou arrêter**.
2. Quittez, relancez, ouvrez Réglages > Raccourcis.

**Vous devez voir** : l'enregistrement sur Ctrl + Maj + G, le zoom sur Ctrl + Alt + Z ; l'infobulle de l'icône annonce Ctrl + Maj + G.

### Étape 7 – Rétablir (critère 3)

1. Cliquez **Rétablir** sur l'enregistrement, puis sur le zoom.

**Vous devez voir** : Ctrl + Maj + R et Ctrl + Maj + G reviennent, « Rétablir » se grise ; dans le Bloc-notes, Ctrl + Maj + G déclenche le zoom.

### Étape 8 – Fermer pendant la capture

1. Cliquez sur une capsule, puis fermez les Réglages sans rien presser.
2. Dans le Bloc-notes, pressez Ctrl + Maj + G.

**Vous devez voir** : le zoom répond (les raccourcis ont été reposés).

Pour finir, Wouzz fermé : supprimez `settings.json`, puis remettez `settings.garde.json` à son nom d'origine.

## Choix faits par Pulse, à confirmer

- F12 seule est refusée (Windows la réserve à son débogueur) : seules F5 à F11 sont acceptées sans Ctrl ni Alt. La spec disait « F5 à F12 ».
- Liste des combinaisons réservées : Alt + Tab, Alt + Échap, Alt + F4, Ctrl + Alt + Suppr, Ctrl + Échap, Ctrl + Maj + Échap, Win + Tab, F12 seule, Win + A/D/E/I/L/M/P/R/S/V/X ; une combinaison réservée absente de cette liste reçoit le message « autre application ».
- Rubrique « Raccourcis » placée en dernier dans les Réglages ; libellés des combinaisons dans l'ordre « Ctrl + Alt + Maj + Win ».
- Pendant la capture, tous les raccourcis de Wouzz sont suspendus, puis reposés à la fin, à la perte du focus ou à la fermeture des Réglages (minuteur de secours de 120 s).
- Un raccourci bloqué par un autre logiciel au lancement n'empêche pas de changer les autres actions ; il est noté au journal.
- La barre d'enregistrement et l'accueil lisent le raccourci à leur ouverture.

## Résultat

- [ ] Tout est conforme
- [ ] Problème constaté (décrivez l'étape et ce que vous avez vu) :
