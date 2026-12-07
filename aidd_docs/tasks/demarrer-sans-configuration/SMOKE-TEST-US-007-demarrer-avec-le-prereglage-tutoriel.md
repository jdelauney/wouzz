# Fiche de test – US-007 – Démarrer avec le préréglage « Tutoriel » (test groupé T17 à T19)

> À faire par vous, sur votre PC, comme un futur créateur. Durée : environ 20 minutes (Wouzz est relancé plusieurs fois).
> L'assistant a déjà lancé les contrôles automatiques le 2026-12-07 : `cargo test` toute la suite verte (dont 75 tests de la bibliothèque, et les tests `settings_store` et `onboarding`) · `npm run test` 39 tests réussis · Clippy et `npm run check` sans erreur. Vous n'avez aucune commande à taper, à part relancer Wouzz.

- **Ce que cette US apporte** : au premier lancement, un accueil en 2 étapes active le préréglage « Tutoriel » (anneau, effets de clic, affichage des touches, micro, 1080p) et vérifie votre micro ; ensuite, Wouzz démarre directement, prêt à enregistrer ; avec un micro bloqué, vous terminez quand même et savez comment l'autoriser.
- **Date** : 2026-12-07
- **Documents** : [la spec](SPEC-US-007-demarrer-avec-le-prereglage-tutoriel.md) · [le plan](PLAN-SPEC-US-007-demarrer-avec-le-prereglage-tutoriel.md) · [le rapport de relecture](revues/PLAN-SPEC-US-007-demarrer-avec-le-prereglage-tutoriel/US-2026-12-06.md)

## Avant de commencer

- **Ouvrir l'application** : l'assistant a lancé Wouzz pour vous. Comme vous avez déjà terminé l'accueil, il démarre directement : icône près de l'horloge, anneau autour du curseur.
- **Relancer Wouzz** (plusieurs étapes le demandent) : clic droit sur l'icône de Wouzz près de l'horloge, **Quitter Wouzz** ; puis, dans VS Code, menu **Terminal** puis **Nouveau terminal** (ou le terminal déjà ouvert), tapez `npm run tauri dev` puis **Entrée**. Attendez l'accueil ou l'icône (une à deux minutes la première fois). Pour l'arrêter à la fin : **Quitter Wouzz** (ou cliquez dans le terminal, puis **Ctrl + C**).
- **Revoir l'accueil** : Wouzz étant quitté, ouvrez l'Explorateur, tapez `%APPDATA%\Wouzz` dans la barre d'adresse puis **Entrée** ; clic droit sur `settings.json` > **Ouvrir avec** > **Bloc-notes** ; remplacez `"onboarding_done": true` par `"onboarding_done": false` ; **Ctrl + S**, fermez le Bloc-notes ; relancez Wouzz.
- **Compte à utiliser** : aucun.
- **Ce qu'il vous faut** : votre micro-casque, réglé comme micro par défaut de Windows.

## Ce que l'assistant a déjà prouvé (une ligne chacun)

- Relance après l'accueil terminé : pas d'accueil, anneau visible, icône près de l'horloge (script).
- Réglages absents : l'accueil s'affiche ; réglages abîmés : Wouzz démarre avec « Tutoriel », sans planter (tests `settings_store`).
- Accueil fermé avant « Terminer » : Wouzz se ferme sans rien écrire, l'accueil revient au lancement suivant (test `onboarding` et app réelle).
- L'accueil est exclu de la capture ; votre essai du 2026-12-06 était concluant (micro trouvé, jauge, accueil fermé, icône créée).

## Les étapes

Les points que l'assistant n'a pas pu voir à l'écran viennent d'abord.

### Étape 1 – Premier lancement : l'accueil s'ouvre et se termine (échec à surveiller)

1. Faites « Revoir l'accueil » (voir « Avant de commencer »).
2. Attendez l'ouverture de l'accueil, au centre de l'écran principal.
3. Étape 1 : lisez la carte **Tutoriel** (déjà choisie) et ce qu'elle active, puis cliquez sur **Suivant**.
4. Étape 2 : lisez le nom de votre micro, dites « Bonjour » et regardez la jauge ; lisez le rappel sous la jauge.
5. Cliquez sur **Terminer**.

