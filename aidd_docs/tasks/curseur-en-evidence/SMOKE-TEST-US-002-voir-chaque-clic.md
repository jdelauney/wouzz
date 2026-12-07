# Fiche de test – US-002 – Voir chaque clic (test groupé T4 et T5)

> À faire par vous, sur votre PC, comme un futur créateur. Durée : environ 10 minutes.
> L'assistant a déjà lancé les contrôles automatiques le 2026-12-07 : `cargo test` toute la suite verte (dont 75 tests de la bibliothèque) · `npm run test` 39 tests réussis · Clippy et `npm run check` sans erreur. Vous n'avez aucune commande à taper.

- **Ce que cette US apporte** : chaque clic gauche est marqué d'une onde violette, chaque clic droit d'une onde ambre à double cercle, à l'endroit exact du clic ; vos clics, doubles-clics et glisser-déposer marchent comme sans Wouzz.
- **Date** : 2026-12-07
- **Documents** : [la spec](SPEC-US-002-voir-chaque-clic.md) · [le plan](PLAN-SPEC-US-002-voir-chaque-clic.md) · [le rapport de relecture](revues/PLAN-SPEC-US-002-voir-chaque-clic/US-2026-12-06.md)

## Avant de commencer

- **Ouvrir l'application** : l'assistant a lancé Wouzz pour vous : l'icône de Wouzz est près de l'horloge, en bas à droite (au besoin derrière la petite flèche **^**), et l'anneau entoure votre curseur.
- **Si l'application n'est pas ouverte** (vous relisez la fiche plus tard) : dans VS Code, menu **Terminal** puis **Nouveau terminal** ; tapez `npm run tauri dev` puis **Entrée** ; attendez l'icône près de l'horloge. Pour l'arrêter à la fin : clic droit sur l'icône, **Quitter Wouzz** (ou cliquez dans le terminal, puis **Ctrl + C**).
- **Compte à utiliser** : aucun.
- **Ce qu'il vous faut** : le classeur Excel `Ventes 2026` (ou tout classeur vide) ; dans votre dossier **Documents**, un classeur `Budget.xlsx` (vide, fictif) et un dossier `Archives` ; un navigateur ouvert sur une page avec des liens ; si possible un second écran et un écran à 125 % ou 150 %.

## Ce que l'assistant a déjà prouvé (une ligne chacun)

- Clic gauche simulé : une onde apparaît, centrée sur le point du clic, et disparaît en environ 0,65 s.
- Clic droit simulé : une onde au bon endroit, effacée en environ 0,65 s (couleur et double cercle non vus).
- Double-clic : deux ondes ; glisser : une seule onde, à l'appui ; clic de la molette : aucune onde.

## Les étapes

Les points que l'assistant n'a pas pu voir à l'écran viennent d'abord.

### Étape 1 – Clic gauche : onde violette, brève, au bon endroit

1. Dans Excel, faites un clic gauche sur la cellule **C7**.
2. Cliquez ensuite sur cinq cellules différentes, le plus vite possible (environ 5 clics en une seconde), puis continuez à cliquer vite pendant une trentaine de secondes.

**Vous devez voir** : à chaque clic, une onde violette apparaît exactement sous la pointe du curseur et s'efface en moins d'une seconde ; avec les clics rapides, une onde par clic ; l'anneau reste fluide et Excel ne rame pas.

- [ ] C'est bien ce que je vois

### Étape 2 – Clic droit : onde ambre à double cercle

1. Faites un clic droit sur la cellule **C7**.
2. Fermez le menu d'Excel avec **Échap**.

**Vous devez voir** : une onde ambre (orangée) à double cercle, bien différente de l'onde violette du clic gauche ; le menu contextuel d'Excel (avec « Format de cellule ») s'ouvre normalement.

- [ ] C'est bien ce que je vois

### Étape 3 – Double-clic sur un fichier

1. Ouvrez l'Explorateur sur votre dossier **Documents**.
2. Double-cliquez sur `Budget.xlsx`.

**Vous devez voir** : deux ondes violettes, une par clic, et le classeur `Budget.xlsx` s'ouvre. Refermez-le.

- [ ] C'est bien ce que je vois

### Étape 4 – Glisser-déposer

1. Dans **Documents**, faites glisser `Budget.xlsx` sur le dossier `Archives` et relâchez.
2. Remettez le fichier à sa place si vous le souhaitez.

**Vous devez voir** : une seule onde, là où vous avez appuyé, rien au relâchement ; le fichier est bien déplacé dans `Archives`.

- [ ] C'est bien ce que je vois

### Étape 5 – Clic de la molette

1. Dans votre navigateur, cliquez avec la molette sur un lien.

**Vous devez voir** : aucune onde ; le lien s'ouvre dans un nouvel onglet.

- [ ] C'est bien ce que je vois

### Étape 6 – Second écran et échelle 125 % / 150 %

1. Si vous avez deux écrans, cliquez sur un bouton du second écran.
2. Clic droit sur le bureau > **Paramètres d'affichage** > **Échelle** : choisissez **125 %**, cliquez à plusieurs endroits ; puis **150 %**, et de même. Sur un écran 4K, refaites si vous en avez un. Remettez ensuite votre échelle habituelle.

**Vous devez voir** : à chaque fois, l'onde apparaît à l'endroit exact du clic, sur le bon écran, ronde et nette.

- [ ] C'est bien ce que je vois

### Étape 7 – Effets coupés : aucune onde

1. Clic droit sur l'icône de Wouzz près de l'horloge, **Couper les effets**.
2. Faites un clic gauche sur la cellule **C7**, puis un clic droit.
3. Rouvrez le menu de l'icône, **Activer les effets**.

**Vous devez voir** : effets coupés, aucune onde (et pas d'anneau) ; après « Activer les effets », les ondes reviennent.

- [ ] C'est bien ce que je vois

### Étape 8 – Fenêtre lancée en administrateur (limite attendue)

1. Dans le menu Démarrer, tapez `Bloc-notes`, puis choisissez **Exécuter en tant qu'administrateur** et acceptez.
2. Cliquez dans sa fenêtre.

**Vous devez voir** : soit une onde, soit aucune. Les deux sont acceptés : Windows ne transmet pas toujours ces clics à Wouzz (limite connue). Notez simplement ce que vous voyez.

- [ ] Noté : onde présente / onde absente (rayez la mention inutile)

## Si quelque chose ne va pas

- Notez le numéro de l'étape et ce que vous voyez à la place ; une capture d'écran aide beaucoup.
- Répondez « Non, il y a un problème » à la question de l'assistant, en citant l'étape : il s'occupe de la correction et vous redonne la fiche à refaire.
