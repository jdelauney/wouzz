# Fiche de test – US-005 – Ajouter la voix du micro (test groupé T14 à T16)

> À faire par vous, sur votre PC, comme un futur créateur. Durée : environ 25 minutes (plus 30 minutes d'enregistrement si vous n'avez pas déjà fait l'étape 3 de la fiche US-004).
> L'assistant a déjà lancé les contrôles automatiques le 2026-12-07 : `cargo test` toute la suite verte (dont 75 tests de la bibliothèque, et les tests `av_clock`, `mic_choice`, `microphone_lost`) · `npm run test` 39 tests réussis · Clippy et `npm run check` sans erreur. Vous n'avez aucune commande à taper.

- **Ce que cette US apporte** : votre voix s'entend dans la vidéo, en même temps que vos gestes, même après 30 minutes ; sans micro ou sans accès au micro, vous êtes averti avant le compte à rebours et pouvez enregistrer sans voix.
- **Date** : 2026-12-07
- **Documents** : [la spec](SPEC-US-005-ajouter-la-voix-du-micro.md) · [le plan](PLAN-SPEC-US-005-ajouter-la-voix-du-micro.md) · [le rapport de relecture](revues/PLAN-SPEC-US-005-ajouter-la-voix-du-micro/US-2026-12-06.md)

## Avant de commencer

- **Ouvrir l'application** : l'assistant a lancé Wouzz pour vous : l'icône de Wouzz est près de l'horloge, en bas à droite (au besoin derrière la petite flèche **^**), et l'anneau entoure votre curseur.
- **Si l'application n'est pas ouverte** (vous relisez la fiche plus tard) : dans VS Code, menu **Terminal** puis **Nouveau terminal** ; tapez `npm run tauri dev` puis **Entrée** ; attendez l'icône près de l'horloge. Pour l'arrêter à la fin : clic droit sur l'icône, **Quitter Wouzz** (ou cliquez dans le terminal, puis **Ctrl + C**).
- **Compte à utiliser** : aucun.
- **Ce qu'il vous faut** : un micro-casque (de préférence USB, qu'on peut débrancher) réglé comme micro par défaut de Windows ; un casque ou des haut-parleurs pour écouter les vidéos ; le classeur Excel `Ventes 2026` (fictif).
- **Après chaque arrêt**, la fenêtre de fin s'ouvre en haut de l'écran : cliquez sur **Ouvrir** pour lire la vidéo.

## Ce que l'assistant a déjà prouvé (une ligne chacun)

- La vidéo porte bien une piste son (AAC 48 kHz), de même durée que l'image à 25 ms près ; la voix elle-même reste à écouter.
- Horloge commune : à la 30e minute, son et image gardent la même position à 20 ms près, même avec une carte son qui dérive ; un trou dans le son ne crée pas de décalage (tests `av_clock`).
- « Annuler » dans l'avertissement ne crée aucune vidéo ; un micro perdu en cours laisse une vidéo complète, muette ensuite (tests `mic_choice`, `microphone_lost`).
- Barre et compte à rebours toujours exclus de la capture pendant un enregistrement avec voix.

## Les étapes

Tout reste à constater à l'oreille ou à l'écran : les étapes suivent l'ordre du plan.

### Étape 1 – Votre voix, synchronisée, en stéréo

1. Pressez **Ctrl + Maj + R**. Regardez la barre d'enregistrement en haut au centre : l'icône du micro n'est pas barrée (« Micro actif » au survol).
2. Dans Excel, dites « Je clique sur Insertion » au moment exact où vous cliquez sur l'onglet **Insertion**. Recommencez deux fois avec d'autres boutons.
3. Pressez **Ctrl + Maj + R**, puis **Ouvrir** dans la fenêtre de fin. Écoutez au casque.

**Vous devez voir et entendre** : votre voix, claire, au moment où l'onde du clic apparaît (aucun décalage perceptible) ; la voix sort **des deux côtés** du casque (son stéréo, changé au test groupé), pas d'une seule oreille.

- [ ] C'est bien ce que je vois et entends

### Étape 2 – 30 minutes sans décalage