**Vous devez voir** : l'accueil s'ouvre (s'il ne s'ouvre pas, ou s'il reste affiché et figé après **Terminer**, notez-le précisément : c'est l'échec non reproduit qu'on surveille ; au tout premier lancement après une mise à jour, l'icône peut apparaître après 10 s pendant que la page se prépare). Étape 1 : « 1 / 2 », la carte **Tutoriel** avec Anneau, Effets de clic, Affichage des touches, micro, « MP4 · 1080p · 30 i/s ». Étape 2 : le nom de votre micro, une jauge qui bouge quand vous parlez (« Le micro capte votre voix »), et le rappel « Démarrez un enregistrement depuis l'icône près de l'horloge, ou avec Ctrl + Maj + R ». Après **Terminer** : l'accueil se ferme, l'icône apparaît près de l'horloge, l'anneau entoure le curseur.

- [ ] C'est bien ce que je vois

### Étape 2 – Le micro se ferme en quittant l'étape 2

1. Pendant l'étape 2 de l'accueil (refaites l'étape 1 si besoin), regardez la barre des tâches près de l'horloge : le petit pictogramme de micro de Windows est allumé.
2. Cliquez sur **Précédent**, puis regardez de nouveau ; revenez à l'étape 2, puis **Terminer** et regardez encore.

**Vous devez voir** : le pictogramme de micro de Windows disparaît dès que vous quittez l'étape 2 (Précédent ou Terminer) : le micro n'est pas gardé ouvert.

- [ ] C'est bien ce que je vois

### Étape 3 – Prêt à enregistrer : effets, touches et voix en 1080p

1. Après **Terminer**, cliquez dans Excel ou ailleurs, pressez **Ctrl + T**.
2. Pressez **Ctrl + Maj + R**, parlez 10 secondes en cliquant, **Ctrl + Maj + R**, puis **Ouvrir** dans la fenêtre de fin.

**Vous devez voir** : l'anneau, les ondes des clics et « Ctrl + T » sont actifs ; la vidéo contient votre voix et mesure 1080 px de haut (clic droit sur la vidéo > **Propriétés** > **Détails**).

- [ ] C'est bien ce que je vois

### Étape 4 – Micro bloqué par Windows pendant l'accueil : on termine quand même

1. Quittez Wouzz. **Windows + I** > **Confidentialité et sécurité** > **Microphone** : désactivez **Autoriser les applications de bureau à accéder à votre microphone**.
2. Faites « Revoir l'accueil », **Suivant** jusqu'à l'étape 2.
3. Lisez l'explication, cliquez sur **Ouvrir les paramètres du micro**, puis revenez à l'accueil **sans rien changer**.
4. Cliquez sur **Terminer**.
5. Menu de l'icône, **Démarrer l'enregistrement** : dans l'avertissement « Windows bloque le micro », choisissez **Enregistrer sans voix** ; enregistrez 5 secondes, arrêtez.
6. Réactivez l'accès au micro des applications de bureau.

**Vous devez voir** : à l'étape 2, une explication pour autoriser le micro (« Activez « Autoriser les applications de bureau à accéder à votre microphone » », puis « Revenez ici et vérifiez de nouveau »), avec **Ouvrir les paramètres du micro** et **Vérifier de nouveau** ; le bouton ouvre la page **Microphone** des paramètres ; **Terminer** reste possible : l'accueil se ferme, l'icône apparaît ; l'enregistrement se fait sans voix (icône du micro barrée dans la barre).

- [ ] C'est bien ce que je vois

### Étape 5 – Aucun micro branché pendant l'accueil

1. Quittez Wouzz, débranchez votre micro-casque (ou, pour un micro intégré : **Windows + I** > **Système** > **Son**, section **Entrée**, cliquez sur le micro, **Ne pas autoriser**).
2. Faites « Revoir l'accueil », **Suivant**.
3. Rebranchez (ou réautorisez) le micro, puis cliquez sur **Vérifier de nouveau**.
4. **Terminer**.

**Vous devez voir** : pendant la vérification, une roue « Vérification du micro… » et **Terminer** inactif quelques instants ; sans micro : un message « Vous pourrez enregistrer sans voix. Pour ajouter votre voix, branchez un micro, puis vérifiez de nouveau. », **Terminer** actif ; après **Vérifier de nouveau**, le nom du micro et la jauge.

- [ ] C'est bien ce que je vois

### Étape 6 – Fermer l'accueil avant « Terminer »

1. Quittez Wouzz, faites « Revoir l'accueil », **Suivant**.
2. Appuyez sur **Échap**.
3. Survolez la croix en haut à droite de l'accueil, puis cliquez dessus.
4. Relancez Wouzz.

**Vous devez voir** : **Échap** ne ferme pas l'accueil ; l'infobulle de la croix dit « Fermer : Wouzz se ferme » ; après le clic, l'accueil et Wouzz se ferment (pas d'icône près de l'horloge) ; à la relance, l'accueil s'affiche de nouveau. Terminez-le (**Suivant**, **Terminer**).

- [ ] C'est bien ce que je vois

### Étape 7 – Relance après l'accueil : directement prêt

1. Relancez Wouzz une dernière fois.

**Vous devez voir** : pas d'accueil ; l'icône près de l'horloge, l'anneau, les effets de clic et l'affichage des touches actifs, comme vous les aviez laissés. Votre `settings.json` porte de nouveau `"onboarding_done": true`.

- [ ] C'est bien ce que je vois

## Si quelque chose ne va pas

- Notez le numéro de l'étape et ce que vous voyez à la place ; l'accueil n'apparaît pas sur les captures d'écran : photographiez l'écran ou décrivez-le. Si l'accueil ne s'ouvre pas ou reste figé, copiez aussi les dernières lignes du terminal de VS Code.
- Répondez « Non, il y a un problème » à la question de l'assistant, en citant l'étape : il s'occupe de la correction et vous redonne la fiche à refaire.
