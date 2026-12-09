# Fiche de test – US-016 – Régler chaque effet

> À faire par vous, dans l'application, comme un futur utilisateur. Durée : environ 40 minutes.
> L'assistant a déjà lancé les contrôles automatiques (règles du code et types : 0 erreur · toute la suite de tests : verte, dont les bornes de chaque réglage, la palette seule acceptée, « Rétablir » limité à une rubrique, le fichier illisible ou hors bornes ramené au « Tutoriel » avec un seul signal, le fichier verrouillé jamais écrasé, le dossier en lecture seule refusé, la molette du zoom gardée quand une couleur change) : vous n'avez aucune commande à taper.

- **Ce que cette US apporte** : une fenêtre « Réglages » en huit rubriques (Anneau, Effets de clic, Affichage des touches, Projecteur, Zoom, Annotations, Bulle caméra, Enregistrement). Chaque réglage change l'effet aussitôt, reste après une relance, et « Rétablir » remet une rubrique au « Tutoriel ». Un fichier de réglages abîmé ramène au « Tutoriel » avec une notification.
- **Date** : 2026-12-07
- **Documents** : [la spec](SPEC-US-016-regler-chaque-effet.md) · [le plan](PLAN-SPEC-US-016-regler-chaque-effet.md) · [le rapport de relecture](revues/PLAN-SPEC-US-016-regler-chaque-effet/US-2026-12-07.md)

## Avant de commencer

- **Ouvrir l'application** : Wouzz installé depuis l'installeur du 2026-12-09 (12:41). Attendez l'icône Wouzz près de l'horloge.
- **Effets coupés au lancement** (décision du test groupé) : allumez le général **Effets** dans le panneau avant l'étape 2, et après chaque relance. La fenêtre Réglages fait 600 px de haut : la liste des rubriques et la zone de droite défilent. La rubrique **Annotations** a aussi « Effacer après » (US-030), et la rubrique **Bulle caméra** liste les caméras DirectShow : leur présence est normale.
- **Mettre vos vrais réglages de côté** : Wouzz fermé, copiez `%APPDATA%\Wouzz\settings.json` en `settings.garde.json` dans le même dossier. Vous le remettrez à la fin.
- **Compte à utiliser** : aucun
- **Ce qu'il vous faut** : une webcam (deux si possible, dont une USB) ; une clé USB ; un dossier fictif `D:\Tutoriels` (ou un autre lecteur) ; un lecteur vidéo.

## Les étapes

### Étape 1 – Ouvrir les Réglages (critère 1)

1. Clic sur l'icône Wouzz, puis **Réglages**. Recommencez par le clic droit (menu de secours), **Réglages**.
2. Parcourez les rubriques à la souris, puis au clavier (Tab, flèches, Début, Fin).

**Vous devez voir** : 1. une fenêtre avec les huit rubriques à gauche, « Anneau » ouverte, « Wouzz est actif » en bas ; la seconde ouverture ramène la même fenêtre au premier plan (une seule fenêtre) ; 2. chaque rubrique montre ses réglages.

### Étape 2 – L'anneau en direct (critères 1 et 2)

1. Rubrique **Anneau** : cliquez la pastille bleue, réglez la taille sur 32 px (glisser vite, puis flèches du clavier), puis l'épaisseur et l'opacité.
2. Fermez la fenêtre (Échap) au milieu d'un glissement d'épaisseur.
3. Quittez Wouzz depuis son icône et relancez-le ; rouvrez **Réglages**.

**Vous devez voir** : 1. l'anneau devient bleu et plus petit aussitôt, sans saccade ; « 32 px » à droite du curseur ; 2. la fenêtre se ferme, l'anneau garde la dernière valeur ; 3. après la relance, l'anneau est bleu, 32 px, avec l'épaisseur réglée à l'étape 2, et les curseurs montrent les mêmes valeurs.

### Étape 3 – Rétablir (critère 4)

1. Rubrique **Projecteur** : assombrissement 70 %. Revenez à **Anneau**, cliquez **Rétablir**.

**Vous devez voir** : l'anneau reprend le « Tutoriel » (violet, taille d'origine) et ses curseurs reviennent ; le Projecteur garde 70 %.

### Étape 4 – Effets de clic et touches (critère 1)

1. **Effets de clic** : couleur du clic gauche verte, une taille et une durée. Cliquez à gauche, puis à droite sur le bureau.
2. **Affichage des touches** : position « Haut centre », texte plus grand. Allumez l'affichage des touches depuis le panneau, tapez **Ctrl + C**. Puis **Rétablir**.

**Vous devez voir** : 1. une onde verte de la taille et de la durée choisies ; le clic droit garde son autre couleur ; 2. le bandeau en haut au centre, plus grand ; après « Rétablir », de nouveau en bas au centre.

### Étape 5 – Projecteur, Zoom, Annotations (critère 1)

1. **Projecteur** allumé depuis le panneau : changez l'assombrissement et le rayon.
2. **Zoom** : grossissement de départ 3×. Déclenchez un zoom, montez à 3,5× à la molette. Ouvrez **Anneau**, changez sa couleur, revenez au zoom en cours.
3. **Annotations** : couleur bleue, épaisseur 8 px. Dessinez un trait.

**Vous devez voir** : 1. l'écran s'assombrit davantage aussitôt ; le cercle clair change de taille ; 2. le zoom part à 3× ; après le changement de couleur, il reste à 3,5× (la molette garde la main) ; 3. le trait est bleu et épais de 8 px.

