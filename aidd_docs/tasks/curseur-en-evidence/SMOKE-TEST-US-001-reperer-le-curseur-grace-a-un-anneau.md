# Fiche de test – US-001 – Repérer le curseur grâce à un anneau (test groupé T1 à T3)

> À faire par vous, sur votre PC, comme un futur créateur. Durée : environ 15 minutes (5 de plus avec un second écran à une autre échelle).
> L'assistant a déjà lancé les contrôles automatiques le 2026-12-07 : `cargo test` toute la suite verte (dont 75 tests de la bibliothèque) · `npm run test` 39 tests réussis · Clippy et `npm run check` sans erreur. Vous n'avez aucune commande à taper.

- **Ce que cette US apporte** : un anneau violet entoure votre curseur sur tous vos écrans, sans gêner vos clics ; vous le coupez, le réactivez ou quittez Wouzz depuis l'icône près de l'horloge.
- **Date** : 2026-12-07
- **Documents** : [la spec](SPEC-US-001-reperer-le-curseur-grace-a-un-anneau.md) · [le plan](PLAN-SPEC-US-001-reperer-le-curseur-grace-a-un-anneau.md) · [le rapport de relecture](revues/PLAN-SPEC-US-001-reperer-le-curseur-grace-a-un-anneau/US-2026-12-06.md)

## Avant de commencer

- **Ouvrir l'application** : l'assistant a lancé Wouzz pour vous. Wouzz n'a pas de fenêtre principale : regardez en bas à droite, près de l'horloge ; l'icône de Wouzz y est (au survol, l'infobulle dit « Wouzz »). Si elle n'y est pas, cliquez sur la petite flèche **^** à gauche des icônes : elle est peut-être rangée là.
- **Si l'application n'est pas ouverte** (vous relisez la fiche plus tard) : dans VS Code, menu **Terminal** puis **Nouveau terminal** ; tapez `npm run tauri dev` puis **Entrée** ; attendez que l'icône apparaisse près de l'horloge (une à deux minutes la première fois). Pour l'arrêter à la fin : clic droit sur l'icône, **Quitter Wouzz** (ou cliquez dans le terminal, puis **Ctrl + C**).
- **Compte à utiliser** : aucun.
- **Ce qu'il vous faut** : un classeur Excel quelconque (par exemple un classeur vide nommé `Ventes 2026`), VS Code ou une autre application à fond sombre, une vidéo quelconque à lire en plein écran ; si possible un second écran, et un écran réglé à 125 % ou 150 % (clic droit sur le bureau > **Paramètres d'affichage** > **Échelle**).

## Ce que l'assistant a déjà prouvé (une ligne chacun)

- Un seul Wouzz à la fois : un second lancement se ferme aussitôt (constaté par script).
- La fenêtre de l'anneau a les réglages « laisse passer les clics, jamais active, toujours au-dessus » et n'est jamais exclue de la capture (constaté par script).
- L'anneau se place bien centré sur le curseur, y compris sur le second écran (constaté par script ; le rendu à l'œil reste à voir ci-dessous).

## Les étapes

Les points que l'assistant n'a pas pu voir à l'écran viennent d'abord.

### Étape 1 – L'anneau suit le curseur, lisible sur fond clair et sombre

1. Ouvrez votre classeur Excel `Ventes 2026`.
2. Déplacez lentement la souris de la cellule **A1** à la cellule **F12**, puis faites des allers-retours rapides sur toute la feuille.
3. Ouvrez VS Code (ou une autre fenêtre sombre) et déplacez la souris dessus.

**Vous devez voir** : un anneau violet bordé d'un fin liseré sombre, centré sur la pointe du curseur, qui le suit sans retard visible ; il se lit aussi bien sur le blanc d'Excel que sur le fond sombre de VS Code.

- [ ] C'est bien ce que je vois

### Étape 2 – Les clics et la saisie passent à travers l'anneau

1. Dans Excel, posez le curseur sur l'onglet **Insertion** du ruban, en haut, et cliquez.
2. Double-cliquez sur la cellule **B4** et tapez : `1250`, puis **Entrée**.

**Vous devez voir** : l'onglet **Insertion** s'ouvre au premier clic ; la cellule B4 contient `1250`. Tout se passe comme si l'anneau n'existait pas.

- [ ] C'est bien ce que je vois

### Étape 3 – Au-dessus du menu Démarrer et de la barre des tâches

