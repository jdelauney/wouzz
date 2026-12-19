# Fiche de test – US-038 – Agrandir la bulle caméra

> À faire par vous, dans Wouzz, comme un créateur. Durée : environ 20 minutes.
> L'assistant a déjà lancé les contrôles automatiques (format, clippy, Biome et TypeScript : 0 erreur · toute la suite Rust et React : verte) : vous n'avez aucune commande à taper.

- **Ce que cette US apporte** : une bulle caméra jusqu'à 800 px, réglable à la molette ou par une jauge « Taille », toujours entière à l'écran ; et une option « Coller au bord » pour la poser contre les bords par les raccourcis de coin.
- **Date** : 2026-12-19
- **Documents** : [la spec](SPEC-US-038-agrandir-la-bulle.md) · [le plan](PLAN-SPEC-US-038-agrandir-la-bulle.md) · [le rapport de relecture](revues/PLAN-SPEC-US-038-agrandir-la-bulle/US-2026-12-19.md) · [l'audit de sécurité](../../securite/2026-12-19-US-038.md)

## Avant de commencer

- **Ouvrir l'application** : l'assistant l'a lancée pour vous (`npm run tauri dev`). Quand la compilation est finie, l'icône de Wouzz apparaît près de l'horloge.
- **Si l'application n'est pas ouverte** (vous relisez la fiche plus tard) : dans un terminal, dans le dossier du projet, tapez `npm run tauri dev` puis **Entrée**. Fermez d'abord tout autre Vite sur le port 1420. Pour l'arrêter à la fin : cliquez dans le terminal, puis **Ctrl + C**.
- **Compte à utiliser** : aucun.
- **Ce qu'il vous faut** : votre webcam branchée ; Verr Num allumé (les coins se placent par **Ctrl + Alt + pavé numérique**).

## Les étapes

### Étape 1 – Régler la taille à la jauge

1. Icône de Wouzz près de l'horloge > **Réglages** > rubrique **Bulle caméra**. Affichez la bulle.
2. Déplacez la jauge **Taille** jusqu'à **600**.

**Vous devez voir** : la bulle mesure 600 px ; « 600 px » est écrit à droite de la jauge.

- [ ] C'est bien ce que je vois

### Étape 2 – La molette fait bouger la jauge

1. Réglez la jauge sur **400**.
2. Le curseur sur la bulle, tournez la molette de deux crans pour agrandir.

**Vous devez voir** : la bulle passe à 440 px et la jauge affiche 440.

- [ ] C'est bien ce que je vois

### Étape 3 – Les bornes 120 et 800

1. Poussez la jauge tout à droite, puis tournez encore la molette pour agrandir.
2. Poussez la jauge tout à gauche, puis tournez encore la molette pour réduire.

**Vous devez voir** : la taille s'arrête à 800, puis à 120 ; la jauge suit.

- [ ] C'est bien ce que je vois

### Étape 4 – La même taille dans la vidéo

1. Jauge sur **600**. Lancez un enregistrement, parlez quelques secondes, arrêtez-le.
2. Ouvrez la vidéo.

**Vous devez voir** : la bulle a la même taille et la même place dans la vidéo ; aucune fenêtre de contrôle n'apparaît.

- [ ] C'est bien ce que je vois

### Étape 5 – Une grande bulle reste entière

1. Bulle ronde de 300 px, glissée à environ 10 px du bord droit de l'écran.
2. Jauge sur **800**.

**Vous devez voir** : la bulle de 800 px se décale vers la gauche et reste entière à l'écran.

- [ ] C'est bien ce que je vois

### Étape 6 – Rectangle trop large : taille ramenée, jauge juste

1. Bulle ronde de 800 px. Dans la rubrique **Bulle caméra**, choisissez la forme **rectangle 16:9**.

**Vous devez voir** : la bulle devient plus petite pour tenir dans l'écran, entière ; la jauge affiche cette nouvelle taille (et non plus 800).

- [ ] C'est bien ce que je vois

### Étape 7 – Coller au bord, coin en haut à droite

1. Forme ronde. Cochez **Coller au bord**. Bulle de 600 px au milieu de l'écran.
2. Pressez **Ctrl + Alt + pavé 9**.

**Vous devez voir** : la bulle touche le haut et le bord droit de l'écran, sans marge.

- [ ] C'est bien ce que je vois

### Étape 8 – Collée en bas, au-dessus de la barre des tâches

1. Pressez **Ctrl + Alt + pavé 3**.

**Vous devez voir** : la bulle touche le bord droit et s'arrête juste au-dessus de la barre des tâches.

- [ ] C'est bien ce que je vois

### Étape 9 – Agrandir une bulle collée en bas

1. Bulle toujours collée en bas à droite, réglez la jauge sur **300**, puis sur **700**.

**Vous devez voir** : la bulle reste collée au coin en bas à droite, au-dessus de la barre des tâches, à chaque taille.

- [ ] C'est bien ce que je vois

### Étape 10 – Cocher ou décocher recolle une bulle de coin

1. Décochez **Coller au bord**.

**Vous devez voir** : la bulle se décolle aussitôt et se place à quelques pixels (24 px) des bords du coin.

2. Recochez **Coller au bord**.

**Vous devez voir** : elle se recolle aussitôt contre les bords du coin.

- [ ] C'est bien ce que je vois

### Étape 11 – Une bulle posée ailleurs ne bouge pas

1. Glissez la bulle au milieu de l'écran, puis décochez et recochez **Coller au bord**.

**Vous devez voir** : la bulle ne bouge pas.

- [ ] C'est bien ce que je vois

### Étape 12 – Bulle ombrée collée

1. Activez **Ombre**, **Coller au bord** coché, pressez **Ctrl + Alt + pavé 7**.

**Vous devez voir** : la bulle touche le haut et la gauche ; l'ombre reste visible côté intérieur de l'écran, coupée du côté des bords.

- [ ] C'est bien ce que je vois

### Étape 13 – Gardé à la relance, « Rétablir »

1. Bulle à 600 px, **Coller au bord** coché. Quittez Wouzz (menu de l'icône > **Quitter**), relancez-le, réaffichez la bulle.

**Vous devez voir** : la bulle mesure 600 px et **Coller au bord** est toujours coché.

2. Préréglage **Tutoriel** actif : cliquez **Rétablir** dans la rubrique **Bulle caméra**.

**Vous devez voir** : **Coller au bord** est décoché ; la bulle mesure toujours 600 px.

- [ ] C'est bien ce que je vois

### Étape 14 – Jauge bulle fermée

1. Masquez la bulle. Réglez la jauge sur **500**, attendez une seconde, puis réaffichez la bulle.

**Vous devez voir** : la bulle s'ouvre à 500 px.

- [ ] C'est bien ce que je vois

## Tests de sécurité (fiche du cambrioleur)

### Étape 15 – Fichier de réglages modifié à la main

1. Quittez Wouzz. Ouvrez `%APPDATA%\Wouzz\settings.json` dans le Bloc-notes. Dans le bloc `camera_bubble`, remplacez la valeur de `"diameter"` par `5000`. Dans le bloc `camera`, mettez `"stick_to_edge": "oui"`. Enregistrez.
2. Relancez Wouzz, affichez la bulle et ouvrez la rubrique **Bulle caméra**.

**Vous devez voir** : Wouzz démarre sans erreur ; la bulle mesure 800 px au plus, entière ; la jauge est entre 120 et 800 ; **Coller au bord** est décoché.

- [ ] C'est bien ce que je vois

### Étape 16 – Commande de taille appelée depuis la bulle

1. Clic droit sur la bulle > **Inspecter** (outils de développement de la WebView, disponibles en `tauri dev`), onglet **Console**.
2. Tapez : `__TAURI_INTERNALS__.invoke("set_camera_bubble_size", { diameter: 800 })` puis **Entrée**.

**Vous devez voir** : une erreur « commande réservée aux Réglages » ; la bulle ne change pas de taille.

- [ ] C'est bien ce que je vois

### Étape 17 – Valeurs absurdes depuis les Réglages

1. Clic droit dans la fenêtre des Réglages > **Inspecter** > **Console**.
2. Tapez : `__TAURI_INTERNALS__.invoke("set_camera_bubble_size", { diameter: 4294967295 })` puis **Entrée**.
3. Puis : `__TAURI_INTERNALS__.invoke("set_camera_bubble_size", { diameter: -1 })`, et `__TAURI_INTERNALS__.invoke("set_camera_bubble_size", { diameter: "grand" })`.

**Vous devez voir** : le premier appel rend 800 au plus, la bulle reste entière ; les deux autres sont refusés ; Wouzz ne plante pas.

- [ ] C'est bien ce que je vois

## Si quelque chose ne va pas

- Notez le numéro de l'étape et ce que vous voyez à la place ; une capture d'écran aide beaucoup.
- Répondez « Non, sur certaines tâches » à la question de l'assistant, en citant l'étape : il s'occupe de la correction et vous redonne les étapes à refaire.
