# US-032 – Placer la bulle caméra d'un raccourci

> Produit par `/pulse:us` le 2026-12-07 · Groupe : Caméra et sous-titres (`camera-et-sous-titres`) · Référentiel : `docs/user-stories.md`.
> Spec : `SPEC-US-032-placer-la-bulle-d-un-raccourci.md` · Plan : `PLAN-SPEC-US-032-placer-la-bulle-d-un-raccourci.md` (dans ce même dossier, une fois écrits).
> Ticket : — (fichiers seuls)

**En tant que** créateur, **je souhaite** placer ma bulle caméra d'un raccourci dans un coin ou en plein écran **afin de** passer de l'écran à mon visage sans quitter ce que je montre.

**Priorité** : Essentiel · **Taille** : S · **Dépend de** : US-011, US-018

## Règle(s) métier

- Ctrl + Alt + 1 à 4 placent la bulle dans un coin de l'écran ; Ctrl + Alt + 0 met la webcam en plein écran, sur l'écran du créateur comme dans la vidéo ; un des raccourcis de coin ramène la bulle à sa taille dans ce coin. Ces raccourcis sont réglables avec US-018. — *décidé par vous*

## Exemple concret

- Karim termine sa démonstration et veut conclure face caméra.
- Il presse Ctrl + Alt + 0 : sa webcam occupe tout l'écran, et la vidéo ne montre plus que lui.
- Il presse Ctrl + Alt + 3 : la bulle revient à sa taille, dans le coin correspondant.

## Critères d'acceptation

1. **Cas nominal** – **Étant donné** la bulle affichée, **lorsque** le créateur presse un raccourci de coin, **alors** la bulle se place dans ce coin de l'écran où elle se trouve.
2. **Cas alternatif** – **Étant donné** un enregistrement en cours, **lorsque** le créateur presse Ctrl + Alt + 0, **alors** la webcam couvre tout l'écran et la vidéo ne montre qu'elle ; un raccourci de coin la ramène en bulle.
3. **Cas d'erreur** – **Étant donné** la bulle masquée, **lorsque** le créateur presse un de ces raccourcis, **alors** rien ne se passe.

## Hors périmètre de cette US

- Animation entre deux places.
- Plein écran visible seulement dans la vidéo.

## Questions ouvertes

- Numérotation des coins (1 à 4) et sort de Ctrl + Alt + 0 pressé en plein écran : à trancher dans la spec.

## Prête (INVEST et Definition of Ready)

- [x] **INVEST** : indépendante, négociable, utile à l'utilisateur, estimable, petite (S ou M), testable
- [x] Critères d'acceptation complets, dont au moins un cas d'erreur ou limite
- [x] Dépendances notées (« Dépend de »)
- [x] Aucune question bloquante
