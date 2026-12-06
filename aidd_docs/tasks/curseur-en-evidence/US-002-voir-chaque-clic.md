# US-002 – Voir chaque clic

> Produit par `/pulse:nouveau` le 2026-12-06 · Groupe : Mettre le curseur en évidence (`curseur-en-evidence`) · Référentiel : `docs/user-stories.md`.
> Spec : `SPEC-US-002-voir-chaque-clic.md` · Plan : `PLAN-SPEC-US-002-voir-chaque-clic.md` (dans ce même dossier, une fois écrits).
> Ticket : — (fichiers seuls)

**En tant que** créateur, **je souhaite** qu'un effet marque chacun de mes clics **afin que** le spectateur voie où et comment je clique.

**Priorité** : Indispensable · **Taille** : S · **Dépend de** : US-001

## Règle(s) métier

- Le clic gauche et le clic droit ont deux effets distincts, brefs, à l'endroit exact du clic. — *proposé par Pulse*

## Exemple concret

- Claire fait un clic droit sur une cellule pour ouvrir le menu « Format de cellule ».
- Une onde d'une autre couleur que celle du clic gauche apparaît sous le curseur, puis s'efface.
- Le spectateur comprend qu'il s'agit d'un clic droit.

## Critères d'acceptation

1. **Cas nominal** – **Étant donné** les effets activés, **lorsque** le créateur fait un clic gauche, **alors** une onde apparaît à l'endroit du clic et disparaît en moins d'une seconde.
2. **Cas alternatif** – **Étant donné** les effets activés, **lorsque** le créateur fait un clic droit, **alors** l'effet affiché se distingue de celui du clic gauche.
3. **Cas limite** – **Étant donné** des clics très rapides (double-clic), **lorsque** le créateur double-clique, **alors** chaque clic a son effet et le double-clic fonctionne normalement dans l'application visée.

## Hors périmètre de cette US

- Sons de clic (US-022) ; choix des styles d'effet (US-016).

## Questions ouvertes

- aucune

## Prête (INVEST et Definition of Ready)

- [x] **INVEST** : indépendante, négociable, utile à l'utilisateur, estimable, petite (S ou M), testable
- [x] Critères d'acceptation complets, dont au moins un cas d'erreur ou limite
- [x] Dépendances notées (« Dépend de »)
- [x] Aucune question bloquante
