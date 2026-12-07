# Fiche de test – US-004 – Enregistrer l'écran avec les effets (test groupé T10 à T13, et l'installeur)

> À faire par vous, sur votre PC, comme un futur créateur. Durée : environ 1 h 15 (dont un enregistrement de 30 minutes, à lancer pendant que vous faites autre chose, et 20 minutes pour l'installeur).
> L'assistant a déjà lancé les contrôles automatiques le 2026-12-07 : `cargo test` toute la suite verte (dont 75 tests de la bibliothèque, et les tests `video_naming` et `disk_full`) · `npm run test` 39 tests réussis · Clippy et `npm run check` sans erreur. Vous n'avez aucune commande à taper, sauf dans la dernière partie « Sur l'installeur ».

- **Ce que cette US apporte** : vous démarrez un enregistrement d'un clic ou de Ctrl + Maj + R, la barre d'enregistrement compte, vous l'arrêtez, et votre dossier Vidéos\Wouzz contient un MP4 1080p de votre écran avec l'anneau, les effets de clic et l'affichage des touches, sans aucune fenêtre de contrôle ; un disque plein ne vous fait rien perdre.
- **Date** : 2026-12-07
- **Documents** : [la spec](SPEC-US-004-enregistrer-l-ecran-avec-les-effets.md) · [le plan](PLAN-SPEC-US-004-enregistrer-l-ecran-avec-les-effets.md) · [le rapport de relecture](revues/PLAN-SPEC-US-004-enregistrer-l-ecran-avec-les-effets/US-2026-12-06.md) · [l'audit de sécurité](../../securite/2026-12-07-US-001-US-002-US-003-US-004-US-005-US-007-US-006.md)

## Avant de commencer

- **Ouvrir l'application** : l'assistant a lancé Wouzz pour vous : l'icône de Wouzz est près de l'horloge, en bas à droite (au besoin derrière la petite flèche **^**), et l'anneau entoure votre curseur.
- **Si l'application n'est pas ouverte** (vous relisez la fiche plus tard) : dans VS Code, menu **Terminal** puis **Nouveau terminal** ; tapez `npm run tauri dev` puis **Entrée** ; attendez l'icône près de l'horloge. Pour l'arrêter à la fin : clic droit sur l'icône, **Quitter Wouzz** (ou cliquez dans le terminal, puis **Ctrl + C**).
- **Compte à utiliser** : aucun.
- **Ce qu'il vous faut** : le classeur Excel `Ventes 2026` (fictif) ; votre dossier Vidéos\Wouzz ouvert dans l'Explorateur ; si possible un second écran.
- **Lire la taille d'une vidéo** : dans l'Explorateur, clic droit sur la vidéo > **Propriétés** > onglet **Détails** : lisez **Largeur d'image**, **Hauteur d'image**, **Fréquence d'images**, **Durée** et, en haut de l'onglet **Général**, **Taille**.
- **Après chaque arrêt**, la fenêtre de fin s'ouvre en haut de l'écran (US-006) : cliquez sur **Ouvrir** pour lire la vidéo, ou fermez-la avec **Échap**.

## Ce que l'assistant a déjà prouvé (une ligne chacun)

- Démarrer puis arrêter : vidéo MP4 h264 1920 × 1080, 30 images par seconde, anneau visible sur les images (critère 1, sans clics ni touches).
- Compte à rebours et barre d'enregistrement exclus de la capture, absents des images de la vidéo ; le calque des effets, lui, est capturé.
- Deux enregistrements dans la même minute : le second s'appelle « … (2).mp4 », le premier est intact ; dossier Vidéos\Wouzz créé s'il manque (tests).
- Disque plein au démarrage ou en cours : rien ne démarre, ou arrêt avec la vidéo gardée et lisible (tests `disk_full`).
- Ctrl + Maj + R avec le curseur sur le second écran : c'est le second écran qui est filmé.

## Les étapes

Les points que l'assistant n'a pas pu voir à l'écran viennent d'abord.

### Étape 1 – Menu de l'icône ouvert pendant l'enregistrement : absent de la vidéo

1. Clic droit sur l'icône de Wouzz près de l'horloge, **Démarrer l'enregistrement**.
2. Pendant le compte à rebours « 3 », « 2 », « 1 » au centre de l'écran, ne touchez à rien.
3. Quand la barre d'enregistrement apparaît en haut au centre (voyant violet qui pulse, « REC », chronomètre, micro, **Arrêter**), faites glisser la barre par sa poignée, à gauche, vers un autre endroit.
4. Ouvrez le menu de l'icône, attendez 2 secondes, refermez-le avec **Échap** ; recommencez trois fois.
5. Cliquez sur quelques cellules d'Excel et pressez **Ctrl + T** (puis **Échap**).
6. Cliquez sur **Arrêter** dans la barre, puis **Ouvrir** dans la fenêtre de fin. Regardez la vidéo, en pause image par image (touches **,** et **;** ou flèches selon le lecteur) aux moments où le menu était ouvert.

**Vous devez voir** : la vidéo commence après le « 1 » ; on n'y voit ni le compte à rebours, ni la barre, ni le menu de l'icône (pas même une image), mais on voit l'anneau, les ondes des clics et « Ctrl + T ». L'icône de Wouzz près de l'horloge et son infobulle restent visibles dans la vidéo : c'est une limite connue (elles appartiennent à Windows).

- [ ] C'est bien ce que je vois

### Étape 2 – Deux écrans : l'écran enregistré depuis le menu est celui où vous travailliez

(Si vous n'avez qu'un écran, passez à l'étape 3.)

1. Travaillez sur l'écran 2 plus d'une demi-seconde (par exemple, cliquez dans une fenêtre posée sur l'écran 2 et laissez-y le curseur une seconde).
2. Allez ouvrir le menu de l'icône près de l'horloge, **Démarrer l'enregistrement**.
3. Regardez où s'affichent le compte à rebours et la barre ; enregistrez 10 secondes, **Arrêter**, **Ouvrir**.
4. Refaites les gestes 1 à 3 en travaillant cette fois sur l'écran principal.
5. Rangez l'icône de Wouzz derrière la petite flèche **^** de la zone de notification (glissez l'icône dessus), puis refaites les gestes 1 à 3 avec l'écran 2, en ouvrant le menu depuis la flèche **^**. Remettez ensuite l'icône à sa place si vous le souhaitez.
6. Mettez le curseur sur l'écran 2 et pressez **Ctrl + Maj + R** ; 10 secondes plus tard, **Ctrl + Maj + R** de nouveau.

**Vous devez voir** : à chaque fois, le compte à rebours, la barre et la vidéo sont sur l'écran où vous travailliez (écran 2, puis écran principal, puis écran 2 depuis la flèche) ; avec Ctrl + Maj + R, c'est l'écran du curseur. Si l'écran filmé est le mauvais, notez dans quel cas.

- [ ] C'est bien ce que je vois

### Étape 3 – Enregistrement de 30 minutes : fluidité et taille

1. Pressez **Ctrl + Maj + R** et travaillez normalement pendant 30 minutes (clics, raccourcis, défilement, changement de fenêtres).
2. Si vous testez aussi la fiche US-005 : vers la 30e minute, dites « top » à voix haute au moment exact où vous cliquez sur une cellule.
3. Pressez **Ctrl + Maj + R**. Dans la fenêtre de fin, **Ouvrir** ; regardez le début, le milieu et la fin.
4. Lisez les propriétés de la vidéo (voir « Avant de commencer »).

**Vous devez voir** : pendant l'enregistrement, l'anneau reste fluide et le PC ne rame pas ; la vidéo dure environ 30 minutes, défile sans saccade ni image figée, avec les effets, sans aucune fenêtre de contrôle ; 1920 × 1080 (ou 1080 de haut), 30 images par seconde. Notez la taille du fichier : …… Mo.

- [ ] C'est bien ce que je vois

### Étape 4 – Écran à 150 % et écran 4K

1. Clic droit sur le bureau > **Paramètres d'affichage** > **Échelle** : **150 %**. Enregistrez 10 secondes avec Ctrl + Maj + R en bougeant la souris jusque dans les quatre coins.
2. Si vous avez un écran 4K, refaites dessus. Remettez votre échelle habituelle.

**Vous devez voir** : la vidéo couvre tout l'écran, sans bord coupé ni image à l'envers, nette ; l'anneau tombe au bon endroit ; 1080 px de haut dans les propriétés.

- [ ] C'est bien ce que je vois

### Étape 5 – Écran qui n'est pas en 16:9 (si vous en avez un)

1. Sur un écran de 1920 × 1200 (ou ultra-large), enregistrez 10 secondes.

**Vous devez voir** : 1728 × 1080 pour un écran de 1920 × 1200 (proportions gardées, 1080 de haut), image ni déformée ni coupée.

- [ ] C'est bien ce que je vois (ou : aucun écran de ce type, étape sautée)

### Étape 6 – Démarrer deux fois de suite

1. Menu de l'icône, **Démarrer l'enregistrement**, et aussitôt **Ctrl + Maj + R**.

**Vous devez voir** : un seul compte à rebours, une seule barre ; à l'arrêt, une seule vidéo (Ctrl + Maj + R pendant le compte à rebours peut aussi l'arrêter tout de suite : notez ce qui se passe).

- [ ] C'est bien ce que je vois

### Étape 7 – Arrêt depuis le menu de l'icône

1. **Ctrl + Maj + R**, attendez 10 secondes.
2. Menu de l'icône : la première ligne dit **Arrêter l'enregistrement** ; choisissez-la.

**Vous devez voir** : l'enregistrement s'arrête, la fenêtre de fin s'ouvre, la vidéo d'environ 10 s est dans votre dossier Vidéos\Wouzz, nommée par sa date et son heure (par exemple `2026-12-07 15-04.mp4`).

- [ ] C'est bien ce que je vois

### Étape 8 – Quitter Wouzz pendant un enregistrement

1. **Ctrl + Maj + R**, enregistrez 1 minute.
2. Menu de l'icône, **Quitter Wouzz**.
3. Dans votre dossier Vidéos\Wouzz, ouvrez la dernière vidéo (double-clic).
4. Relancez Wouzz (voir « Avant de commencer »).

**Vous devez voir** : Wouzz se ferme en quelques secondes ; la vidéo d'environ 1 minute se lit jusqu'au bout.

- [ ] C'est bien ce que je vois

### Étape 9 – Deux enregistrements dans la même minute

1. Enregistrez 5 secondes, arrêtez, fermez la fenêtre de fin (**Échap**), puis enregistrez de nouveau 5 secondes dans la même minute.

**Vous devez voir** : deux vidéos, par exemple `2026-12-07 15-10.mp4` et `2026-12-07 15-10 (2).mp4`, toutes deux lisibles.

- [ ] C'est bien ce que je vois

### Étape 10 – Notification « Disque plein » (facultatif, en développement)

Seul le texte de la notification reste à voir ; le comportement est prouvé par les tests.

1. Menu de l'icône, **Quitter Wouzz**.
2. Dans le terminal de VS Code, tapez `$env:WOUZZ_DISK_THRESHOLD_MB = "999999"` puis **Entrée**, puis `npm run tauri dev` puis **Entrée**.
3. Menu de l'icône, **Démarrer l'enregistrement**.
4. Quittez Wouzz, fermez ce terminal (icône de corbeille du terminal) et relancez Wouzz dans un nouveau terminal.

**Vous devez voir** : aucun compte à rebours, aucune vidéo créée ; une notification Windows « Disque plein » : « L'enregistrement n'a pas démarré : il reste trop peu de place sur le disque… ».

- [ ] C'est bien ce que je vois (ou : étape sautée)

## Sur l'installeur

Cette partie vérifie la version installable : la protection des pages (CSP) n'agit que dans l'installeur, pas avec `npm run tauri dev`.

### Étape 11 – Construire et installer

1. Menu de l'icône, **Quitter Wouzz** (un seul Wouzz peut tourner à la fois).
2. Dans le terminal de VS Code, tapez `npm run tauri build` puis **Entrée** ; attendez la fin (plusieurs minutes).
3. Dans l'Explorateur, ouvrez `src-tauri\target\release\bundle\nsis` dans le dossier du projet et double-cliquez sur `Wouzz_0.1.0_x64-setup.exe`.
4. Si Windows affiche « Windows a protégé votre ordinateur » (installeur non signé, attendu) : **Informations complémentaires**, puis **Exécuter quand même**. Suivez l'installation et lancez Wouzz à la fin.
5. Pour revoir l'accueil : ouvrez l'Explorateur, tapez `%APPDATA%\Wouzz` dans la barre d'adresse, **Entrée** ; clic droit sur `settings.json` > **Ouvrir avec** > **Bloc-notes** ; remplacez `"onboarding_done": true` par `"onboarding_done": false`, enregistrez (**Ctrl + S**). Quittez Wouzz (menu de l'icône) et relancez-le depuis le menu Démarrer (tapez `Wouzz`).

**Vous devez voir** : l'installation se termine sans erreur et Wouzz démarre : l'accueil s'ouvre (après le geste 5).

- [ ] C'est bien ce que je vois

### Étape 12 – Rien n'est cassé par la CSP

1. **Accueil** : regardez le texte (police IBM Plex, pas une police par défaut de Windows), **Suivant** ; à l'étape 2, dites « Bonjour » : la jauge du micro bouge. **Terminer**.
2. **Compte à rebours** : menu de l'icône, **Démarrer l'enregistrement** : les chiffres 3, 2, 1 sont animés.
3. **Barre** : déplacez-la par sa poignée ; après quelques secondes, **Arrêter**.
4. **Fenêtre de fin** : elle passe de « Finalisation de la vidéo… » à la vidéo prête ; sa hauteur colle à la carte (pas de grand vide dessous) ; tapez `Essai installeur`, **Renommer** ; puis **Ouvrir**, puis **Afficher dans le dossier**, puis **Échap**.
5. **Avertissement du micro** : débranchez votre micro (ou désactivez-le : **Windows + I** > **Système** > **Son**, section **Entrée**, cliquez sur votre micro, puis **Ne pas autoriser**), puis **Démarrer l'enregistrement** : l'avertissement « Aucun micro trouvé » s'affiche avec ses boutons ; **Annuler**. Rebranchez ou réautorisez le micro.

**Vous devez voir** : tout fonctionne comme en développement. Si la jauge du micro ou le compte à rebours reste figé, notez-le (la correction est connue).

- [ ] C'est bien ce que je vois

### Étape 13 – Test du cambrioleur n°2 (variables de développement ignorées)

1. Quittez Wouzz (menu de l'icône).
2. Ouvrez **Windows PowerShell** (menu Démarrer, tapez `PowerShell`) et tapez, chaque ligne suivie d'**Entrée** :
   - `$env:WOUZZ_DEV_CAPTURE_CONTROLS = "1"`
   - `$env:WOUZZ_DISK_THRESHOLD_MB = "999999"`
   - `Get-ChildItem "$env:LOCALAPPDATA\Wouzz\*.exe"` (pour lire le nom exact du programme, par exemple `Wouzz.exe`)
   - `Start-Process "$env:LOCALAPPDATA\Wouzz\Wouzz.exe"` (avec le nom lu juste avant)
3. Débranchez ou désactivez le micro, menu de l'icône, **Démarrer l'enregistrement** : l'avertissement du micro s'affiche ; choisissez **Enregistrer sans voix**.
4. Pendant l'enregistrement : déplacez la barre, ouvrez et fermez le menu de l'icône cinq fois, laissez-le ouvert 2 secondes une fois.
5. Arrêtez par **Arrêter** ; laissez la fenêtre de fin ouverte, puis démarrez aussitôt un second enregistrement de 10 secondes (la fenêtre de fin reste à l'écran pendant ce temps), et arrêtez-le.
6. Rebranchez le micro. Ouvrez les deux vidéos et regardez-les image par image aux moments des gestes 3 à 5.

**Vous devez voir** : l'enregistrement démarre normalement (pas de « Disque plein » : la variable est ignorée par l'installeur) ; dans les vidéos, aucune fenêtre de Wouzz (ni barre, ni compte à rebours, ni avertissement du micro, ni fenêtre de fin) et aucune image du menu de l'icône.

- [ ] C'est bien ce que je vois

Pour revenir au développement : quittez Wouzz installé, fermez PowerShell, puis relancez `npm run tauri dev`.

## Si quelque chose ne va pas

- Notez le numéro de l'étape et ce que vous voyez à la place ; pour une vidéo, notez le moment (minute:seconde). Une capture d'écran aide beaucoup.
- Répondez « Non, il y a un problème » à la question de l'assistant, en citant l'étape : il s'occupe de la correction et vous redonne la fiche à refaire.
