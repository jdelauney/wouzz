# US-018 – Personnaliser les raccourcis

> Produit par `/pulse:nouveau` le 2026-12-06 · Groupe : Régler et mémoriser (`regler-et-memoriser`) · Référentiel : `docs/user-stories.md`.
> Spec : `SPEC-US-018-personnaliser-les-raccourcis.md` · Plan : `PLAN-SPEC-US-018-personnaliser-les-raccourcis.md` (dans ce même dossier, une fois écrits).
> Ticket : — (fichiers seuls)

**En tant que** créateur, **je souhaite** choisir mes propres raccourcis **afin d'**éviter les conflits avec les logiciels que je montre.

**Priorité** : Essentiel · **Taille** : S · **Dépend de** : US-016

## Règle(s) métier

- Un raccourci ne peut être attribué qu'à une seule action de Wouzz, et fonctionne quelle que soit l'application au premier plan. — *proposé par Pulse*

## Exemple concret

- Le raccourci du zoom entre en conflit avec un raccourci de Photoshop que Karim veut montrer.
- Dans Réglages > Raccourcis, il clique sur le zoom et presse Ctrl + Alt + Z.
- Le zoom répond désormais à Ctrl + Alt + Z, même quand Photoshop est au premier plan.

## Critères d'acceptation

1. **Cas nominal** – **Étant donné** la liste des raccourcis, **lorsque** le créateur attribue Ctrl + Alt + Z au zoom, **alors** ce raccourci déclenche le zoom dans toute application.
2. **Cas d'erreur** – **Étant donné** un raccourci déjà pris par une autre action de Wouzz ou réservé par Windows, **lorsque** le créateur l'attribue, **alors** un message l'explique et l'ancien raccourci est conservé.
3. **Cas alternatif** – **Étant donné** un raccourci personnalisé, **lorsque** le créateur clique sur « Rétablir », **alors** le raccourci d'origine revient.

## Hors périmètre de cette US

- Raccourcis par préréglage.

## Questions ouvertes

- aucune

## Prête (INVEST et Definition of Ready)

- [x] **INVEST** : indépendante, négociable, utile à l'utilisateur, estimable, petite (S ou M), testable
- [x] Critères d'acceptation complets, dont au moins un cas d'erreur ou limite
- [x] Dépendances notées (« Dépend de »)
- [x] Aucune question bloquante
