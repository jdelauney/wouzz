# US-034 – Choisir le style des sous-titres

> Produit par `/pulse:spirc` (étape us) le 2026-12-11 · Groupe : Caméra et sous-titres (`camera-et-sous-titres`) · Référentiel : `docs/user-stories.md`.
> Spec : `SPEC-US-034-choisir-le-style-des-sous-titres.md` · Plan : `PLAN-SPEC-US-034-choisir-le-style-des-sous-titres.md` (dans ce même dossier, une fois écrits).
> Ticket : — (fichiers seuls)

**En tant que** créateur, **je souhaite** choisir la police, la taille, la couleur du texte, la couleur et l'opacité du fond des sous-titres incrustés **afin de** les accorder à l'identité de mes tutoriels et de les garder lisibles sur mes écrans.

**Priorité** : Essentiel · **Taille** : M · **Dépend de** : US-013, US-016

## Règle(s) métier

- Les sous-titres incrustés suivent le style choisi dans les Réglages ; sans choix, ils gardent le style d'origine (Segoe UI, taille moyenne, texte blanc sur fond noir à 70 %). — *décidé par vous (le style) · proposé par Pulse (les valeurs d'origine, reprises de US-013)*

## Exemple concret

- Camille prépare un tutoriel « Créer une facture dans Atelier Compta » ; ses vidéos utilisent du jaune.
- Dans Réglages > Sous-titres, elle choisit Georgia, taille Grande, texte Jaune, fond Bleu à 50 %.
- La vidéo sous-titrée suivante montre des répliques jaunes en Georgia, plus grandes, sur un bandeau bleu à moitié transparent.

## Critères d'acceptation

1. **Cas nominal** – **Étant donné** le style d'origine, **lorsque** le créateur choisit Georgia, Grande, texte Jaune, fond Bleu à 50 % dans Réglages > Sous-titres, **alors** l'aperçu de la rubrique change aussitôt et la prochaine vidéo sous-titrée montre ce style.
2. **Cas alternatif** – **Étant donné** un fond réglé à 0 %, **lorsque** une vidéo est sous-titrée, **alors** le texte s'affiche sans bandeau visible.
3. **Mémorisé** – **Étant donné** un style choisi, **lorsque** le créateur quitte puis relance Wouzz, **alors** Réglages > Sous-titres montre le même style.
4. **Cas limite** – **Étant donné** un fichier de réglages dont le style des sous-titres est abîmé (opacité 250 %, police inconnue), **lorsque** Wouzz démarre, **alors** seul le style des sous-titres revient au style d'origine, et les autres réglages restent intacts.

## Hors périmètre de cette US

- Les styles d'apparition (karaoké, mot par mot, fondu) : « En attente » du PRD.
- Le style dans l'éditeur de sous-titres (US-033) et dans le fichier `.srt` (texte seul).
- Les sous-titres en direct (US-026).
- Le style dans les préréglages (US-017) : le style des sous-titres est un réglage à part.

## Questions ouvertes

- aucune

## Prête (INVEST et Definition of Ready)

- [x] **INVEST** : indépendante, négociable, utile à l'utilisateur, estimable, petite (S ou M), testable
- [x] Critères d'acceptation complets, dont au moins un cas d'erreur ou limite
- [x] Dépendances notées (« Dépend de »)
- [x] Aucune question bloquante
