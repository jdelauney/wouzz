# Fiche de test – US-006 – Retrouver la vidéo à la fin (test groupé T20 et T21)

> À faire par vous, sur votre PC, comme un futur créateur. Durée : environ 25 minutes.
> L'assistant a déjà lancé les contrôles automatiques le 2026-12-07 : `cargo test` toute la suite verte (dont 75 tests de la bibliothèque, et les tests `video_finish` et `video_rename`) · `npm run test` 39 tests réussis · Clippy et `npm run check` sans erreur. Vous n'avez aucune commande à taper.

- **Ce que cette US apporte** : à l'arrêt d'un enregistrement, la fenêtre de fin montre le nom et la durée de votre vidéo ; vous la renommez au clavier, l'ouvrez ou la retrouvez dans son dossier en un clic, sans jamais perdre ni écraser une vidéo.
- **Date** : 2026-12-07
- **Documents** : [la spec](SPEC-US-006-retrouver-la-video-a-la-fin.md) · [le plan](PLAN-SPEC-US-006-retrouver-la-video-a-la-fin.md) · [le rapport de relecture](revues/PLAN-SPEC-US-006-retrouver-la-video-a-la-fin/US-2026-12-07.md) · [l'audit de sécurité](../../securite/2026-12-07-US-001-US-002-US-003-US-004-US-005-US-007-US-006.md)

## Avant de commencer

- **Ouvrir l'application** : l'assistant a lancé Wouzz pour vous : l'icône de Wouzz est près de l'horloge, en bas à droite (au besoin derrière la petite flèche **^**), et l'anneau entoure votre curseur.
- **Si l'application n'est pas ouverte** (vous relisez la fiche plus tard) : dans VS Code, menu **Terminal** puis **Nouveau terminal** ; tapez `npm run tauri dev` puis **Entrée** ; attendez l'icône près de l'horloge. Pour l'arrêter à la fin : clic droit sur l'icône, **Quitter Wouzz** (ou cliquez dans le terminal, puis **Ctrl + C**).
- **Compte à utiliser** : aucun.
- **Ce qu'il vous faut** : votre dossier Vidéos\Wouzz ouvert dans l'Explorateur ; facultatif, **Process Explorer** de Microsoft s'il est déjà installé sur votre PC (pour l'étape 3).

## Ce que l'assistant a déjà prouvé (une ligne chacun)

- À l'arrêt : la fenêtre de fin montre le nom (`2026-12-07 00-39` + `.mp4`) et la durée ; **Ouvrir** lance le lecteur de Windows ; **Afficher dans le dossier** ouvre l'Explorateur, la vidéo sélectionnée ; « Vidéo introuvable » après suppression (critère 1, sur l'app réelle).
- Renommer en `TCD – épisode 1` : « Renommée : TCD – épisode 1.mp4 », fichier renommé (critère 2).
- Nom pris (casse comprise), caractères `\ / : * ? " < > |`, nom vide, `CON`, point final : message, fichier inchangé (critère 3, tests et app réelle).

L'écran attendu à l'arrêt :

![Fenêtre de fin attendue](../../captures/US-006/T20-critere-1-ordinateur.png)

Ces images restent sur cet ordinateur, jusqu'à l'envoi de l'US.

## Les étapes

Les points que l'assistant n'a pas pu voir à l'écran viennent d'abord.

### Étape 1 – Fenêtre de fin activable quand un nouvel enregistrement a démarré

1. **Ctrl + Maj + R**, enregistrez 5 secondes, **Ctrl + Maj + R**. La fenêtre de fin s'ouvre en haut au centre ; ne cliquez pas dedans.
2. Aussitôt, pressez **Ctrl + Maj + R** pour démarrer un nouvel enregistrement.
3. Pendant ce nouvel enregistrement, cliquez dans le champ **Nom de la vidéo** de la première fenêtre de fin, tapez `Essai pendant enregistrement`, puis **Échap**.
4. Arrêtez l'enregistrement (**Ctrl + Maj + R**).

**Vous devez voir** : la fenêtre de fin ne vous a pas volé le clavier au démarrage du nouvel enregistrement ; quand vous cliquez dedans, le champ prend la saisie ; **Échap** ferme la fenêtre. Au geste 4, une nouvelle fenêtre de fin s'ouvre pour la seconde vidéo (une fenêtre par vidéo, la plus récente devant).

- [ ] C'est bien ce que je vois

### Étape 2 – Clic juste sous la carte

1. Fenêtre de fin ouverte, cliquez sur le bureau (ou une fenêtre) juste sous la carte, à 1 ou 2 cm de son bord bas, puis à 5 cm.

**Vous devez voir** : le clic atteint ce qui est dessous (le bureau ou la fenêtre) ; la fenêtre de fin n'a pas de grand cadre transparent qui bloque les clics, sa hauteur colle à la carte.

- [ ] C'est bien ce que je vois

### Étape 3 – Vidéo verrouillée juste après l'arrêt

1. Enregistrez 10 secondes, arrêtez. Dès que la vidéo est prête, tapez `Verrou test` dans le champ et **Entrée**.
2. Si le renommage est refusé avec « ouverte dans un autre programme », réessayez toutes les 10 secondes et notez au bout de combien de temps il passe.
3. Si vous avez Process Explorer : pendant le refus, menu **Find** > **Find Handle or DLL…**, tapez le nom de la vidéo (par exemple `2026-12-07 15-20`), **Search**, et notez le programme listé.

**Vous devez voir** : idéalement, le renommage passe tout de suite. Sinon, le message est clair, l'ancien nom est gardé, et le renommage passe après le verrou. Wouzz relâche la vidéo en moins d'1 ms : le verrou vient d'un autre programme (antivirus, indexeur, aperçu de l'Explorateur). Notez s'il se reproduit, sa durée, et le programme si vous l'avez trouvé.