1. Si vous avez fait l'étape 3 de la fiche US-004 en disant « top », ouvrez cette vidéo. Sinon : **Ctrl + Maj + R**, travaillez 30 minutes, et vers la 30e minute dites « top » au moment exact où vous cliquez sur une cellule ; **Ctrl + Maj + R**, **Ouvrir**.
2. Allez à la fin de la vidéo et écoutez le « top ».

**Vous devez entendre** : le « top » tombe au moment où l'onde du clic apparaît, comme au début de la vidéo.

- [ ] C'est bien ce que je vois et entends

### Étape 3 – Aucun micro branché : avertissement, puis « Enregistrer sans voix »

1. Débranchez votre micro (ou, s'il est intégré : **Windows + I** > **Système** > **Son**, section **Entrée**, cliquez sur le micro, puis **Ne pas autoriser** ; faites-le pour chaque micro).
2. Menu de l'icône (clic droit sur l'icône de Wouzz), **Démarrer l'enregistrement**.
3. Lisez l'avertissement, puis cliquez sur **Enregistrer sans voix**.
4. Regardez l'icône du micro dans la barre (survolez-la), enregistrez 10 secondes en parlant, **Arrêter**, **Ouvrir**.

**Vous devez voir** : avant tout compte à rebours, une fenêtre « Aucun micro trouvé » : « Branchez un micro puis relancez l'enregistrement, ou enregistrez cette vidéo sans voix. », avec **Annuler** et **Enregistrer sans voix**. Après le choix, le compte à rebours, puis la barre avec l'icône du micro **barrée** (« Sans voix » au survol). La vidéo est muette.

- [ ] C'est bien ce que je vois

### Étape 4 – Aucun micro branché : « Annuler » et Échap

1. Micro toujours débranché, **Démarrer l'enregistrement**, puis **Annuler**.
2. Recommencez, et cette fois appuyez sur **Échap**.

**Vous devez voir** : à chaque fois, la fenêtre se ferme, aucun compte à rebours, aucune nouvelle vidéo dans votre dossier Vidéos\Wouzz.

- [ ] C'est bien ce que je vois

### Étape 5 – Accès au micro refusé dans Windows

1. Rebranchez (ou réautorisez) votre micro.
2. **Windows + I** > **Confidentialité et sécurité** > **Microphone** : désactivez **Autoriser les applications de bureau à accéder à votre microphone**.
3. Menu de l'icône, **Démarrer l'enregistrement**.
4. Cliquez sur **Ouvrir les paramètres du micro**.
5. Dans la page ouverte, réactivez l'accès des applications de bureau. Revenez au menu de l'icône, **Démarrer l'enregistrement**, enregistrez 10 secondes en parlant, arrêtez, écoutez.

**Vous devez voir** : au geste 3, une fenêtre « Windows bloque le micro » qui explique comment autoriser le micro, avec **Ouvrir les paramètres du micro**, **Enregistrer sans voix** et **Annuler** ; au geste 4, la page **Microphone** des paramètres de Windows s'ouvre et l'avertissement se ferme sans démarrer ; au geste 5, l'enregistrement démarre normalement et la voix s'entend.

- [ ] C'est bien ce que je vois

### Étape 6 – Micro débranché pendant l'enregistrement

1. Micro-casque USB branché, **Ctrl + Maj + R**, parlez pendant 2 minutes (comptez à voix haute, par exemple).
2. Débranchez le micro-casque, et continuez 1 minute en cliquant dans Excel.
3. Regardez la barre, puis **Ctrl + Maj + R**, **Ouvrir**.
4. Rebranchez le micro-casque.

**Vous devez voir** : au débranchement, une notification Windows « Micro débranché » : « Le micro n'est plus disponible. L'enregistrement continue, mais la suite de la vidéo n'aura pas de voix. » ; l'icône du micro de la barre devient barrée ; la vidéo dure environ 3 minutes, avec la voix pendant les 2 premières, l'image continue jusqu'au bout. La notification est visible dans la vidéo : c'est accepté pour cette version (fenêtre de Windows, impossible à exclure).

- [ ] C'est bien ce que je vois

## Si quelque chose ne va pas

- Notez le numéro de l'étape et ce que vous voyez ou entendez à la place ; pour un décalage, notez le moment dans la vidéo (minute:seconde) et l'écart estimé.
- Répondez « Non, il y a un problème » à la question de l'assistant, en citant l'étape : il s'occupe de la correction et vous redonne la fiche à refaire.
