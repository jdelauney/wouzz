# US-011 – Montrer sa caméra dans une bulle

> Produit par `/pulse:nouveau` le 2026-12-06 · Groupe : Caméra et sous-titres (`camera-et-sous-titres`) · Référentiel : `docs/user-stories.md`.
> Spec : `SPEC-US-011-montrer-sa-camera-dans-une-bulle.md` · Plan : `PLAN-SPEC-US-011-montrer-sa-camera-dans-une-bulle.md` (dans ce même dossier, une fois écrits).
> Ticket : — (fichiers seuls)

**En tant que** créateur, **je souhaite** afficher ma webcam dans une bulle à l'écran **afin de** rendre mon tutoriel plus humain.

**Priorité** : Essentiel · **Taille** : M · **Dépend de** : US-004

## Règle(s) métier

- La bulle caméra apparaît dans la vidéo à l'endroit où le créateur l'a placée. — *proposé par Pulse*

## Exemple concret

- Claire active la bulle caméra : son visage apparaît dans un médaillon rond en bas à droite.
- Elle la glisse en bas à gauche, pour ne pas cacher la barre de défilement d'Excel.
- Dans la vidéo, la bulle est en bas à gauche.

## Critères d'acceptation

1. **Cas nominal** – **Étant donné** une webcam disponible, **lorsque** le créateur active la bulle caméra, **alors** sa webcam s'affiche dans un médaillon à l'écran et dans la vidéo.
2. **Cas alternatif** – **Étant donné** la bulle affichée, **lorsque** le créateur la déplace ou la redimensionne, **alors** elle garde sa nouvelle place et sa taille.
3. **Cas d'erreur** – **Étant donné** aucune webcam ou une webcam utilisée par une autre application, **lorsque** le créateur active la bulle, **alors** un message l'explique.

## Hors périmètre de cette US

- Flou d'arrière-plan, formes de bulle, choix de la caméra (US-016).

## Questions ouvertes

- aucune

## Prête (INVEST et Definition of Ready)

- [x] **INVEST** : indépendante, négociable, utile à l'utilisateur, estimable, petite (S ou M), testable
- [x] Critères d'acceptation complets, dont au moins un cas d'erreur ou limite
- [x] Dépendances notées (« Dépend de »)
- [x] Aucune question bloquante
