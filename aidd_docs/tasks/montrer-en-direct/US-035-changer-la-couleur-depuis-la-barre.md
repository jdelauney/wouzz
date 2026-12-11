# US-035 – Changer la couleur des annotations depuis la barre d'enregistrement

> Produit par `/pulse:spirc` (étape us) le 2026-12-11 · Groupe : Montrer en direct (`montrer-en-direct`) · Référentiel : `docs/user-stories.md`.
> Spec : `SPEC-US-035-changer-la-couleur-depuis-la-barre.md` · Plan : `PLAN-SPEC-US-035-changer-la-couleur-depuis-la-barre.md` (dans ce même dossier, une fois écrits).
> Ticket : — (fichiers seuls)

**En tant que** créateur, **je souhaite** voir et changer la couleur des annotations depuis la barre d'enregistrement **afin de** varier mes tracés pendant le tutoriel sans arrêter l'enregistrement.

**Priorité** : Essentiel · **Taille** : S · **Dépend de** : US-010, US-016

## Règle(s) métier

- La couleur choisie dans la barre devient la couleur des annotations à venir ; les annotations déjà dessinées gardent la leur. — *décidé par vous (le bouton et la liste) · proposé par Pulse (le reste)*

## Exemple concret

- Léo enregistre « Paramétrer une imprimante réseau ». Ses annotations sont rouges.
- Il ouvre la liste depuis la pastille rouge de la barre et choisit Bleu.
- La pastille devient bleue ; le cadre qu'il trace ensuite est bleu, la flèche rouge tracée avant reste rouge.

## Critères d'acceptation

1. **Cas nominal** – **Étant donné** un enregistrement en cours avec des annotations rouges, **lorsque** le créateur choisit Bleu dans la liste de la pastille, **alors** la pastille devient bleue et l'annotation suivante est bleue.
2. **Cas limite** – **Étant donné** une flèche rouge déjà à l'écran, **lorsque** le créateur passe au Bleu, **alors** la flèche reste rouge.
3. **Cas d'abandon** – **Étant donné** la liste ouverte, **lorsque** le créateur appuie sur Échap ou clique hors de la liste, **alors** elle se ferme et la couleur ne change pas.
4. **Mémorisé** – **Étant donné** Bleu choisi depuis la barre, **lorsque** l'enregistrement s'arrête et que le créateur ouvre Réglages > Annotations, **alors** la couleur Bleu y est sélectionnée.

## Hors périmètre de cette US

- L'épaisseur et la forme des annotations depuis la barre (restent dans les Réglages et au raccourci, US-030).
- Une couleur libre hors de la palette.

## Questions ouvertes

- aucune

## Prête (INVEST et Definition of Ready)

- [x] **INVEST** : indépendante, négociable, utile à l'utilisateur, estimable, petite (S ou M), testable
- [x] Critères d'acceptation complets, dont au moins un cas d'erreur ou limite
- [x] Dépendances notées (« Dépend de »)
- [x] Aucune question bloquante
