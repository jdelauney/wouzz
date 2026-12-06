# US-008 – Assombrir l'écran autour du curseur (projecteur)

> Produit par `/pulse:nouveau` le 2026-12-06 · Groupe : Mettre le curseur en évidence (`curseur-en-evidence`) · Référentiel : `docs/user-stories.md`.
> Spec : `SPEC-US-008-assombrir-l-ecran-autour-du-curseur.md` · Plan : `PLAN-SPEC-US-008-assombrir-l-ecran-autour-du-curseur.md` (dans ce même dossier, une fois écrits).
> Ticket : — (fichiers seuls)

**En tant que** créateur, **je souhaite** assombrir l'écran sauf autour de mon curseur **afin de** concentrer le regard du spectateur sur une zone.

**Priorité** : Essentiel · **Taille** : S · **Dépend de** : US-001

## Règle(s) métier

- Le projecteur s'allume et s'éteint par un raccourci, sans interrompre l'enregistrement. — *proposé par Pulse*

## Exemple concret

- Claire veut montrer le bouton « Actualiser » perdu dans le ruban d'Excel.
- Elle presse le raccourci du projecteur : tout l'écran s'assombrit, sauf un cercle lumineux autour du curseur.
- Elle presse à nouveau le raccourci : l'écran redevient normal.

## Critères d'acceptation

1. **Cas nominal** – **Étant donné** les effets activés, **lorsque** le créateur presse le raccourci du projecteur, **alors** l'écran s'assombrit sauf un cercle autour du curseur, qui suit la souris.
2. **Cas alternatif** – **Étant donné** le projecteur allumé, **lorsque** le créateur presse à nouveau le raccourci, **alors** l'écran redevient normal.
3. **Cas limite** – **Étant donné** le projecteur allumé, **lorsque** le créateur clique dans la zone assombrie, **alors** le clic atteint l'application sous l'effet.

## Hors périmètre de cette US

- Formes barre horizontale et barre verticale (US-016) ; mode Focus (US-020).

## Questions ouvertes

- aucune

## Prête (INVEST et Definition of Ready)

- [x] **INVEST** : indépendante, négociable, utile à l'utilisateur, estimable, petite (S ou M), testable
- [x] Critères d'acceptation complets, dont au moins un cas d'erreur ou limite
- [x] Dépendances notées (« Dépend de »)
- [x] Aucune question bloquante
