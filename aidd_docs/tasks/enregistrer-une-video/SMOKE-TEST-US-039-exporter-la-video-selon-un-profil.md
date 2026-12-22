# Fiche de test – US-039 – Exporter la vidéo selon un profil

> À faire par vous, dans Wouzz, comme un créateur. Durée : environ 25 minutes, téléchargement de FFmpeg compris.
> **Contrôles déjà faits par l'assistant** : toute la suite de tests et les contrôles automatiques sont au vert ; de vrais exports ont été faits par les tests, sur des vidéos fictives. **Aucun parcours n'a encore été fait à l'écran** : c'est le but de cette fiche.

- **Ce que cette US apporte** : une copie de la vidéo, optimisée selon un profil (YouTube, Léger, Archive, Formation en ligne, Réseaux sociaux), sans toucher à l'originale.
- **Date** : 2026-12-22
- **Documents** : [la spec](SPEC-US-039-exporter-la-video-selon-un-profil.md) · [le plan](PLAN-SPEC-US-039-exporter-la-video-selon-un-profil.md) · [le rapport de relecture](revues/PLAN-SPEC-US-039-exporter-la-video-selon-un-profil/US-2026-12-22.md) · [l'audit de sécurité](../../securite/2026-12-22-US-039-US-040.md)

## Avant de commencer

- **Ouvrir l'application** : l'assistant l'a lancée (`npm run tauri dev`). Quand la compilation est finie, l'icône de Wouzz apparaît près de l'horloge.
- **Si l'application n'est pas ouverte** : dans un terminal, dans le dossier du projet, tapez `npm run tauri dev`, puis **Entrée**. Pour l'arrêter : cliquez dans ce terminal, puis **Ctrl + C**.
- **Compte à utiliser** : aucun.
- **Ce qu'il vous faut** : votre micro, et une vidéo d'**au moins 2 minutes** faite à l'étape 1. Gardez sa fenêtre de fin ouverte : tout part d'elle.

## Les étapes

### Étape 1 – Enregistrer la vidéo de test

1. Cliquez sur l'icône de Wouzz près de l'horloge.
2. Lancez un enregistrement avec le micro. Pendant au moins 2 minutes, parlez, faites défiler du texte et ouvrez des menus. Arrêtez.

**Vous devez voir** : le panneau s'ouvre avec tout son contenu, puis la fenêtre de fin propose **Exporter…**.

- [ ] C'est bien ce que je vois

### Étape 2 – Exporter en « YouTube »

1. Cliquez sur **Exporter…**.
2. **YouTube** est déjà choisi. Cliquez sur **Exporter**.
3. À la fin, cliquez sur **Ouvrir la vidéo exportée**.

**Vous devez voir** : cinq profils et « Taille maximale » dans la liste ; « Export YouTube… » avec un pourcentage ; puis « Vidéo exportée : « … (YouTube).mp4 » » et les deux poids. L'image est nette et la voix reste calée jusqu'au bout.

- [ ] C'est bien ce que je vois

### Étape 3 – Comparer « Léger » et « Formation en ligne »

1. Exportez en **Léger**, puis en **Formation en ligne**.
2. Ouvrez les deux fichiers et lisez un petit texte à l'écran.

**Vous devez voir** : « Léger » est nettement moins lourd que l'original et ses textes restent lisibles. « Formation en ligne » est en 720p, avec des textes un peu moins nets. En rouvrant **Exporter…**, le dernier profil utilisé est présélectionné.

- [ ] C'est bien ce que je vois

### Étape 4 – Annuler

1. Lancez un export en **Archive**, puis cliquez sur **Annuler** pendant l'avancement.
2. Regardez le dossier de la vidéo.

**Vous devez voir** : « Export annulé. La vidéo est intacte. » Aucun fichier « (Archive) » dans le dossier.

- [ ] C'est bien ce que je vois

### Étape 5 – Fermer pendant un export

1. Relancez **Archive**, puis cliquez sur la croix de la fenêtre de fin. Choisissez **Continuer l'export**.
2. Pendant le même export, appuyez sur **Alt + F4**. Choisissez **Annuler l'export et fermer**.

**Vous devez voir** : la question s'affiche les deux fois ; la première réponse laisse l'export continuer, la seconde ferme la fenêtre sans laisser de fichier « (Archive) ».

- [ ] C'est bien ce que je vois

### Étape 6 – Choisir la version sous-titrée

1. Activez **Sous-titres** dans le panneau et enregistrez une vidéo parlée de 30 secondes.
2. Dans sa fenêtre de fin, créez la version sous-titrée, puis cliquez sur **Exporter…**.
3. Choisissez **Version sous-titrée** et **YouTube**, puis **Exporter**.

**Vous devez voir** : le choix entre « Vidéo d'origine » et « Version sous-titrée » ; les sous-titres sont dans la vidéo exportée.

- [ ] C'est bien ce que je vois

### Étape 7 – Un faux FFmpeg n'est pas lancé (test du cambrioleur)

1. Copiez `C:\Windows\System32\calc.exe` dans `Vidéos\Wouzz`, et nommez la copie `ffmpeg.exe`.
2. Exportez une vidéo en **YouTube**, puis supprimez cette copie.

**Vous devez voir** : l'export se passe normalement et la calculatrice ne s'ouvre pas.

- [ ] C'est bien ce que je vois

### Étape 8 – La fenêtre d'export n'apparaît pas dans les vidéos (test du cambrioleur)

1. Laissez la fenêtre **Exporter la vidéo** ouverte, lancez un enregistrement de 10 secondes, puis arrêtez-le.
2. Ouvrez cette nouvelle vidéo.

**Vous devez voir** : la fenêtre d'export n'y figure pas.

- [ ] C'est bien ce que je vois

### Étape 9 – Télécharger FFmpeg quand il manque

Votre PC a déjà FFmpeg : on demande à Wouzz de l'ignorer. Cette étape télécharge 119 Mo.

1. Arrêtez l'application (**Ctrl + C** dans son terminal, ou demandez-le à l'assistant).
2. Dans un terminal PowerShell, dans le dossier du projet, tapez `$env:WOUZZ_DEV_IGNORE_FFMPEG='1'`, puis `npm run tauri dev`.
3. Enregistrez une vidéo d'une minute au moins, avec le micro. Cliquez sur **Exporter…**, choisissez **Taille maximale**, tapez `1` et cliquez sur **Exporter**.
4. À la question « Télécharger l'outil d'export ? », cliquez d'abord sur **Annuler**.
5. Recommencez, et cliquez cette fois sur **Télécharger**.
6. Si la limite est refusée, tapez `25`, puis **Exporter**.

**Vous devez voir** : rien ne se télécharge après « Annuler ». Après « Télécharger », la barre avance, puis la fenêtre revient aux profils à sa taille normale. Le refus s'affiche sous le champ, et l'export part avec 25.

7. Pour finir, fermez ce terminal. Vous pouvez supprimer le dossier `%LOCALAPPDATA%\Wouzz\ffmpeg`, **et lui seul** : `models`, à côté, contient le modèle de sous-titres.

- [ ] C'est bien ce que je vois

## Facultatif

- Envoyez l'export **Réseaux sociaux** sur LinkedIn en brouillon, sans publier : la vidéo est acceptée.

## Si quelque chose ne va pas

- Notez le numéro de l'étape et ce que vous voyez à la place ; une capture d'écran aide beaucoup.
- Donnez-les à l'assistant : il corrige, puis vous redonne seulement les étapes à refaire.
