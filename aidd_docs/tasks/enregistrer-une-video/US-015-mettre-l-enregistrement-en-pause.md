# US-015 – Mettre l'enregistrement en pause

> Produit par `/pulse:nouveau` le 2026-12-06 · Groupe : Enregistrer une vidéo (`enregistrer-une-video`) · Référentiel : `docs/user-stories.md`.
> Spec : `SPEC-US-015-mettre-l-enregistrement-en-pause.md` · Plan : `PLAN-SPEC-US-015-mettre-l-enregistrement-en-pause.md` (dans ce même dossier, une fois écrits).
> Ticket : — (fichiers seuls)

**En tant que** créateur, **je souhaite** mettre l'enregistrement en pause **afin de** préparer l'étape suivante sans couper la vidéo au montage.

**Priorité** : Essentiel · **Taille** : S · **Dépend de** : US-004

## Règle(s) métier

- Rien de ce qui se passe pendant la pause n'apparaît dans la vidéo, ni image ni son. — *proposé par Pulse*

## Exemple concret

- Claire doit ouvrir un second classeur qui met 20 secondes à charger.
- Elle clique sur « Pause » dans la barre d'enregistrement, ouvre le classeur, puis clique sur « Reprendre ».
- La vidéo passe directement du premier classeur au second, déjà ouvert.

## Critères d'acceptation

1. **Cas nominal** – **Étant donné** un enregistrement en cours, **lorsque** le créateur clique sur « Pause » puis « Reprendre », **alors** la vidéo ne contient rien de la période de pause.
2. **Cas alternatif** – **Étant donné** un enregistrement en pause, **lorsque** le créateur clique sur « Arrêter », **alors** la vidéo est créée avec ce qui précède la pause.
3. **Cas limite** – **Étant donné** la pause active, **lorsque** le créateur regarde la barre, **alors** le chrono est figé et l'état « En pause » est clairement visible.

## Hors périmètre de cette US

- Raccourci de pause personnalisable (US-018).

## Questions ouvertes

- aucune

## Prête (INVEST et Definition of Ready)

- [x] **INVEST** : indépendante, négociable, utile à l'utilisateur, estimable, petite (S ou M), testable
- [x] Critères d'acceptation complets, dont au moins un cas d'erreur ou limite
- [x] Dépendances notées (« Dépend de »)
- [x] Aucune question bloquante
