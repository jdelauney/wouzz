# US-012 – Générer les sous-titres en français

> Produit par `/pulse:nouveau` le 2026-12-06 · Groupe : Caméra et sous-titres (`camera-et-sous-titres`) · Référentiel : `docs/user-stories.md`.
> Spec : `SPEC-US-012-generer-les-sous-titres.md` · Plan : `PLAN-SPEC-US-012-generer-les-sous-titres.md` (dans ce même dossier, une fois écrits).
> Ticket : — (fichiers seuls)

**En tant que** créateur, **je souhaite** obtenir les sous-titres en français de ma vidéo **afin de** la rendre accessible et de publier un fichier `.srt`.

**Priorité** : Essentiel · **Taille** : M · **Dépend de** : US-005

## Règle(s) métier

- La transcription se fait entièrement sur le PC : aucun son ni texte ne quitte l'ordinateur. — *décidé par vous*

## Exemple concret

- Claire termine un tutoriel de 8 minutes avec « Sous-titres » coché.
- Après l'arrêt, une barre de progression affiche « Transcription… 45 % ».
- Le fichier `TCD – épisode 1.srt` apparaît à côté de la vidéo ; « tableau croisé dynamique » y est correctement écrit.

## Critères d'acceptation

1. **Cas nominal** – **Étant donné** « Sous-titres » coché, **lorsque** l'enregistrement s'arrête, **alors** un fichier `.srt` en français, synchronisé avec la voix, est créé à côté de la vidéo.
2. **Cas d'erreur (confidentialité)** – **Étant donné** le PC sans connexion Internet, **lorsque** la transcription démarre, **alors** elle aboutit normalement.
3. **Cas limite** – **Étant donné** une vidéo sans voix, **lorsque** la transcription se termine, **alors** un message indique qu'aucune parole n'a été détectée et aucun fichier vide n'est créé.

## Hors périmètre de cette US

- Incrustation dans la vidéo (US-013) ; sous-titres en direct (US-026) ; autres langues (En attente) ; correction du texte dans l'outil.

## Questions ouvertes

- Temps de transcription acceptable sur votre PC (hypothèse du brief, à mesurer avant la spec).

## Prête (INVEST et Definition of Ready)

- [x] **INVEST** : indépendante, négociable, utile à l'utilisateur, estimable, petite (S ou M), testable
- [x] Critères d'acceptation complets, dont au moins un cas d'erreur ou limite
- [x] Dépendances notées (« Dépend de »)
- [x] Aucune question bloquante
