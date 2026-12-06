# US-004 – Enregistrer l'écran avec les effets

> Produit par `/pulse:nouveau` le 2026-12-06 · Groupe : Enregistrer une vidéo (`enregistrer-une-video`) · Référentiel : `docs/user-stories.md`.
> Spec : `SPEC-US-004-enregistrer-l-ecran-avec-les-effets.md` · Plan : `PLAN-SPEC-US-004-enregistrer-l-ecran-avec-les-effets.md` (dans ce même dossier, une fois écrits).
> Ticket : — (fichiers seuls)

**En tant que** créateur, **je souhaite** enregistrer mon écran en un clic, effets compris **afin d'**obtenir une vidéo de mon tutoriel sans autre logiciel.

**Priorité** : Indispensable · **Taille** : M · **Dépend de** : US-001

## Règle(s) métier

- La vidéo montre exactement ce que voit le créateur, effets compris (anneau, clics, touches), mais jamais les fenêtres de contrôle de Wouzz (icône et son menu, barre d'enregistrement, réglages, accueil, fin d'enregistrement). — *décidé par vous*

## Exemple concret

- Claire clique sur « Démarrer l'enregistrement » dans le menu de l'icône près de l'horloge.
- Un compte à rebours de 3 secondes, puis une barre flottante affiche « REC 00:00 ».
- Elle montre son tableau croisé pendant 4 minutes, puis clique sur « Arrêter ».
- Le fichier `Vidéos\Wouzz\2026-12-06 14-32.mp4` contient ses 4 minutes, avec l'anneau et les clics, sans la barre REC.

## Critères d'acceptation

1. **Cas nominal** – **Étant donné** les effets activés, **lorsque** le créateur démarre puis arrête un enregistrement, **alors** une vidéo MP4 en 1080p est créée et montre l'écran avec l'anneau, les clics et les touches.
2. **Cas limite** – **Étant donné** un enregistrement en cours, **lorsque** la barre d'enregistrement, le menu de l'icône ou la fenêtre Réglages sont affichés à l'écran, **alors** ils n'apparaissent pas dans la vidéo, alors que l'anneau, les clics et les touches y apparaissent.
3. **Cas d'erreur** – **Étant donné** un disque presque plein, **lorsque** l'espace manque pendant l'enregistrement, **alors** l'enregistrement s'arrête, la vidéo déjà enregistrée est conservée et un message explique pourquoi.
4. **Cas alternatif** – **Étant donné** plusieurs écrans, **lorsque** le créateur démarre un enregistrement, **alors** l'écran où se trouve le curseur est enregistré.

## Hors périmètre de cette US

- Son (US-005, US-014) ; pause (US-015) ; choix de la qualité (US-024) ; choix d'une fenêtre ou d'une zone précise.

## Questions ouvertes

- aucune

## Prête (INVEST et Definition of Ready)

- [x] **INVEST** : indépendante, négociable, utile à l'utilisateur, estimable, petite (S ou M), testable
- [x] Critères d'acceptation complets, dont au moins un cas d'erreur ou limite
- [x] Dépendances notées (« Dépend de »)
- [x] Aucune question bloquante