1. Appuyez sur la touche **Windows** pour ouvrir le menu Démarrer.
2. Posez le curseur sur **Paramètres**, puis promenez-le sur plusieurs icônes du menu pendant une dizaine de secondes.
3. Fermez le menu (**Échap**), puis passez le curseur sur la barre des tâches, en bas.

**Vous devez voir** : l'anneau reste visible par-dessus le menu Démarrer et par-dessus la barre des tâches, sans disparaître ni clignoter. S'il passe derrière le menu Démarrer, notez-le (c'est le risque connu de cette US).

- [ ] C'est bien ce que je vois

### Étape 4 – Écran à 125 % et 150 %, écran 4K si vous en avez un

1. Clic droit sur le bureau > **Paramètres d'affichage** > **Échelle** : choisissez **125 %**. Revenez au bureau et déplacez la souris.
2. Refaites avec **150 %**.
3. Si vous avez un écran 4K, refaites sur cet écran.
4. Remettez votre échelle habituelle.

**Vous devez voir** : à chaque échelle, l'anneau reste rond, net, centré sur la pointe du curseur, et garde à peu près la même taille apparente.

- [ ] C'est bien ce que je vois

### Étape 5 – Deux écrans (si vous en avez deux)

1. Glissez le curseur de l'écran principal vers le second écran, puis revenez.
2. Si les deux écrans n'ont pas la même échelle, regardez la taille de l'anneau de chaque côté.

**Vous devez voir** : l'anneau passe sur le second écran avec le curseur, toujours centré, avec la même taille apparente sur les deux écrans.

- [ ] C'est bien ce que je vois (ou : un seul écran, étape sautée)

### Étape 6 – Curseur masqué par Windows

1. Ouvrez une vidéo quelconque dans le lecteur **Films et TV** (ou **Lecteur multimédia**) et passez-la en plein écran.
2. Ne touchez plus la souris pendant quelques secondes, jusqu'à ce que Windows masque le curseur.
3. Bougez la souris.

**Vous devez voir** : l'anneau disparaît en même temps que le curseur, puis revient dès que vous bougez la souris.

- [ ] C'est bien ce que je vois

### Étape 7 – Couper, réactiver les effets

1. Faites un clic droit sur l'icône de Wouzz près de l'horloge.
2. Choisissez **Couper les effets**.
3. Rouvrez le menu de l'icône et lisez la deuxième ligne.
4. Choisissez **Activer les effets**.
5. Ouvrez le menu, choisissez **Couper les effets**, et aussitôt rouvrez-le et choisissez **Activer les effets** (deux fois de suite, vite).

**Vous devez voir** : après « Couper les effets », plus d'anneau et le menu propose **Activer les effets** ; après « Activer les effets », l'anneau est de retour. Après les bascules rapides, l'anneau et le libellé du menu concordent (anneau visible = menu « Couper les effets »).

- [ ] C'est bien ce que je vois

### Étape 8 – Session verrouillée

1. Appuyez sur **Windows + L** pour verrouiller la session, puis déverrouillez-la.
2. Bougez la souris.

**Vous devez voir** : l'anneau est de nouveau là autour du curseur.

- [ ] C'est bien ce que je vois

### Étape 9 – Un seul Wouzz à la fois

1. Ouvrez l'Explorateur, allez dans le dossier du projet, puis `src-tauri\target\debug`.
2. Double-cliquez sur `wouzz.exe` alors que Wouzz tourne déjà.

**Vous devez voir** : rien de nouveau : toujours une seule icône près de l'horloge et un seul anneau autour du curseur.

- [ ] C'est bien ce que je vois

### Étape 10 – Quitter Wouzz (à faire en dernier)

1. Clic droit sur l'icône de Wouzz, **Quitter Wouzz**.

**Vous devez voir** : l'icône disparaît de la zone de notification et l'anneau disparaît. Wouzz se ferme en une seconde ou deux, sans rester figé.

- [ ] C'est bien ce que je vois

Pour reprendre les autres fiches, relancez Wouzz (voir « Avant de commencer »).

## Si quelque chose ne va pas

- Notez le numéro de l'étape et ce que vous voyez à la place ; une capture d'écran aide beaucoup (l'anneau, lui, apparaît sur les captures).
- Répondez « Non, il y a un problème » à la question de l'assistant, en citant l'étape : il s'occupe de la correction et vous redonne la fiche à refaire.
