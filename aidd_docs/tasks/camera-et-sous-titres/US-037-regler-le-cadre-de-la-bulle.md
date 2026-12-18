# US-037 – Régler le cadre de la bulle caméra

> Produit par `/pulse:spec` le 2026-12-18 · Groupe : Caméra et sous-titres (`camera-et-sous-titres`) · Référentiel : `docs/user-stories.md`.
> Spec : `SPEC-US-037-regler-le-cadre-de-la-bulle.md` · Plan : `PLAN-SPEC-US-037-regler-le-cadre-de-la-bulle.md` (dans ce même dossier, une fois écrits).
> Ticket : — (fichiers seuls)

**En tant que** créateur, **je souhaite** régler le cadre de ma bulle caméra (contour, arrondi des coins, format) **afin de** lui donner l'allure d'un médaillon soigné, accordé au style de mes tutoriels.

**Priorité** : Essentiel · **Taille** : S · **Dépend de** : US-031

## Règle(s) métier

- Le contour (épaisseur et couleur, ou aucun), l'arrondi des coins et le format (rond, carré, rectangle 16:9, portrait) se règlent dans la rubrique « Bulle caméra » ; ils s'appliquent aussitôt, à l'écran et dans la vidéo, et sont gardés à la relance. — *décidé par vous*

## Exemple concret

- Lina prépare un tutoriel sur un tableur et veut une bulle comme celles des vidéos qu'elle prend pour modèle.
- Dans Réglages > Bulle caméra, elle choisit « Portrait », un contour blanc de 6 px et un arrondi fort.
- Sa bulle devient un médaillon vertical à liseré blanc, à l'écran et dans la vidéo.

## Critères d'acceptation

1. **Cas nominal** – **Étant donné** la bulle affichée, **lorsque** le créateur choisit « Portrait », un contour blanc de 6 px et un arrondi fort, **alors** la bulle change aussitôt, à l'écran et dans la vidéo, sans déformer l'image.
2. **Cas limite** – **Étant donné** une bulle ombrée, **lorsque** le créateur règle le contour sur « Aucun », **alors** la bulle n'a plus de liseré et garde son ombre.
3. **Cas limite** – **Étant donné** une bulle ronde, **lorsque** le créateur règle l'arrondi, **alors** la bulle ne change pas (l'arrondi ne concerne que les formes à coins).
4. **Cas alternatif** – **Étant donné** un cadre réglé, **lorsque** le créateur relance Wouzz, **alors** la bulle réapparaît avec le même cadre ; les préréglages le portent aussi.

## Hors périmètre de cette US

- Taille plus grande et bulle collée au bord (US-038).
- Flou d'arrière-plan (En attente).
- Cadres décoratifs, contour en dégradé.

## Questions ouvertes

- Proportion du portrait (3:4, 4:5 ou 9:16), épaisseur maximale du contour, couleurs proposées : à trancher dans la spec.

## Prête (INVEST et Definition of Ready)

- [x] **INVEST** : indépendante, négociable, utile à l'utilisateur, estimable, petite (S ou M), testable
- [x] Critères d'acceptation complets, dont au moins un cas d'erreur ou limite
- [x] Dépendances notées (« Dépend de »)
- [x] Aucune question bloquante
