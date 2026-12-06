# US-006 – Retrouver la vidéo à la fin

> Produit par `/pulse:nouveau` le 2026-12-06 · Groupe : Enregistrer une vidéo (`enregistrer-une-video`) · Référentiel : `docs/user-stories.md`.
> Spec : `SPEC-US-006-retrouver-la-video-a-la-fin.md` · Plan : `PLAN-SPEC-US-006-retrouver-la-video-a-la-fin.md` (dans ce même dossier, une fois écrits).
> Ticket : — (fichiers seuls)

**En tant que** créateur, **je souhaite** retrouver ma vidéo dès la fin de l'enregistrement **afin de** la vérifier ou la publier tout de suite.

**Priorité** : Indispensable · **Taille** : S · **Dépend de** : US-004

## Règle(s) métier

- Chaque vidéo est rangée dans `Vidéos\Wouzz`, nommée par sa date et son heure, sans jamais écraser une vidéo existante. — *proposé par Pulse, accepté*

## Exemple concret

- Claire arrête son enregistrement.
- Une petite fenêtre affiche « 2026-12-06 14-32.mp4 · 4 min 12 s » avec « Ouvrir », « Afficher dans le dossier » et « Renommer ».
- Elle renomme la vidéo « TCD – épisode 1 » et l'ouvre pour la vérifier.

## Critères d'acceptation

1. **Cas nominal** – **Étant donné** un enregistrement arrêté, **lorsque** la vidéo est prête, **alors** une fenêtre affiche son nom et sa durée, avec « Ouvrir » et « Afficher dans le dossier ».
2. **Cas alternatif** – **Étant donné** la fenêtre de fin, **lorsque** le créateur renomme la vidéo, **alors** le fichier porte le nouveau nom.
3. **Cas d'erreur** – **Étant donné** un nom déjà pris ou contenant des caractères interdits (`/ : * ?`), **lorsque** le créateur valide, **alors** un message l'explique et la vidéo garde son ancien nom.

## Hors périmètre de cette US

- Lecture intégrée, montage, partage en ligne ; choix du dossier (US-016).

## Questions ouvertes

- aucune

## Prête (INVEST et Definition of Ready)

- [x] **INVEST** : indépendante, négociable, utile à l'utilisateur, estimable, petite (S ou M), testable
- [x] Critères d'acceptation complets, dont au moins un cas d'erreur ou limite
- [x] Dépendances notées (« Dépend de »)
- [x] Aucune question bloquante
