# Fiche de test – US-013 – Incruster les sous-titres

> À faire par vous, dans l'application, comme un futur utilisateur. Durée : environ 40 minutes.
> L'assistant a déjà lancé les contrôles automatiques (règles du code et types : 0 erreur · toute la suite de tests : verte, dont la création d'une version sous-titrée en 320×240 et en 1920×1080, l'annulation et la mise en page au-dessus de la bulle) : vous n'avez aucune commande à taper.

- **Ce que cette US apporte** : depuis la fenêtre de fin, « Créer une version sous-titrée » fait un second MP4, `<nom> (sous-titres).mp4`, avec les sous-titres en blanc sur un bandeau sombre, en bas de l'image ou juste au-dessus de la bulle caméra ; l'original n'est jamais modifié ; sans `.srt`, Wouzz propose de générer d'abord les sous-titres.
- **Date** : 2026-12-07
- **Documents** : [la spec](SPEC-US-013-incruster-les-sous-titres.md) · [le plan](PLAN-SPEC-US-013-incruster-les-sous-titres.md) · [le rapport de relecture](revues/PLAN-SPEC-US-013-incruster-les-sous-titres/US-2026-12-07.md)

## Avant de commencer

- **Ouvrir l'application** : Wouzz installé depuis l'installeur du 2026-12-09 (12:41). Attendez l'icône Wouzz près de l'horloge.
- **Les interrupteurs** (Sous-titres, Son du PC, Bulle caméra, Effets) sont dans le **panneau** qui s'ouvre au clic sur l'icône ; allumez les effets pour la bulle caméra (étape 8).
- **Compte à utiliser** : aucun
- **Ce qu'il vous faut** : un micro ; une webcam ; un tableur à fond blanc avec des données fictives ; le Bloc-notes ; un lecteur vidéo (VLC ou Films et TV) ; le dossier `Vidéos\Wouzz` ouvert dans l'Explorateur, avec les fichiers cachés visibles (**Affichage > Afficher > Éléments masqués**) ; le modèle des sous-titres déjà présent (US-012).

## Les étapes

### Étape 1 – Créer une version sous-titrée (critère 1)

1. **Sous-titres** allumé, ouvrez le tableur, enregistrez au moins 1 min 20 en parlant ; vers 1 min 12, dites « On insère un tableau croisé dynamique. ». Arrêtez, attendez **Sous-titres créés**.
2. Dans la fenêtre de fin, cliquez **Créer une version sous-titrée**.

**Vous devez voir** : **Version sous-titrée… n %** qui monte, puis un bouton pour ouvrir la version ; dans le dossier, `<nom> (sous-titres).mp4` à côté de l'original, et aucun fichier `.part` caché. **Notez la durée de création.**

### Étape 2 – Lire la version et l'original (critère 1)

1. Ouvrez la version, allez à 1 min 12.
2. Ouvrez l'original.
3. Clic droit sur chaque fichier, **Propriétés**, onglet **Détails**.

**Vous devez voir** : 1. la réplique en blanc sur un bandeau sombre, en bas et centrée, lisible sur le fond blanc du tableur, au bon moment, voix calée jusqu'à la fin ; 2. aucun sous-titre, date et taille inchangées ; 3. même largeur et hauteur (par ex. 1920 × 1080), même nombre d'images par seconde, du son dans les deux.

### Étape 3 – Une correction au Bloc-notes est reprise (critère 1)

1. Ouvrez le `.srt` au Bloc-notes, changez un mot d'une réplique (par ex. « croisé » en « CROISÉ »), enregistrez.
2. Recréez la version sous-titrée.

**Vous devez voir** : `<nom> (sous-titres) (2).mp4`, avec le mot changé dans l'image ; la première version n'est pas écrasée.

### Étape 4 – Annuler à 30 % (critère 1)

1. Cliquez **Créer une version sous-titrée**, puis **Annuler** vers 30 %.

**Vous devez voir** : un message d'annulation en gris (pas en rouge), qui peut mettre quelques secondes ; aucune nouvelle version ni `.part` ; l'original se lit.

### Étape 5 – Fermer la fenêtre de fin pendant la création (critère 1)

