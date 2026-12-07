# US-031 – Choisir la forme de la bulle caméra

> Produit par `/pulse:us` le 2026-12-07 · Groupe : Caméra et sous-titres (`camera-et-sous-titres`) · Référentiel : `docs/user-stories.md`.
> Spec : `SPEC-US-031-choisir-la-forme-de-la-bulle.md` · Plan : `PLAN-SPEC-US-031-choisir-la-forme-de-la-bulle.md` (dans ce même dossier, une fois écrits).
> Ticket : — (fichiers seuls)

**En tant que** créateur, **je souhaite** choisir la forme de ma bulle caméra et son ombre **afin d'**accorder la caméra au style de mes tutoriels.

**Priorité** : Essentiel · **Taille** : S · **Dépend de** : US-011, US-016

## Règle(s) métier

- La bulle caméra est ronde, carrée ou rectangulaire, avec ou sans ombre ; ce choix est gardé d'un lancement à l'autre. — *décidé par vous*

## Exemple concret

- Karim enregistre une formation en visioconférence et préfère un cadre rectangulaire.
- Dans Réglages > Bulle caméra, il choisit « Rectangle » et coche « Ombre ».
- La bulle devient un rectangle ombré, à l'écran et dans la vidéo.

## Critères d'acceptation

1. **Cas nominal** – **Étant donné** la bulle affichée, **lorsque** le créateur choisit « Rectangle » avec ombre, **alors** la bulle devient un rectangle ombré, à l'écran et dans la vidéo.
2. **Cas limite** – **Étant donné** une bulle rectangulaire collée au bord de l'écran, **lorsque** l'ombre est active, **alors** la bulle reste entière à l'écran, ombre comprise.
3. **Cas alternatif** – **Étant donné** la forme « Carré » choisie, **lorsque** le créateur relance Wouzz, **alors** la bulle réapparaît carrée.

## Hors périmètre de cette US

- Flou d'arrière-plan (En attente).
- Placer la bulle d'un raccourci (US-032).

## Questions ouvertes

- Proportion du rectangle (16:9, 4:3) : à trancher dans la spec.

## Prête (INVEST et Definition of Ready)

- [x] **INVEST** : indépendante, négociable, utile à l'utilisateur, estimable, petite (S ou M), testable
- [x] Critères d'acceptation complets, dont au moins un cas d'erreur ou limite
- [x] Dépendances notées (« Dépend de »)
- [x] Aucune question bloquante
