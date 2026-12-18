# Fiche de test – US-037 – Régler le cadre de la bulle caméra

> À faire par vous, dans l'application, comme un futur utilisateur. Durée : environ 20 minutes.
> L'assistant a déjà lancé les contrôles automatiques (formatage, règles du code et types : 0 erreur · toute la suite de tests : verte, dont la largeur du portrait pour chaque proportion, les bornes du contour et de l'arrondi, la couleur refusée hors liste, un fichier ancien qui reprend l'allure actuelle, « Rétablir », le curseur grisé en rond · audit de sécurité : 🟢 Bon, 0 bloquant) : vous n'avez aucune commande à taper, sauf pour lancer Wouzz.

- **Ce que cette US apporte** : dans Réglages > Bulle caméra, une forme **Portrait** (proportion 4:5, 3:4 ou 9:16), un **Contour** réglable de 0 à 12 px avec sa **Couleur du contour**, et un **Arrondi** de 0 à 100 % pour le carré, le rectangle et le portrait. La bulle change aussitôt, à l'écran et dans la vidéo, et garde ce cadre à la relance et dans les préréglages.
- **Date** : 2026-12-18
- **Documents** : [la spec](SPEC-US-037-regler-le-cadre-de-la-bulle.md) · [le plan](PLAN-SPEC-US-037-regler-le-cadre-de-la-bulle.md) · [le rapport de relecture](revues/PLAN-SPEC-US-037-regler-le-cadre-de-la-bulle/US-2026-12-18.md) · [l'audit de sécurité](../../securite/2026-12-18-US-037.md)

## Avant de commencer

- **Libérer le port de Wouzz** : un serveur Vite d'un autre projet (`pulseHarness`) occupe le port 1420. Fermez le terminal où il tourne (ou **Ctrl + C** dedans), sinon Wouzz ne démarre pas.
- **Mettre vos vrais réglages de côté** : Wouzz fermé, renommez `%APPDATA%\Wouzz\settings.json` en `settings.garde.json` (à remettre à la fin). Au lancement, terminez l'accueil.
- **Ouvrir l'application** : dans VS Code, menu **Terminal** puis **Nouveau terminal**, dans le dossier `E:\IA-PULSE\tools\wouzz` ; tapez `npm run tauri dev` puis **Entrée**. Attendez l'icône Wouzz près de l'horloge, puis allumez le général **Effets** dans le panneau (coupé au lancement). Pour arrêter à la fin : cliquez dans le terminal, puis **Ctrl + C**.
- **Compte à utiliser** : aucun
- **Ce qu'il vous faut** : une webcam ; un lecteur vidéo.

## Les étapes

### Étape 1 – Médaillon portrait à contour blanc pendant un enregistrement (critère 1)

1. Pressez **Ctrl + Maj + C** : la bulle ronde s'allume.
2. Ouvrez les Réglages depuis l'icône Wouzz, rubrique **Bulle caméra**.
3. Lancez un enregistrement depuis la barre d'enregistrement.
4. Dans **Forme**, cliquez **Portrait**. La ligne **Proportion** apparaît, sur **3:4**.
5. Glissez **Contour** jusqu'à « 6 px », cliquez la pastille **Blanc** dans **Couleur du contour**.
6. Glissez **Arrondi** jusqu'à « 80 % ».
7. Arrêtez l'enregistrement et ouvrez la vidéo depuis la fin d'enregistrement.

**Vous devez voir** : à chaque réglage, la bulle change aussitôt sans bouger de place : médaillon vertical, coins très arrondis, liseré blanc ; le visage n'est ni écrasé ni étiré (l'image est coupée sur les côtés). Aucun bout d'image ne dépasse du liseré dans les coins. La vidéo montre le même médaillon, jamais la fenêtre des Réglages.

- [ ] C'est bien ce que je vois

### Étape 2 – Les trois proportions du portrait (critère 1)

1. Dans **Proportion**, cliquez **4:5**, puis **9:16**.
2. Cliquez **Rond** dans **Forme** : la ligne **Proportion** disparaît. Recliquez **Portrait**.
3. Réduisez la bulle au minimum à la molette, curseur posé dessus.

**Vous devez voir** : 1. la bulle s'affine à chaque clic, image recadrée au centre, jamais déformée ; 2. **9:16** est resté choisi ; 3. une bulle étroite, entière, toujours recadrée.

- [ ] C'est bien ce que je vois

### Étape 3 – Sans contour, avec ombre (critère 2)