### Étape 6 – Bulle caméra (critère 1)

1. **Bulle caméra** : ouvrez la liste, choisissez une caméra, puis **Carré arrondi**, puis **Rond**, puis **Rétablir**.
2. Si vous avez deux caméras : ouvrez la caméra par défaut dans un autre programme (l'application Caméra de Windows), choisissez l'autre caméra dans Wouzz et affichez la bulle.
3. Choisissez la caméra USB, débranchez-la, rouvrez **Bulle caméra**.

**Vous devez voir** : 1. « Caméra par défaut de Windows » en tête puis vos caméras ; la bulle devient carrée aux angles arrondis avec l'image choisie, redevient ronde ; « Rétablir » : bulle ronde, caméra par défaut ; 2. la bulle montre l'autre caméra, sans erreur ; 3. la caméra marquée « (absente) », la bulle prend la caméra par défaut et une notification le dit.

### Étape 7 – Dossier des vidéos (critère 1)

1. **Enregistrement** : bouton de choix, sélectionnez `D:\Tutoriels` dans la boîte Windows. Faites un enregistrement de quelques secondes.
2. Rouvrez la boîte de choix et, **boîte ouverte**, appuyez sur **Ctrl + Maj + R** ; enregistrez quelques secondes, arrêtez. Regardez la vidéo.
3. **Rétablir**.

**Vous devez voir** : 1. le chemin choisi en clair ; la vidéo dans `D:\Tutoriels` ; 2. la fenêtre Réglages se ferme ; la boîte reste à l'écran mais **n'apparaît à aucune image de la vidéo** (point à surveiller de près) ; 3. le dossier redevient `Vidéos\Wouzz`.

### Étape 8 – Dossier refusé, absent, clé retirée

1. Créez un dossier fictif, retirez-lui le droit d'écriture (Propriétés > Sécurité > Refuser « Écriture » à votre compte). Choisissez-le.
2. Choisissez un dossier sur la clé USB, enregistrez (réussi), retirez la clé, enregistrez de nouveau.
3. Choisissez un dossier, supprimez-le dans l'Explorateur, relancez Wouzz, enregistrez.

**Vous devez voir** : 1. un message explique le refus, l'ancien dossier reste affiché et utilisé ; 2. la seconde vidéo est dans `Vidéos\Wouzz` et une notification le dit ; 3. pareil : `Vidéos\Wouzz` et une notification. Wouzz démarre sans attente.

### Étape 9 – Pendant un enregistrement

1. Lancez un enregistrement, puis icône > **Réglages**.
2. Arrêtez. Ouvrez **Réglages**, lancez un enregistrement avec **Ctrl + Maj + R**, arrêtez, regardez la vidéo.

**Vous devez voir** : 1. « Arrêtez l'enregistrement pour régler les effets » ; aucun réglage modifiable ; 2. la fenêtre Réglages se ferme au démarrage ; dans la vidéo, aucune fenêtre de contrôle, et les effets ont les couleurs et tailles réglées.

### Étape 10 – Fichier abîmé (critère 3)

1. Quittez Wouzz. Copiez `settings.json` en `settings.test.json`. Ouvrez `settings.json` dans le Bloc-notes, supprimez la moitié du texte, enregistrez. Lancez Wouzz.
2. Quittez Wouzz, remettez `settings.test.json` à la place de `settings.json`, changez la taille de l'anneau en `999`, relancez.
3. Quittez, remettez `settings.test.json` en `settings.json`, relancez.

**Vous devez voir** : 1. une notification « Vos réglages étaient illisibles : Wouzz a repris ceux du préréglage Tutoriel. » ; l'anneau au « Tutoriel » ; l'accueil réapparaît ; 2. la même notification et le « Tutoriel » ; 3. aucune notification, vos réglages de l'étape 2 sont là.

Pour finir, Wouzz fermé : remettez `settings.garde.json` en `settings.json` et supprimez `settings.test.json`.

## Choix faits par Pulse, à confirmer

- Palette de 11 pastilles (dont « Ambre »), hors `docs/design.md`.
- L'accueil réapparaît après un fichier abîmé (y compris une valeur hors bornes) ; la notification revient à chaque lancement tant que le fichier n'est pas réécrit.
- Un fichier illisible pour une raison passagère (verrouillé par un antivirus) n'est ni déclaré abîmé ni écrasé : Wouzz prend le « Tutoriel » sans notification ni accueil, et n'écrit plus les réglages pendant cette session.
- La fenêtre Réglages se ferme au démarrage d'un enregistrement ; une valeur en cours de glissement est écrite à la fermeture.
- Une seconde ouverture ramène la fenêtre au premier plan (la spec notait « Une seule fenêtre » comme refusée).
- Zoom réglé en dixièmes, au pas de 0,5 ; la durée des touches ne change pas le texte tapé (2 s).
- Dossier des vidéos utilisé tel quel, sans sous-dossier `Wouzz`.
- Caméra retrouvée par son nom (la caméra par défaut est ouverte d'abord, puis celle choisie).
- Un nom ou un chemin trop long est ignoré.
- La boîte « Choisir un dossier » reste ouverte si un enregistrement démarre, mais hors de la vidéo.
- L'anneau du « Tutoriel » est violet (US-001), et non « rouge corail » comme l'écrit la spec.

## Résultat

- [ ] Tout est conforme
- [ ] Problème constaté (décrivez l'étape et ce que vous avez vu) :
