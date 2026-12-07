# Fiche de test – US-015 – Mettre l'enregistrement en pause

> À faire par vous, dans l'application, comme un futur utilisateur. Durée : environ 20 minutes.
> L'assistant a déjà lancé les contrôles automatiques (règles du code et types : 0 erreur · toute la suite de tests : verte) : vous n'avez aucune commande à taper.

- **Ce que cette US apporte** : un bouton « Pause » dans la barre et une entrée « Mettre en pause » dans le menu de l'icône ; en pause, « PAUSE », voyant ambre fixe, chrono figé ; « Reprendre » relance après un « 3, 2, 1 » ; la vidéo ne contient rien des pauses et dure le temps enregistré ; « Arrêter » ou Ctrl + Maj + R en pause donne la vidéo jusqu'à la pause.
- **Date** : 2026-12-07
- **Documents** : [la spec](SPEC-US-015-mettre-l-enregistrement-en-pause.md) · [le plan](PLAN-SPEC-US-015-mettre-l-enregistrement-en-pause.md) · [le rapport de relecture](revues/PLAN-SPEC-US-015-mettre-l-enregistrement-en-pause/US-2026-12-07.md)

## Avant de commencer

- **Ouvrir l'application** : l'assistant l'a lancée pour vous (`npm run tauri dev`). Attendez l'icône Wouzz près de l'horloge.
- **Si l'application n'est pas ouverte** : dans un terminal du dossier du projet, tapez `npm run tauri dev` puis **Entrée** (aucun autre cargo en cours). Pour l'arrêter : **Ctrl + C** dans ce terminal.
- **Compte à utiliser** : aucun
- **Ce qu'il vous faut** : deux classeurs fictifs (« Ventes 2026 », « Budget 2027 »), un micro ; pour l'étape 6, une vidéo qui joue dans le navigateur.

## Les étapes

### Étape 1 – Pause pendant le chargement d'un classeur (critère 1)

1. Ouvrez « Ventes 2026 », démarrez l'enregistrement et attendez la fin du « 3, 2, 1 ».
2. Cliquez sur **Pause** dans la barre. Ouvrez « Budget 2027 » en parlant, puis cliquez sur **Reprendre**.
3. Après le « 3, 2, 1 », **ne touchez plus la souris** pendant 5 s, puis parlez 10 s et cliquez sur **Arrêter**.

**Vous devez voir** : dans la vidéo, on passe de « Ventes 2026 » à « Budget 2027 » déjà ouvert, dès la reprise (pas seulement au premier mouvement de souris) ; rien de ce que vous avez dit pendant la pause ; pas de « 3, 2, 1 » de reprise.

- [ ] C'est bien ce que je vois

### Étape 2 – Barre en pause (critère 3)

1. Pendant un enregistrement, cliquez sur **Pause** et attendez 30 s.
2. Activez « Réduire les animations » dans Windows (Paramètres > Accessibilité > Effets visuels > Effets d'animation : désactivés), puis recommencez.

**Vous devez voir** : « PAUSE » en ambre, voyant ambre fixe, chrono immobile, bouton « Reprendre » ; la barre garde la même largeur entre « REC » et « PAUSE » ; à la reprise, le chrono repart du même chiffre ; avec « Réduire les animations », aucun voyant ne clignote.

- [ ] C'est bien ce que je vois

### Étape 3 – Durée et synchronisation (critère 1)

1. Enregistrez 2 min en parlant, mettez en pause 1 min, reprenez et enregistrez 1 min en claquant des mains de temps en temps. Arrêtez.

**Vous devez voir** : la fenêtre de fin et la vidéo durent environ 3 min ; après la reprise, le claquement est calé sur l'image.

- [ ] C'est bien ce que je vois

### Étape 4 – Arrêter en pause (critère 2)

1. Mettez en pause à un chrono noté (par exemple 03:40), puis cliquez sur **Arrêter**.
2. Dans une autre prise, mettez en pause, puis pressez **Ctrl + Maj + R**.
3. Dans une troisième, cliquez sur **Reprendre**, puis pressez **Ctrl + Maj + R** pendant le « 3, 2, 1 ».

**Vous devez voir** : à chaque fois, la fenêtre de fin annonce la durée du chrono à la pause, et la vidéo s'arrête à l'instant de la pause.

- [ ] C'est bien ce que je vois

### Étape 5 – Menu de l'icône, barre cachée

1. Pendant un enregistrement, cachez la barre sous une fenêtre. Clic droit sur l'icône : **Mettre en pause**.
2. Survolez l'icône, puis rouvrez le menu et choisissez **Reprendre**.
3. Arrêtez, puis rouvrez le menu.

**Vous devez voir** : l'infobulle dit « Wouzz – enregistrement en pause » ; le menu propose « Reprendre » ; « Reprendre » montre le « 3, 2, 1 » ; après l'arrêt, l'entrée redevient « Mettre en pause », grisée. Dites si vous préférez que cette entrée disparaisse hors enregistrement.

- [ ] C'est bien ce que je vois

### Étape 6 – Son du PC et fluidité

1. « Son du PC » coché, une vidéo joue. Enregistrez, mettez en pause 30 s, reprenez, puis bougez beaucoup la souris pendant 1 min.

**Vous devez voir** : rien du son de la pause dans la vidéo ; après la reprise, le son du PC est calé sur l'image et la vidéo reste fluide.

- [ ] C'est bien ce que je vois

### Étape 7 – Cas particuliers

1. Double-cliquez vite sur **Pause**.
2. Débranchez le micro pendant une pause, puis reprenez.
3. Cliquez deux fois sur **Reprendre** pendant le « 3, 2, 1 ».

**Vous devez voir** : une seule pause, puis « Reprendre » ; après le micro débranché, la suite est muette avec une notification (notez si elle arrive pendant la pause ou à la reprise) ; le second « Reprendre » ne relance rien.

- [ ] C'est bien ce que je vois

## Si quelque chose ne va pas

- Notez le numéro de l'étape et ce que vous voyez à la place ; une capture d'écran aide beaucoup.
- Répondez « Non, il y a un problème » à la question de l'assistant, en citant l'étape : il s'occupe de la correction et vous redonne la fiche à refaire.