1. Cliquez **Carré** dans **Forme**, allumez **Ombre**.
2. Glissez **Contour** tout à gauche : la valeur affiche « Aucun ».
3. Glissez **Contour** tout à droite, jusqu'à « 12 px ».

**Vous devez voir** : 2. plus de liseré, l'ombre reste visible sous la bulle ; 3. un liseré épais, et la bulle garde exactement sa taille et sa place (l'image rétrécit à l'intérieur).

- [ ] C'est bien ce que je vois

### Étape 4 – L'arrondi et les formes (critère 3)

1. Cliquez **Rond** dans **Forme** et essayez de bouger **Arrondi**.
2. Cliquez **Rectangle**, glissez **Arrondi** à « 0 % », puis à « 100 % ».
3. Ombre toujours allumée, regardez les coins de près.

**Vous devez voir** : 1. **Arrondi** est grisé (curseur, libellé et valeur), il ne bouge pas, la bulle reste ronde ; 2. à 0 % des coins droits, à 100 % les côtés courts en demi-cercle ; 3. l'ombre suit exactement les coins, sans bord coupé.

- [ ] C'est bien ce que je vois

### Étape 5 – Coins, plein écran, bulle masquée

1. Bulle en portrait avec ombre, pressez **Ctrl + Alt + pavé 7**, puis **pavé 3**.
2. Pressez **Ctrl + Alt + pavé 0**, puis **Ctrl + Alt + pavé 3**.
3. Éteignez la bulle (**Ctrl + Maj + C**), changez **Contour** et **Arrondi**, rallumez-la.

**Vous devez voir** : 1. la bulle et son ombre restent entières dans chaque coin ; 2. en plein écran, ni contour ni arrondi ; de retour dans le coin, le cadre réglé revient ; 3. la bulle réapparaît avec le nouveau cadre.

- [ ] C'est bien ce que je vois

### Étape 6 – Relance, préréglages, « Rétablir » (critère 4)

1. Réglez **Portrait** 9:16, contour **Blanc** 6 px, arrondi 80 %.
2. Quittez Wouzz (icône > **Quitter**), relancez `npm run tauri dev`, allumez **Effets** puis la bulle (**Ctrl + Maj + C**).
3. Enregistrez un préréglage nommé `Médaillon`. Choisissez **Tutoriel**, puis revenez à **Médaillon**.
4. Avec **Tutoriel** actif et une bulle portrait à contour blanc, cliquez **Rétablir** dans **Bulle caméra**, puis cliquez **Carré**.

**Vous devez voir** : 2. même cadre qu'avant de quitter ; 3. la bulle change à chaque préréglage et retrouve le médaillon ; 4. bulle ronde, liseré graphite de 3 px, sans ombre ; en **Carré**, l'arrondi est à « 44 % » (allure d'avant), et en **Portrait** la proportion est **3:4**.

- [ ] C'est bien ce que je vois

### Étape 7 – Fichier de réglages malmené (fiche du cambrioleur, test 1)

1. Quittez Wouzz. Ouvrez `%APPDATA%\Wouzz\settings.json` dans le Bloc-notes. Dans la rubrique `"camera"`, remplacez les valeurs par : `"border_width": 999`, `"corner_percent": -50`, `"border_color": "red; background:url(x)"`, `"portrait_ratio": "2_1"`. Enregistrez.
2. Relancez Wouzz, allumez la bulle, ouvrez Réglages > **Bulle caméra**.

**Vous devez voir** : Wouzz démarre sans perdre vos autres réglages ; contour de 12 px, coins droits (0 %), contour graphite, et en **Portrait** une proportion 3:4 ; les Réglages affichent ces mêmes valeurs.

- [ ] C'est bien ce que je vois

### Étape 8 – Arrondi pendant un zoom en direct (fiche du cambrioleur, test 3)

1. Bulle en **Rectangle**, lancez le zoom en direct, puis faites glisser vite **Arrondi** de 0 à 100 % et retour, plusieurs fois.

**Vous devez voir** : Wouzz ne se fige jamais. Limite connue et acceptée : pendant le zoom, la découpe des coins peut ne suivre qu'à la fin du zoom.

- [ ] C'est bien ce que je vois

## À la fin

- Arrêtez Wouzz (**Ctrl + C** dans le terminal), puis remettez votre fichier : supprimez `settings.json` et renommez `settings.garde.json` en `settings.json`.

## Si quelque chose ne va pas

- Notez le numéro de l'étape et ce que vous voyez à la place ; une capture d'écran aide beaucoup.
- Répondez « Non, il y a un problème » à la question de l'assistant, en citant l'étape : il s'occupe de la correction et vous redonne la fiche à refaire.
