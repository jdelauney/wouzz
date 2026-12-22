# US-040 – Enregistrer ses profils d'export

> Produit par `/pulse:spec` le 2026-12-22 · Groupe : Enregistrer une vidéo (`enregistrer-une-video`) · Référentiel : `docs/user-stories.md`.
> Spec : `SPEC-US-040-enregistrer-ses-profils-d-export.md` · Plan : `PLAN-SPEC-US-040-enregistrer-ses-profils-d-export.md` (dans ce même dossier, une fois écrits).
> Ticket : — (fichiers seuls)

**En tant que** créateur, **je souhaite** enregistrer mes propres profils d'export **afin de** retrouver mes réglages sans les refaire.

**Priorité** : Essentiel · **Taille** : M · **Dépend de** : US-039

## Règle(s) métier

- Un profil d'export porte un nom unique ; les profils fournis ne se modifient pas et ne se suppriment pas. — *proposé par Pulse, validé par vous*
- Le profil « Taille maximale » tient sous la limite de poids choisie par le créateur. — *décidé par vous*

## Exemple concret

- Karim part du profil « YouTube » et réduit la définition à 720p.
- Il enregistre ces réglages sous « Formation interne ».
- À l'export suivant, « Formation interne » est proposé avec les profils fournis.

## Critères d'acceptation

1. **Cas nominal** – **Étant donné** des réglages d'export choisis, **lorsque** le créateur les enregistre sous « Formation interne », **alors** ce profil est proposé à l'export suivant.
2. **Nom refusé** – **Étant donné** un profil existant, **lorsque** le créateur reprend son nom ou laisse le champ vide, **alors** un message l'explique et rien n'est écrasé.
3. **Profil fourni** – **Étant donné** le profil « YouTube », **lorsque** le créateur veut le supprimer, **alors** rien ne le permet.
4. **Taille maximale** – **Étant donné** le profil « Taille maximale » et une limite de 25 Mo, **lorsque** le créateur exporte sa vidéo, **alors** le fichier pèse 25 Mo au plus, ou un message explique que la limite est trop basse pour cette vidéo.

## Hors périmètre de cette US

- L'import et le partage de profils.

## Questions ouvertes

- Réglages proposés dans un profil et leurs limites : à trancher dans la spec.

## Prête (INVEST et Definition of Ready)

- [x] **INVEST** : indépendante, négociable, utile à l'utilisateur, estimable, petite (S ou M), testable
- [x] Critères d'acceptation complets, dont au moins un cas d'erreur ou limite
- [x] Dépendances notées (« Dépend de »)
- [x] Aucune question bloquante
