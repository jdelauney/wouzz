# Fiche de test – US-035 – Changer la couleur des annotations depuis la barre

**Contrôles automatiques (lancés par l'assistant)** : formatage, clippy, Biome, types et toute la suite de tests au vert (`pulse-aidd preuve`, 2026-12-11).

## Avant de commencer

- Wouzz lancé (`npm run tauri dev`), le Bloc-notes ouvert en plein écran.
- Réglages > Annotations : choisissez **Rouge**, puis fermez les Réglages.

## La pastille dans la barre

- [ ] Démarrez un enregistrement depuis l'icône près de l'horloge. Après « 3, 2, 1 », une pastille ronde **rouge** apparaît dans la barre, entre l'icône du micro (ou du son du PC) et **Arrêter**. Au survol : « Couleur des annotations : Rouge ».
- [ ] La barre est entière : poignée à gauche, **Arrêter** à droite, rien de coupé.
- [ ] Tenez la touche des annotations et tracez une flèche rouge sur le Bloc-notes, puis relâchez.

## Changer la couleur

- [ ] Cliquez sur la pastille : une grille de 11 pastilles s'ouvre sous la barre, entière, Rouge coché. Au survol, chaque pastille montre son nom.
- [ ] Appuyez sur **Échap** : la liste se ferme, la pastille reste rouge.
- [ ] Rouvrez la liste, cliquez sur le bureau à côté : la liste se ferme, la pastille reste rouge.
- [ ] Rouvrez la liste, cliquez sur **Bleu** : la liste se ferme, la pastille devient bleue. Recliquez dans le Bloc-notes et tracez un cadre : il est **bleu**, la flèche d'avant reste **rouge**.
- [ ] Clavier : cliquez sur la pastille, déplacez-vous avec les flèches, Début, Fin (le contour de focus suit), choisissez **Vert** avec Entrée : la pastille devient verte. Rouvrez, appuyez sur Tab : la liste se ferme.

## Pendant la pause, puis après

- [ ] Mettez l'enregistrement en pause, choisissez **Jaune** : la pastille devient jaune. Reprenez.
- [ ] Arrêtez. Réglages > Annotations : **Jaune** est choisi, et le préréglage actif porte « (modifié) » dans le panneau de l'icône.
- [ ] Ouvrez la vidéo : flèche rouge, cadre bleu, traits suivants dans leur couleur ; jamais la barre ni la liste des couleurs.

## Résultat

- Toutes les cases cochées : US-035 validée. Sinon, notez l'étape et ce que vous avez vu.
