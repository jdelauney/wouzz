# US-013 – Incruster les sous-titres dans la vidéo

> Produit par `/pulse:nouveau` le 2026-12-06 · Groupe : Caméra et sous-titres (`camera-et-sous-titres`) · Référentiel : `docs/user-stories.md`.
> Spec : `SPEC-US-013-incruster-les-sous-titres.md` · Plan : `PLAN-SPEC-US-013-incruster-les-sous-titres.md` (dans ce même dossier, une fois écrits).
> Ticket : — (fichiers seuls)

**En tant que** créateur, **je souhaite** une version de ma vidéo avec les sous-titres incrustés **afin de** la publier là où l'on ne peut pas joindre de fichier `.srt`.

**Priorité** : Essentiel · **Taille** : S · **Dépend de** : US-012

## Règle(s) métier

- La vidéo d'origine est toujours conservée ; la version sous-titrée est un second fichier. — *proposé par Pulse*

## Exemple concret

- Claire veut publier son tutoriel sur un réseau social qui n'accepte pas les `.srt`.
- Dans la fenêtre de fin, elle clique sur « Créer une version sous-titrée ».
- Le fichier `TCD – épisode 1 (sous-titres).mp4` apparaît, texte lisible en bas de l'image.

## Critères d'acceptation

1. **Cas nominal** – **Étant donné** une vidéo et son `.srt`, **lorsque** le créateur demande une version sous-titrée, **alors** un second MP4 est créé avec les sous-titres visibles et synchronisés.
2. **Cas limite** – **Étant donné** la bulle caméra en bas de l'image, **lorsque** les sous-titres sont incrustés, **alors** ils restent lisibles et ne sont pas cachés par la bulle.
3. **Cas d'erreur** – **Étant donné** aucun `.srt` pour la vidéo, **lorsque** le créateur demande une version sous-titrée, **alors** l'outil propose d'abord de générer les sous-titres.

## Hors périmètre de cette US

- Styles animés des sous-titres (Optionnel, à créer) ; modification du texte.

## Questions ouvertes

- aucune

## Prête (INVEST et Definition of Ready)

- [x] **INVEST** : indépendante, négociable, utile à l'utilisateur, estimable, petite (S ou M), testable
- [x] Critères d'acceptation complets, dont au moins un cas d'erreur ou limite
- [x] Dépendances notées (« Dépend de »)
- [x] Aucune question bloquante
