# US-033 – Corriger les sous-titres avant de les incruster

> Produit par `/pulse:us` le 2026-12-07 · Groupe : Caméra et sous-titres (`camera-et-sous-titres`) · Référentiel : `docs/user-stories.md`.
> Spec : `SPEC-US-033-corriger-les-sous-titres.md` · Plan : `PLAN-SPEC-US-033-corriger-les-sous-titres.md` (dans ce même dossier, une fois écrits).
> Ticket : — (fichiers seuls)

**En tant que** créateur, **je souhaite** corriger le texte des sous-titres dans Wouzz **afin d'**incruster des sous-titres sans faute, sans ouvrir un autre logiciel.

**Priorité** : Essentiel · **Taille** : M · **Dépend de** : US-013

## Règle(s) métier

- Un bouton « Corriger les sous-titres » de la fenêtre de fin ouvre l'éditeur ; les corrections enregistrées remplacent le texte du `.srt`, et la version sous-titrée les reprend. — *décidé par vous*

## Exemple concret

- Après l'enregistrement, Nadia lit « tableau croisé dinamique » dans les sous-titres.
- Elle clique sur « Corriger les sous-titres », corrige « dynamique », enregistre.
- Elle clique sur « Créer une version sous-titrée » : la vidéo montre « tableau croisé dynamique ».

## Critères d'acceptation

1. **Cas nominal** – **Étant donné** une vidéo avec ses sous-titres, **lorsque** le créateur corrige une phrase dans l'éditeur et enregistre, **alors** le `.srt` contient la correction et la version sous-titrée la montre.
2. **Cas limite** – **Étant donné** une phrase vidée de son texte, **lorsque** le créateur enregistre, **alors** cette phrase n'apparaît plus dans les sous-titres.
3. **Cas d'erreur** – **Étant donné** des corrections non enregistrées, **lorsque** le créateur ferme l'éditeur, **alors** Wouzz le prévient avant de les perdre.

## Hors périmètre de cette US

- Changer le moment où une phrase apparaît, couper ou fusionner des phrases.
- Corriger les sous-titres d'une vidéo plus ancienne, hors de sa fenêtre de fin.

## Questions ouvertes

- Lecture de la vidéo à l'endroit de la phrase pendant la correction : à trancher dans la spec.

## Prête (INVEST et Definition of Ready)

- [x] **INVEST** : indépendante, négociable, utile à l'utilisateur, estimable, petite (S ou M), testable
- [x] Critères d'acceptation complets, dont au moins un cas d'erreur ou limite
- [x] Dépendances notées (« Dépend de »)
- [x] Aucune question bloquante
