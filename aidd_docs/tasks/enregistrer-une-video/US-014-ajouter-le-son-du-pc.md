# US-014 – Ajouter le son du PC

> Produit par `/pulse:nouveau` le 2026-12-06 · Groupe : Enregistrer une vidéo (`enregistrer-une-video`) · Référentiel : `docs/user-stories.md`.
> Spec : `SPEC-US-014-ajouter-le-son-du-pc.md` · Plan : `PLAN-SPEC-US-014-ajouter-le-son-du-pc.md` (dans ce même dossier, une fois écrits).
> Ticket : — (fichiers seuls)

**En tant que** créateur, **je souhaite** enregistrer aussi le son de mon PC **afin de** montrer une vidéo, une alerte ou un son d'application dans mon tutoriel.

**Priorité** : Essentiel · **Taille** : S · **Dépend de** : US-005

## Règle(s) métier

- Le son du PC est désactivé par défaut et s'active d'une case à cocher ; il se mélange à la voix sans la couvrir. — *proposé par Pulse*

## Exemple concret

- Karim Benali, formateur bureautique, montre comment régler une alerte sonore dans Outlook.
- Il coche « Son du PC » puis démarre l'enregistrement.
- Dans la vidéo, on entend sa voix et la sonnerie de l'alerte.

## Critères d'acceptation

1. **Cas nominal** – **Étant donné** « Son du PC » coché, **lorsque** un son est joué pendant l'enregistrement, **alors** il s'entend dans la vidéo avec la voix.
2. **Cas alternatif** – **Étant donné** « Son du PC » décoché, **lorsque** un son est joué, **alors** il ne s'entend pas dans la vidéo.
3. **Cas limite** – **Étant donné** aucun son joué pendant tout l'enregistrement, **lorsque** le créateur arrête, **alors** la vidéo est valide et la voix intacte.

## Hors périmètre de cette US

- Réglage du volume de chaque source ; choix d'une seule application.

## Questions ouvertes

- aucune

## Prête (INVEST et Definition of Ready)

- [x] **INVEST** : indépendante, négociable, utile à l'utilisateur, estimable, petite (S ou M), testable
- [x] Critères d'acceptation complets, dont au moins un cas d'erreur ou limite
- [x] Dépendances notées (« Dépend de »)
- [x] Aucune question bloquante
