# Fiche de test – US-008 – Assombrir l'écran autour du curseur (projecteur)

> À faire par vous, dans l'application, comme un futur utilisateur. Durée : environ 15 minutes.
> L'assistant a déjà lancé les contrôles automatiques (règles du code et types : 0 erreur · toute la suite de tests : verte) : vous n'avez aucune commande à taper.

- **Ce que cette US apporte** : effets allumés, Ctrl + Maj + S assombrit tous les écrans sauf un cercle autour du curseur, qui le suit, avec un fondu bref ; les clics traversent ; un enregistrement continue et montre le projecteur.
- **Date** : 2026-12-07
- **Documents** : [la spec](SPEC-US-008-assombrir-l-ecran-autour-du-curseur.md) · [le plan](PLAN-SPEC-US-008-assombrir-l-ecran-autour-du-curseur.md) · [le rapport de relecture](revues/PLAN-SPEC-US-008-assombrir-l-ecran-autour-du-curseur/US-2026-12-07.md)

## Avant de commencer

- **Ouvrir l'application** : Wouzz installé depuis l'installeur du 2026-12-09 (12:41). Attendez l'icône Wouzz près de l'horloge.
- **Au lancement, les effets sont coupés** (décision du test groupé, 2026-12-09) : allumez-les depuis l'icône avant l'étape 1.
- **Compte à utiliser** : aucun
- **Ce qu'il vous faut** : un classeur Excel fictif « Ventes 2026 » avec quelques chiffres ; si possible un second écran.

## Les étapes

### Étape 1 – Allumer le projecteur (critère 1)

1. Vérifiez que les effets sont activés (icône Wouzz près de l'horloge).
2. Pressez **Ctrl + Maj + S**.
3. Déplacez la souris lentement, puis vite, jusqu'au ruban d'Excel.

**Vous devez voir** : en environ 0,2 s, tout l'écran s'assombrit sauf un cercle clair d'environ 160 px de rayon autour du curseur ; l'anneau reste visible au centre ; le cercle suit le curseur sans retard ni saccade.

- [ ] C'est bien ce que je vois

### Étape 2 – Le bandeau des touches reste net

1. Projecteur allumé, cliquez dans une cellule d'Excel et pressez **Ctrl + C**.
2. Pendant que « Ctrl + C » s'affiche en bas de l'écran, bougez la souris en rond.

**Vous devez voir** : le bandeau des touches reste clair et net, sans clignoter sous le voile sombre ; Ctrl + Maj + S lui-même, raccourci de Wouzz, n'y apparaît jamais.

- [ ] C'est bien ce que je vois

### Étape 3 – Les clics traversent (critère 3)

1. Projecteur allumé, cliquez sur l'onglet **Données** d'Excel, hors du cercle, dans la zone sombre.
2. Cliquez dans une cellule et tapez `42`.

**Vous devez voir** : l'onglet « Données » s'ouvre ; `42` s'écrit dans la cellule.

- [ ] C'est bien ce que je vois

### Étape 4 – Éteindre, et double appui (critère 2)

1. Pressez de nouveau **Ctrl + Maj + S**.
2. Pressez **Ctrl + Maj + S** deux fois très vite.

**Vous devez voir** : l'écran redevient normal en un fondu bref ; au double appui, un début d'assombrissement qui repart en arrière, sans clignotement.

- [ ] C'est bien ce que je vois

### Étape 5 – Effets coupés (critère 2)

1. Allumez le projecteur, puis coupez les effets depuis l'icône Wouzz près de l'horloge.
2. Pressez **Ctrl + Maj + S**.
3. Réactivez les effets.

**Vous devez voir** : l'écran redevient normal en fondu ; Ctrl + Maj + S n'allume rien tant que les effets sont coupés ; après réactivation, le projecteur reste éteint jusqu'au prochain appui.

- [ ] C'est bien ce que je vois

### Étape 6 – Pendant un enregistrement (critère 1)

1. Pressez **Ctrl + Maj + R** : l'enregistrement démarre.
2. Pressez **Ctrl + Maj + S**, pointez le bouton « Actualiser » d'Excel, puis pressez **Ctrl + Maj + S** à nouveau.
3. Pressez **Ctrl + Maj + R** pour arrêter, puis ouvrez la vidéo (dossier Vidéos\Wouzz).

**Vous devez voir** : l'enregistrement n'a pas été interrompu ; la vidéo montre l'écran assombri autour d'« Actualiser », puis l'écran normal ; la barre d'enregistrement n'y apparaît pas.

- [ ] C'est bien ce que je vois

### Étape 7 – Deux écrans (si possible)

1. Avec deux écrans, allumez le projecteur, curseur sur l'écran principal.
2. Passez le curseur sur le second écran.
3. Projecteur allumé, débranchez le second écran, puis rebranchez-le.

**Vous devez voir** : le second écran est assombri en entier ; le cercle suit le curseur, de même taille apparente même si les échelles diffèrent (100 % et 150 %) ; au débranchement, plus aucune zone sombre ne traîne en moins d'une seconde ; au rebranchement, il est assombri à son tour.

- [ ] C'est bien ce que je vois

### Étape 8 – Fluidité

1. Projecteur allumé, sur l'écran le plus grand, bougez la souris vite pendant 10 secondes.

**Vous devez voir** : l'anneau et le cercle restent fluides, sans à-coups.

- [ ] C'est bien ce que je vois

### Étape 9 – Relance

1. Allumez le projecteur, quittez Wouzz depuis l'icône, puis relancez-le.

**Vous devez voir** : écran normal, sans projecteur, et les effets coupés.

- [ ] C'est bien ce que je vois

### Étape 10 – Raccourci déjà pris (facultatif)

1. Quittez Wouzz. Lancez une application qui réserve Ctrl + Maj + S de façon globale (un outil de capture configuré sur ce raccourci), puis relancez Wouzz.
2. Faites l'inverse avec Ctrl + Maj + R si possible.

**Vous devez voir** : une notification Windows « Raccourci indisponible » nomme le raccourci pris ; l'autre raccourci marche toujours (Ctrl + Maj + R démarre l'enregistrement, ou Ctrl + Maj + S allume le projecteur).

- [ ] C'est bien ce que je vois

## Si quelque chose ne va pas

- Notez le numéro de l'étape et ce que vous voyez à la place ; une capture d'écran aide beaucoup.
- Répondez « Non, il y a un problème » à la question de l'assistant, en citant l'étape : il s'occupe de la correction et vous redonne la fiche à refaire.
