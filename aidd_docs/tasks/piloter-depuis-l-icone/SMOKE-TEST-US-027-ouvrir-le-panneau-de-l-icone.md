# Fiche de test – US-027 – Ouvrir le panneau de l'icône

> À faire par vous, dans l'application, comme un futur utilisateur. Durée : environ 25 minutes.
> L'assistant a déjà lancé les contrôles automatiques (règles du code et types : 0 erreur · toute la suite de tests : verte, dont la position du panneau au-dessus de l'icône, le refus des actions inconnues et l'envoi de l'état du panneau après chaque changement venu du raccourci, de la barre ou du panneau) : vous n'avez aucune commande à taper.

- **Ce que cette US apporte** : un clic gauche sur l'icône près de l'horloge ouvre un panneau, comme ceux du son et du Wi-Fi de Windows 11 : préréglage actif en tête, effets, « Enregistrer » ou « Arrêter », frappe, son du PC, sous-titres, bulle caméra, « Pause » pendant un enregistrement, « Quitter ». Le clic droit garde un petit menu de secours. Le panneau n'apparaît jamais dans la vidéo.
- **Date** : 2026-12-07
- **Documents** : [la spec](SPEC-US-027-ouvrir-le-panneau-de-l-icone.md) · [le plan](PLAN-SPEC-US-027-ouvrir-le-panneau-de-l-icone.md) · [le rapport de relecture](revues/PLAN-SPEC-US-027-ouvrir-le-panneau-de-l-icone/US-2026-12-07.md)

## Avant de commencer

- **Ouvrir l'application** : Wouzz installé depuis l'installeur du 2026-12-09 (12:41). Attendez l'icône Wouzz près de l'horloge.
- **Au lancement, les effets sont coupés** (décision du test groupé) : à l'étape 1, l'interrupteur **Effets** est éteint ; allumez-le avant l'étape 4. Les US-028 et US-029 ont ajouté au panneau un interrupteur par effet et le choix du micro : leur présence est normale.
- **Compte à utiliser** : aucun
- **Ce qu'il vous faut** : un micro ; une webcam ; un second écran pour l'étape 9 (sinon, passez-la) ; un lecteur vidéo (VLC ou Films et TV).

## Les étapes

### Étape 1 – Ouvrir le panneau (critère 1)

1. Cliquez (clic gauche) sur l'icône Wouzz près de l'horloge.

**Vous devez voir** : le panneau au-dessus de l'icône, entièrement visible, sans couvrir la barre des tâches ; de haut en bas : « Tutoriel », l'interrupteur **Effets**, **Enregistrer**, **Afficher la frappe** et son avertissement, **Son du PC**, **Sous-titres**, **Bulle caméra**, **Quitter** ; pas de **Pause** ; la hauteur du panneau suit son contenu (ni grand vide en bas, ni ligne coupée).

### Étape 2 – Fermer le panneau (critère 3)

1. Panneau ouvert, cliquez sur le bureau.
2. Rouvrez-le, appuyez sur **Échap**.
3. Rouvrez-le, cliquez de nouveau sur l'icône.

**Vous devez voir** : le panneau se ferme à chaque fois ; au point 3, il ne se rouvre pas aussitôt.

### Étape 3 – Le clavier (critère 1)

1. Ouvrez le panneau, appuyez sur **Tab** jusqu'à **Enregistrer**, puis **Entrée**.
2. Arrêtez l'enregistrement par **Ctrl + Maj + R**.

**Vous devez voir** : 1. le focus visible à chaque pas ; le panneau se ferme et l'enregistrement démarre (compte à rebours) ; 2. la fenêtre de fin s'ouvre.

### Étape 4 – Enregistrer, Pause, Arrêter depuis le panneau (critères 1 et 2)

1. Ouvrez le panneau, cliquez **Enregistrer**.
2. Rouvrez-le : cliquez **Pause**, puis **Reprendre**.
3. Rouvrez-le, coupez l'interrupteur **Effets**, bougez la souris et cliquez quelque part, puis rétablissez-le.
4. Rouvrez-le, cliquez **Arrêter**. Lisez la vidéo.

**Vous devez voir** : 1. le panneau se ferme, l'enregistrement démarre ; 2. le bouton dit **Arrêter**, **Pause** est présent, entre **Bulle caméra** et **Quitter**, et met en pause ; 3. l'anneau et les effets de clic disparaissent aussitôt puis reviennent ; 4. la fenêtre de fin ; dans la vidéo, les effets absents pendant la coupure, **et le panneau absent de toute la vidéo**.

### Étape 5 – Le panneau suit le raccourci (point corrigé)

1. Ouvrez le panneau, appuyez sur **Ctrl + Maj + R**.
2. Pendant le compte à rebours, rouvrez le panneau et basculez aussitôt **Son du PC**.

**Vous devez voir** : Wouzz ne se fige pas (point corrigé à la relecture de contrôle) ; le bouton du panneau passe à **Arrêter** sans avoir à le rouvrir ; deux clics rapides sur **Enregistrer** ne lancent jamais deux enregistrements.

### Étape 6 – Bulle caméra : aucun gel (point corrigé, critique)

1. Ouvrez le panneau, allumez **Bulle caméra**, puis, dans la seconde, basculez **Son du PC** et **Effets**.
2. Recommencez pendant un enregistrement, puis arrêtez-le.

**Vous devez voir** : pendant l'ouverture de la bulle (environ 1 s), l'interrupteur **Bulle caméra** est grisé et ne réagit plus ; Wouzz ne se fige jamais ; la bulle apparaît ; l'enregistrement s'arrête normalement et la vidéo se lit. Un gel de Wouzz est à noter en priorité.

### Étape 7 – Les autres cases (critère 1)

1. Allumez puis éteignez **Afficher la frappe**, **Son du PC**, **Sous-titres**.

**Vous devez voir** : chaque interrupteur garde son état à la réouverture du panneau, avec les mêmes règles que leurs US (avertissement de la frappe, avertissement du son du PC).

### Étape 8 – Le menu de secours (critère 3)

1. Clic droit sur l'icône, sans enregistrement.
2. Cliquez **Enregistrer**, puis refaites un clic droit.
3. Cliquez **Arrêter**.

**Vous devez voir** : 1. un petit menu « Enregistrer », « Réglages », « Quitter » ; 2. il propose « Arrêter », « Réglages », « Quitter » ; 3. la fenêtre de fin s'ouvre. (Si le raccourci Ctrl + Maj + R est pris par une autre application, l'infobulle de l'icône renvoie au « panneau de l'icône ».)

### Étape 9 – Deux écrans (critère 4)

1. Mettez le curseur sur l'écran secondaire, ouvrez le panneau (l'icône est sur l'écran principal), cliquez **Enregistrer**, arrêtez après 5 s.

**Vous devez voir** : la vidéo montre l'écran secondaire.

### Étape 10 – Quitter (critère 1)

1. Pendant un enregistrement, ouvrez le panneau et cliquez **Quitter**.

**Vous devez voir** : Wouzz se ferme comme depuis l'ancien menu (vidéo finalisée et lisible dans `Vidéos\Wouzz`).

## Choix faits par Pulse, à confirmer

- Hauteur du panneau calée sur son contenu, entre 200 et 900 points.
- Si le panneau ne peut pas être protégé de la capture, il ne s'ouvre pas, sans message : le clic droit reste disponible (accepté par la spec).

## Résultat

- [ ] Tout est conforme
- [ ] Problème constaté (décrivez l'étape et ce que vous avez vu) :
