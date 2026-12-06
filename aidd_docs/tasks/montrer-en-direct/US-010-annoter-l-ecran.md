# US-010 – Annoter l'écran

> Produit par `/pulse:nouveau` le 2026-12-06 · Groupe : Montrer en direct (`montrer-en-direct`) · Référentiel : `docs/user-stories.md`.
> Spec : `SPEC-US-010-annoter-l-ecran.md` · Plan : `PLAN-SPEC-US-010-annoter-l-ecran.md` (dans ce même dossier, une fois écrits).
> Ticket : — (fichiers seuls)

**En tant que** créateur, **je souhaite** dessiner directement sur l'écran **afin d'**entourer ou souligner ce dont je parle.

**Priorité** : Essentiel · **Taille** : M · **Dépend de** : US-001

## Règle(s) métier

- Tant que le créateur maintient le raccourci d'annotation, la souris dessine au lieu de cliquer ; en le relâchant, la souris redevient normale. — *proposé par Pulse (comme la touche Fn de Mouzz)*

## Exemple concret

- Claire veut entourer le total d'une colonne.
- Elle maintient le raccourci d'annotation et trace un cercle rouge autour de la cellule.
- Elle relâche, explique, puis presse Échap : le cercle disparaît.

## Critères d'acceptation

1. **Cas nominal** – **Étant donné** le raccourci d'annotation maintenu, **lorsque** le créateur trace à la souris, **alors** un trait apparaît à l'écran et dans la vidéo.
2. **Cas alternatif** – **Étant donné** des annotations à l'écran, **lorsque** le créateur presse Échap, **alors** elles disparaissent toutes.
3. **Cas limite** – **Étant donné** le raccourci relâché, **lorsque** le créateur clique, **alors** le clic atteint l'application et ne dessine rien.

## Hors périmètre de cette US

- Surligneur, texte et repères numérotés (Optionnel, à créer) ; choix de la couleur (US-016).

## Questions ouvertes

- aucune

## Prête (INVEST et Definition of Ready)

- [x] **INVEST** : indépendante, négociable, utile à l'utilisateur, estimable, petite (S ou M), testable
- [x] Critères d'acceptation complets, dont au moins un cas d'erreur ou limite
- [x] Dépendances notées (« Dépend de »)
- [x] Aucune question bloquante
