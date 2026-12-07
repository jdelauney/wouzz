# US-017 – Créer ses préréglages

> Produit par `/pulse:nouveau` le 2026-12-06 · Groupe : Régler et mémoriser (`regler-et-memoriser`) · Référentiel : `docs/user-stories.md`.
> Spec : `SPEC-US-017-creer-ses-prereglages.md` · Plan : `PLAN-SPEC-US-017-creer-ses-prereglages.md` (dans ce même dossier, une fois écrits).
> Ticket : — (fichiers seuls)

**En tant que** créateur, **je souhaite** enregistrer mes réglages sous un nom **afin de** passer d'un style de tutoriel à l'autre en un clic.

**Priorité** : Essentiel · **Taille** : S · **Dépend de** : US-016, US-027

## Règle(s) métier

- Un préréglage porte un nom unique ; le préréglage « Tutoriel » ne peut pas être supprimé. — *proposé par Pulse*

## Exemple concret

- Karim enregistre ses réglages actuels sous « Formation en salle » (projecteur et zoom, sans caméra).
- Avant un tutoriel YouTube, il choisit « Tutoriel » dans le panneau de l'icône près de l'horloge.
- Les effets changent aussitôt.

## Critères d'acceptation

1. **Cas nominal** – **Étant donné** des réglages modifiés, **lorsque** le créateur les enregistre sous « Formation en salle », **alors** ce préréglage apparaît dans la liste et dans le panneau de l'icône.
2. **Cas alternatif** – **Étant donné** plusieurs préréglages, **lorsque** le créateur en choisit un dans le panneau de l'icône, **alors** tous ses réglages s'appliquent aussitôt.
3. **Cas d'erreur** – **Étant donné** un nom vide ou déjà pris, **lorsque** le créateur enregistre, **alors** un message l'explique et rien n'est écrasé.

## Hors périmètre de cette US

- Import et export de préréglages ; raccourci par préréglage.

## Questions ouvertes

- aucune

## Prête (INVEST et Definition of Ready)

- [x] **INVEST** : indépendante, négociable, utile à l'utilisateur, estimable, petite (S ou M), testable
- [x] Critères d'acceptation complets, dont au moins un cas d'erreur ou limite
- [x] Dépendances notées (« Dépend de »)
- [x] Aucune question bloquante
