# Mémoire projet

## Vision

- Nom du projet : Wouzz (dossier `mouzz-windows`)
- Résumé : app Windows 11 tout-en-un, prête en un clic, pour enregistrer des tutoriels soignés (curseur, clics, touches, zoom, annotations, caméra, sous-titres), inspirée de Mouzz Pro (macOS, https://mouzz.dev/fr)
- Public cible : vous d'abord, puis d'autres créateurs de tutoriels et formateurs sous Windows
- Problème principal résolu : Mouzz n'existe pas sous Windows ; on bricole avec OBS et des plugins

## Périmètre de la première version

- Inclus : US-001 à US-007 (anneau, clics, touches, enregistrement MP4 avec effets, micro, fin d'enregistrement, préréglage « Tutoriel ») – détail : `docs/prd.md`
- Exclu : site web, vente, Windows 10, app en anglais, sous-titres multilingues, transcription en ligne

## Règles produit stables

- Une tâche du plan à la fois.
- Toute nouvelle idée passe d'abord par `docs/prd.md`.
- Le comportement attendu est défini par les user stories : le référentiel `docs/user-stories.md` et un fichier par US dans `aidd_docs/tasks/<epic>/`.
- Les mots du métier sont définis dans `glossary.md`.
- 100 % local : aucune donnée du créateur envoyée, transcription comprise. Exceptions, en lecture et en HTTPS : le téléchargement unique du modèle de transcription, annoncé avec sa taille ; celui de l'outil d'export FFmpeg (GitHub), après accord et seulement si le PC n'en a pas d'utilisable ; le numéro de la dernière version publiée, lu sur GitHub à chaque lancement (désactivable) ou à la demande.
- Les fenêtres de contrôle de Wouzz n'apparaissent jamais dans les vidéos ; les effets y sont incrustés pendant l'enregistrement.
- L'affichage des touches ne révèle jamais un mot de passe.

## Outils du projet

- Outil de ticketing : fichiers `aidd_docs/tasks/`

## Décisions importantes

- 2026-12-06 : pas de vente pour l'instant.
- 2026-12-13 : code ouvert, licence MIT, dépôt GitHub public à l'historique réécrit (adresse `noreply`) ; l'ancien dépôt, `wouzz-archive`, reste privé.
- 2026-12-06 : Windows 11 seulement, app et sous-titres en français.
- 2026-12-09 : téléchargement du modèle de transcription autorisé une fois (exception au 100 % local).
- 2026-12-09 : effets coupés au lancement ; raccourcis de Wouzz masqués dans l'affichage des touches.
- 2026-12-22 : Wouzz annonce une nouvelle version avec un lien, sans la télécharger ni l'installer. Pourquoi : installer demanderait une clé de signature à garder et un fichier à publier à chaque version. (US-041)
- 2026-12-19 : fenêtre des Réglages assez haute pour voir tout le menu de gauche sans défilement (remplace « hauts de 600 px, avec défilement » du 2026-12-09). Pourquoi : demande du créateur au test de US-038.