- [ ] Noté : pas de verrou / verrou de …… s, programme : …………

### Étape 4 – Test du cambrioleur n°3 : noms piégés

Faites un enregistrement de 5 secondes, puis, dans la fenêtre de fin, essayez chaque nom ci-dessous dans le champ, suivi d'**Entrée** (effacez le champ avant chacun) :

1. `..\..\Bureau\piège`
2. `CON`
3. `COM0`
4. `<img src=x onerror=alert(1)>`
5. Un nom très long : maintenez la touche **x** enfoncée une quinzaine de secondes (plusieurs centaines de caractères).
6. Le nom d'une autre vidéo de votre dossier Vidéos\Wouzz, avec une autre casse (par exemple `tcd – ÉPISODE 1` si `TCD – épisode 1.mp4` existe, sinon une date existante en minuscules).

Après chaque essai, regardez votre dossier Vidéos\Wouzz et votre Bureau.

**Vous devez voir** : à chaque fois, soit un refus en français sous le champ (avec « La vidéo garde son nom »), soit le texte affiché tel quel ; jamais de boîte d'alerte ni de script exécuté ; aucun fichier créé sur le Bureau ni hors de Vidéos\Wouzz ; aucune vidéo remplacée ; la vidéo garde son ancien nom. Pour le nom déjà pris (6), un nom libre vous est proposé.

- [ ] C'est bien ce que je vois

### Étape 5 – Arrêt d'un enregistrement : nom, durée, finalisation

1. **Ctrl + Maj + R**, enregistrez environ 4 minutes, puis **Ctrl + Maj + R**.
2. Regardez la fenêtre de fin dès son ouverture.

**Vous devez voir** : peut-être brièvement « Finalisation de la vidéo… » avec une roue, champ et boutons inactifs ; puis la carte de l'image ci-dessus : le nom par date et heure sélectionné dans le champ, `.mp4` à côté, **Renommer**, « Durée » (par exemple 4 min 12 s), « Dossier Vidéos\Wouzz », **Ouvrir**, **Afficher dans le dossier**, **Fermer Échap**.

- [ ] C'est bien ce que je vois

### Étape 6 – Ouvrir, Afficher dans le dossier

1. Cliquez sur **Ouvrir**.
2. Cliquez sur **Afficher dans le dossier**.

**Vous devez voir** : la vidéo se lit dans le lecteur vidéo par défaut de Windows ; l'Explorateur s'ouvre sur votre dossier Vidéos\Wouzz, la vidéo sélectionnée.

- [ ] C'est bien ce que je vois

### Étape 7 – Renommer au clavier

1. Cliquez dans le champ du nom, tapez `TCD – épisode 1` (le tiret long : copiez-le d'ici ou tapez un tiret simple), puis **Entrée**.
2. Regardez votre dossier Vidéos\Wouzz.
3. Retapez un autre nom, `TCD – épisode 1 bis`, et cliquez aussitôt sur **Ouvrir** sans presser Entrée.

**Vous devez voir** : « Renommée : TCD – épisode 1.mp4 » en vert ; dans le dossier, `TCD – épisode 1.mp4` et plus l'ancien nom. Au geste 3, le renommage se fait d'abord, puis la vidéo s'ouvre (le clic sur **Ouvrir** n'est pas perdu).

- [ ] C'est bien ce que je vois

### Étape 8 – Noms refusés

1. Enregistrez 5 secondes. Dans la fenêtre de fin, essayez : `TCD : épisode 1`, puis `Ventes/2026`, puis un champ vide, puis `TCD – épisode 1` (déjà pris), chacun suivi d'**Entrée**.

**Vous devez voir** : à chaque fois un message en rouge sous le champ : caractères interdits `\ / : * ? " < > |`, nom à saisir, ou nom déjà pris avec un nom libre proposé ; la vidéo garde son nom, l'autre vidéo est intacte.

- [ ] C'est bien ce que je vois

### Étape 9 – Vidéo ouverte dans le lecteur pendant le renommage

1. Cliquez sur **Ouvrir** ; laissez la vidéo en lecture.
2. Dans la fenêtre de fin, tapez `Ouverte` et **Entrée**.

**Vous devez voir** : soit le renommage passe, soit un message clair « ouverte dans un autre programme » et l'ancien nom gardé. Fermez le lecteur, réessayez : le renommage passe.

- [ ] C'est bien ce que je vois

### Étape 10 – Vidéo supprimée entre-temps

1. Enregistrez 5 secondes. Fenêtre de fin ouverte, supprimez la vidéo dans l'Explorateur (**Suppr**).
2. Cliquez sur **Ouvrir**.

**Vous devez voir** : « Vidéo introuvable », avec une explication qui cite Vidéos\Wouzz ; le texte n'est pas coupé.

- [ ] C'est bien ce que je vois

### Étape 11 – Deux arrêts de suite, Fermer et Échap

1. Enregistrez deux fois 5 secondes à la suite, sans fermer la première fenêtre de fin.
2. Fermez la plus récente avec **Échap**, l'autre avec la croix en haut à droite.

**Vous devez voir** : deux fenêtres de fin, la plus récente devant ; chacune se ferme sans toucher à l'autre.

- [ ] C'est bien ce que je vois

## Si quelque chose ne va pas

- Notez le numéro de l'étape, le nom tapé et ce que vous voyez à la place ; une capture d'écran aide beaucoup (la fenêtre de fin n'apparaît pas sur les captures : photographiez l'écran ou décrivez-la).
- Répondez « Non, il y a un problème » à la question de l'assistant, en citant l'étape : il s'occupe de la correction et vous redonne la fiche à refaire.
