# US-039 – Exporter la vidéo selon un profil

> Produit par `/pulse:spec` le 2026-12-22 · Groupe : Enregistrer une vidéo (`enregistrer-une-video`) · Référentiel : `docs/user-stories.md`.
> Spec : `SPEC-US-039-exporter-la-video-selon-un-profil.md` · Plan : `PLAN-SPEC-US-039-exporter-la-video-selon-un-profil.md` (dans ce même dossier, une fois écrits).
> Ticket : — (fichiers seuls)

**En tant que** créateur, **je souhaite** exporter ma vidéo selon un profil fourni **afin d'**obtenir un fichier adapté à sa destination, sans régler de paramètres techniques.

**Priorité** : Essentiel · **Taille** : M · **Dépend de** : US-006

## Règle(s) métier

- L'export crée un second fichier ; la vidéo d'origine reste intacte. — *proposé par Pulse, validé par vous*

## Exemple concret

- Claire termine l'enregistrement de « TCD – épisode 1 ».
- Dans la fenêtre de fin, elle clique sur « Exporter… » et choisit le profil « YouTube ».
- « TCD – épisode 1 (YouTube).mp4 » apparaît à côté de l'original.

## Critères d'acceptation

1. **Cas nominal** – **Étant donné** une vidéo dans la fenêtre de fin, **lorsque** le créateur l'exporte avec « YouTube », **alors** un second MP4 apparaît à côté de l'original, resté intact.
2. **Outil d'export absent** – **Étant donné** un PC sans outil d'export utilisable, **lorsque** le créateur lance son premier export, **alors** Wouzz annonce le téléchargement et sa taille, et attend son accord ; un outil utilisable déjà installé est repris sans téléchargement.
3. **Échec ou annulation** – **Étant donné** un export en cours, **lorsqu'**il échoue ou que le créateur l'annule, **alors** aucun fichier à moitié écrit ne reste et l'original est intact.

## Hors périmètre de cette US

- Les profils personnels (US-040).
- La qualité de la capture elle-même (US-024).
- L'envoi de la vidéo vers YouTube ou un autre service.

## Questions ouvertes

- Liste exacte des profils fournis et vidéos exportables : à trancher dans la spec.

## Prête (INVEST et Definition of Ready)

- [x] **INVEST** : indépendante, négociable, utile à l'utilisateur, estimable, petite (S ou M), testable
- [x] Critères d'acceptation complets, dont au moins un cas d'erreur ou limite
- [x] Dépendances notées (« Dépend de »)
- [x] Aucune question bloquante
