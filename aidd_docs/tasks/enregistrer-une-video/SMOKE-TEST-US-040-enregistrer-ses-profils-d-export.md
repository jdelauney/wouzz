# Fiche de test – US-040 – Enregistrer ses profils d'export

> À faire par vous, dans Wouzz, comme un créateur. Durée : environ 20 minutes.
> **Contrôles déjà faits par l'assistant** : toute la suite de tests et les contrôles automatiques sont au vert ; les fenêtres ont été regardées dans un navigateur, avec un faux cœur. **Rien n'a encore été essayé dans l'application réelle.**

- **Ce que cette US apporte** : vos propres profils d'export, et « Taille maximale », qui ne dépasse jamais un poids choisi.
- **Date** : 2026-12-22
- **Documents** : [la spec](SPEC-US-040-enregistrer-ses-profils-d-export.md) · [le plan](PLAN-SPEC-US-040-enregistrer-ses-profils-d-export.md) · [le rapport de relecture](revues/PLAN-SPEC-US-040-enregistrer-ses-profils-d-export/US-2026-12-22.md) · [l'audit de sécurité](../../securite/2026-12-22-US-039-US-040.md)

## Avant de commencer

- **Ouvrir l'application** : `npm run tauri dev` dans le dossier du projet, si elle n'est pas déjà ouverte. Pour l'arrêter : **Ctrl + C** dans ce terminal.
- **Compte à utiliser** : aucun.
- **Ce qu'il vous faut** : la fenêtre de fin d'une vidéo d'**au moins 2 minutes**, avec la voix (celle de la fiche US-039 convient si elle est encore ouverte).

## Les étapes

### Étape 1 – Une limite refusée, puis acceptée

1. **Exporter…**, choisissez **Taille maximale**, tapez `1`, puis **Exporter**.
2. Lisez le message, tapez `25`, puis **Exporter**.
3. Ouvrez le fichier et lisez un petit texte à l'écran.

**Vous devez voir** : « La limite est trop basse pour cette vidéo… » sous le champ, fenêtre toujours ouverte et « 1 » conservé. Le message disparaît dès que vous retapez. Le fichier final pèse 25 Mo au plus et ses textes sont lisibles. À l'ouverture suivante, 25 est prérempli.

- [ ] C'est bien ce que je vois

### Étape 2 – Fermer pendant l'attente

1. **Exporter…**, **Taille maximale**, `1`, **Exporter**. Une fois la limite refusée, cliquez sur **Annuler**.
2. Refaites la même chose, mais fermez cette fois la fenêtre de fin.
3. Enregistrez une nouvelle vidéo d'au moins 2 minutes et cliquez sur **Exporter…**.

**Vous devez voir** : les deux fois, la fenêtre d'export se ferme sans créer de fichier. À la fin, « Exporter… » s'ouvre normalement, sans dire qu'un export est déjà en cours.

- [ ] C'est bien ce que je vois

### Étape 3 – Créer son profil

1. **Exporter…**, choisissez **YouTube**, puis **Personnaliser**.
2. Choisissez la définition **720p**. Dans **Nom du profil**, tapez `Formation interne`, puis **Enregistrer ce profil**.
3. Cliquez sur **Exporter**.

**Vous devez voir** : le profil apparaît dans la liste, déjà choisi. Le fichier s'appelle « … (Formation interne).mp4 » et mesure 720 px de haut, ou moins sur un écran très large.

- [ ] C'est bien ce que je vois

### Étape 4 – Le retrouver et le modifier

1. Quittez Wouzz et relancez-le. Enregistrez une courte vidéo et cliquez sur **Exporter…**.
2. Choisissez **Formation interne**, **Personnaliser**, **1080p**, puis **Mettre à jour**.
3. Cliquez sur **Renommer** et tapez `Cours`.

**Vous devez voir** : le profil est toujours là après la relance ; il passe en 1080p, puis s'appelle « Cours » et reste choisi.

- [ ] C'est bien ce que je vois

### Étape 5 – Les noms refusés (test du cambrioleur)

1. Personnalisez **Léger** et essayez d'enregistrer sous `YouTube`, puis `..\..\essai`, puis `<img src=x onerror=alert(1)>`.
2. Enregistrez enfin sous `-y & calc`, puis cliquez sur **Exporter**.

**Vous devez voir** : les trois premiers noms sont refusés avec un message, et votre saisie reste. Le dernier est accepté comme simple texte : aucune calculatrice ne s'ouvre et le fichier s'appelle « … (-y & calc).mp4 ».

- [ ] C'est bien ce que je vois

### Étape 6 – Supprimer

1. **Exporter…**, cliquez sur **Supprimer** à côté de `-y & calc`, puis confirmez.

**Vous devez voir** : la question nomme le profil. Ensuite, « YouTube » est choisi, et la vidéo déjà exportée est toujours dans le dossier.

- [ ] C'est bien ce que je vois

### Étape 7 – Une vidéo sans voix

1. Coupez le micro et le son du PC, puis enregistrez 2 minutes.
2. Exportez avec **Taille maximale** et `25`.

**Vous devez voir** : l'export réussit et le fichier pèse 25 Mo au plus.

- [ ] C'est bien ce que je vois

### Étape 8 – Tout au clavier

1. **Exporter…**, puis avancez avec **Tab** et les flèches, sans la souris. Ouvrez **Personnaliser**.

**Vous devez voir** : le repère de sélection est toujours visible et le bouton **Exporter** reste à l'écran, même avec les réglages ouverts. **Échap** ferme la fenêtre.

- [ ] C'est bien ce que je vois

## Si quelque chose ne va pas

- Notez le numéro de l'étape et ce que vous voyez à la place ; une capture d'écran aide beaucoup.
- Donnez-les à l'assistant : il corrige, puis vous redonne seulement les étapes à refaire.
