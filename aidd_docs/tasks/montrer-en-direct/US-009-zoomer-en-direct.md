# US-009 – Zoomer en direct

> Produit par `/pulse:nouveau` le 2026-12-06 · Groupe : Montrer en direct (`montrer-en-direct`) · Référentiel : `docs/user-stories.md`.
> Spec : `SPEC-US-009-zoomer-en-direct.md` · Plan : `PLAN-SPEC-US-009-zoomer-en-direct.md` (dans ce même dossier, une fois écrits).
> Ticket : — (fichiers seuls)

**En tant que** créateur, **je souhaite** grossir l'écran autour de mon curseur **afin de** montrer un petit détail lisiblement.

**Priorité** : Essentiel · **Taille** : M · **Dépend de** : US-001

## Règle(s) métier

- Le zoom suit le curseur et s'enregistre dans la vidéo tel que le créateur le voit. — *proposé par Pulse*
- Pendant le zoom, un clic ramène d'abord l'écran à la normale ; il n'atteint pas l'application. — *décidé par vous le 2026-12-07 (Q1 : Windows n'envoie un clic à l'élément grossi qu'à une application signée `uiAccess`)*

## Exemple concret

- Karim montre une petite case à cocher dans les options de Word.
- Il presse le raccourci du zoom : l'écran grossit deux fois autour du curseur, puis suit ses déplacements.
- Il presse à nouveau le raccourci : l'écran revient à la normale, en douceur.

## Critères d'acceptation

1. **Cas nominal** – **Étant donné** les effets activés, **lorsque** le créateur presse le raccourci du zoom, **alors** l'écran grossit autour du curseur et suit ses déplacements.
2. **Cas alternatif** – **Étant donné** le zoom actif, **lorsque** le créateur utilise la molette avec le raccourci, **alors** le grossissement augmente ou diminue, entre 1,5 et 4 fois.
3. **Cas limite** – **Étant donné** le zoom actif pendant un enregistrement, **lorsque** le créateur regarde la vidéo, **alors** le zoom y apparaît comme à l'écran.

## Hors périmètre de cette US

- Zoom automatique au clic (US-025) ; loupe (US-019).

## Questions ouvertes

- aucune

## Prête (INVEST et Definition of Ready)

- [x] **INVEST** : indépendante, négociable, utile à l'utilisateur, estimable, petite (S ou M), testable
- [x] Critères d'acceptation complets, dont au moins un cas d'erreur ou limite
- [x] Dépendances notées (« Dépend de »)
- [x] Aucune question bloquante