1. Lancez la création, fermez la fenêtre de fin vers 30 %.

**Vous devez voir** : quelques secondes plus tard, ni version ni `.part` dans le dossier.

### Étape 6 – `.srt` vidé (critère 1)

1. Ouvrez le `.srt` au Bloc-notes, effacez tout, enregistrez. Cliquez **Créer une version sous-titrée**.

**Vous devez voir** : un message clair, sans chemin ni code ; aucun fichier créé.

### Étape 7 – Créer une version pendant un enregistrement (point à surveiller)

1. Lancez la création d'une version sous-titrée, puis démarrez tout de suite un nouvel enregistrement de 20 s, arrêtez-le.

**Vous devez voir** : la version et le nouvel enregistrement aboutissent tous les deux. Un échec de l'un d'eux (message d'encodeur) est à noter : un défaut de ce genre a été corrigé sans pouvoir être reproduit à coup sûr.

### Étape 8 – Bulle caméra et sous-titres (critère 2)

1. **Sous-titres** et **Bulle caméra** allumés (panneau de l'icône, ou Ctrl + Maj + C pour la bulle), bulle en bas à droite. Enregistrez en parlant ; à mi-chemin, glissez la bulle en bas à gauche et parlez encore. Arrêtez.
2. Créez la version sous-titrée et lisez-la.

**Vous devez voir** : chaque réplique entièrement visible, centrée, juste au-dessus de la bulle quand elle la croiserait, et qui suit la bulle après son déplacement. Limite connue : après un redémarrage de Wouzz, la place de la bulle n'est plus connue et les sous-titres restent en bas.

### Étape 9 – Vidéo sans `.srt` : la proposition (critère 3)

1. **Sous-titres** et **Son du PC** éteints, enregistrez quelques secondes en parlant. Cliquez **Créer une version sous-titrée**.
2. Cliquez **Annuler** dans la petite fenêtre.
3. Recommencez, cliquez **Générer les sous-titres**.

**Vous devez voir** : 1. une petite fenêtre « Cette vidéo n'a pas encore de sous-titres. Les générer d'abord ? », sans mention du son du PC, absente de la vidéo ; 2. elle se ferme, aucun fichier créé ; 3. **Transcription… n %**, puis le `.srt`, puis **Version sous-titrée… n %**, puis la version.

### Étape 10 – Proposition avec le son du PC, et cas voisins (critère 3)

1. Enregistrez avec **Son du PC** allumé, sans `.srt`, cliquez **Créer une version sous-titrée**.
2. Ouvrez deux fenêtres de fin de deux vidéos sans `.srt` ; cliquez **Créer une version sous-titrée** dans la première, puis dans la seconde.
3. Mettez le modèle de côté (renommez `ggml-small-q5_1.bin` en `.garde` dans `%LOCALAPPDATA%\Wouzz\models`, Wouzz fermé), relancez, demandez une version d'une vidéo sans `.srt`, **Générer les sous-titres**, puis **Annuler** dans la fenêtre du modèle. Remettez le nom du modèle ensuite.

**Vous devez voir** : 1. la proposition prévient que les paroles du son du PC peuvent entrer dans les sous-titres ; 2. la seconde fenêtre de fin dit « Une autre proposition de sous-titres est déjà ouverte. » ; 3. la fenêtre du modèle parle de « Créer une version sous-titrée » (et non de l'interrupteur « Sous-titres »), et rien n'est créé.

## Choix faits par Pulse, à confirmer

- Texte dessiné en Segoe UI, bandeau gris foncé opaque à 70 %.
- Nom suivant d'une version : `(sous-titres) (2)`, jamais d'écrasement.
- Fermer la fenêtre de fin annule la création (et la transcription lancée pour elle).
- Le son du PC est connu depuis l'enregistrement : une vidéo d'une session précédente n'a pas l'avertissement.
- Un `.srt` enregistré en ANSI affiche mal les accents (UTF-8, le défaut du Bloc-notes, est bien lu).

## Résultat

- [ ] Tout est conforme
- [ ] Problème constaté (décrivez l'étape et ce que vous avez vu) :
