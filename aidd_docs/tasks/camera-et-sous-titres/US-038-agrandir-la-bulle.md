# US-038 – Agrandir la bulle caméra

> Produit par `/pulse:spec` le 2026-12-18 · Groupe : Caméra et sous-titres (`camera-et-sous-titres`) · Référentiel : `docs/user-stories.md`.
> Spec : `SPEC-US-038-agrandir-la-bulle.md` · Plan : `PLAN-SPEC-US-038-agrandir-la-bulle.md` (dans ce même dossier, une fois écrits).
> Ticket : — (fichiers seuls)

**En tant que** créateur, **je souhaite** agrandir ma bulle caméra jusqu'à environ un tiers de l'écran, collée au bord si je le veux, **afin de** donner plus de place à mon visage quand je parle face caméra.

**Priorité** : Essentiel · **Taille** : S · **Dépend de** : US-011, US-016

## Règle(s) métier

- La taille de la bulle se règle à la molette ou par une jauge dans la rubrique « Bulle caméra », au-delà des 400 px actuels ; une option colle la bulle au bord de l'écran, sans marge. — *décidé par vous*

## Exemple concret

- Marc termine son tutoriel par une explication face caméra, sa bulle à droite de l'écran.
- Dans Réglages > Bulle caméra, il règle la taille sur 600 px et active « Coller au bord ».
- Sa bulle occupe environ un tiers de l'écran, contre le bord droit, à l'écran et dans la vidéo.

## Critères d'acceptation

1. **Cas nominal** – **Étant donné** la bulle affichée, **lorsque** le créateur règle la jauge sur 600 px, **alors** la bulle mesure 600 px, à l'écran et dans la vidéo.
2. **Cas limite** – **Étant donné** une bulle près d'un bord, **lorsque** le créateur l'agrandit au maximum, **alors** la bulle reste entière à l'écran.
3. **Cas alternatif** – **Étant donné** « Coller au bord » activé, **lorsque** le créateur presse un raccourci de coin, **alors** la bulle se place contre les bords, sans marge.

## Hors périmètre de cette US

- Cadre de la bulle : contour, arrondi, format (US-037).
- Animation entre deux places.

## Questions ouvertes

- Taille maximale exacte ; « coller au bord » par option ou par aimantation au glisser : à trancher dans la spec.

## Prête (INVEST et Definition of Ready)

- [x] **INVEST** : indépendante, négociable, utile à l'utilisateur, estimable, petite (S ou M), testable
- [x] Critères d'acceptation complets, dont au moins un cas d'erreur ou limite
- [x] Dépendances notées (« Dépend de »)
- [x] Aucune question bloquante
