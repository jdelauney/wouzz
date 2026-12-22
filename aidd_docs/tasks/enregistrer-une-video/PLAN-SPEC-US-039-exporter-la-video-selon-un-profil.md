# Plan – Wouzz – US-039 Exporter la vidéo selon un profil

> Produit par `/pulse:plan` (dans `/pulse:spirc`) le 2026-12-22 à partir de `SPEC-US-039-exporter-la-video-selon-un-profil.md` (même dossier, verrouillée) et de `docs/technical.md`.
> La spec dit **ce que** l'utilisateur obtient ; ce plan décide **comment** le construire (« Conception technique »), puis le découpe en tâches.
> Un plan par spec, donc par user story. Numéros de tâche uniques dans tout le projet : ce plan reprend après le plus grand `Tn` des autres plans de `aidd_docs/tasks/`.
> Statuts : `[ ]` à faire · `[~]` en cours · `[x]` terminé : c'est le tableau de suivi des tâches.
> Une tâche qui attend une décision de la personne porte la sous-ligne facultative `En pause : Q<n> (votre décision)`.
> Chaque tâche est petite (une seule chose visible à tester) et livre de la valeur (découpage vertical).

## Vue d'ensemble

- **US** : US-039 – Exporter la vidéo selon un profil · **Groupe** : Enregistrer une vidéo · **Priorité** : Essentiel
- **Tâches** : 4 (T97 à T100)
- **S'appuie sur** : US-006 (fenêtre de fin), US-012 (téléchargement du modèle), US-013 (version sous-titrée) : terminées
- **Statut** : validé le 2026-12-22
- **Envoi** : branche principale
- **En parallèle avec** : aucune (US-040 dépend de celle-ci)

## Ordre des tâches

```mermaid
flowchart LR
    T97[T97 – Exporter en « YouTube »] --> T98[T98 – Choisir le profil et la vidéo] --> T99[T99 – Télécharger ffmpeg] --> T100[T100 – Poids, fermeture, échecs]
```

## Avant de commencer

- Rien à installer : `ffmpeg` 7.1 (Scoop, avec `libx264`) est déjà sur le PC de développement.
- T99 télécharge une fois l'archive officielle (119 467 219 octets) pour contrôler son contenu réel : accord donné avec la validation de ce plan.

## Conception technique

> D'après « Pile retenue », « Organisation des fichiers » et « Données et contrôle d'accès » de `docs/technical.md` : y renvoyer plutôt que les recopier.

### Pile et services

| Élément | Choix | Pourquoi (en une phrase) |
|---|---|---|
| Pile | Rust + Tauri 2 (cœur), React + Tailwind (fenêtres de contrôle) | Celle du projet. |
| Encodage de l'export | `ffmpeg` avec `libx264`, lancé comme programme séparé | Décidé le 2026-12-22 ; aucun code GPL n'entre dans Wouzz, qui reste sous licence MIT. |
| Archive téléchargée | `ffmpeg-9.1-essentials_build.zip` (gyan.dev, dépôt GitHub `GyanD/codexffmpeg`, version 9.1), 119 467 219 octets, SHA-256 `b9bbbb3acece000cbeec994f856649354e52c773807841e78908374b24d658fd` | Version figée ; empreinte identique dans l'API GitHub et le fichier de l'éditeur. BtbN écarté : ses versions sont purgées. |
| Téléchargement | WinHTTP et SHA-256 de Windows, comme le modèle de US-012 | Déjà en place, aucune bibliothèque ajoutée. |
| Extraction du zip | `tar.exe` de Windows 11, par son chemin système complet | Lit les zip et évite d'ajouter une bibliothèque. |
| Données | `settings.json` pour le dernier profil ; `ffmpeg.exe` et sa licence dans `%LOCALAPPDATA%\Wouzz\ffmpeg\` | À côté de `models`, jamais effacé par l'installeur. |

### Écrans

| Écran de la spec | Adresse | Public ou réservé | Référencement (écran public) |
|---|---|---|---|
| La fenêtre de fin | fenêtres `finish-*`, existantes | fenêtre de contrôle (protégée de la capture) | sans objet |
| Le choix du profil | nouvelle fenêtre `export-choice` | fenêtre de contrôle (protégée de la capture) | sans objet |
| Le téléchargement de l'outil d'export | même fenêtre `export-choice`, étape suivante | fenêtre de contrôle (protégée de la capture) | sans objet |

Présentation (spec) : « liste simple, une ligne par profil », sans maquette. Motifs : boutons d'option (5 profils), fenêtre modale courte, attente avec texte.

Maquette : aucune · Design : `docs/design.md`

### Données

#### Profil d'export fourni

**Stocké** : dans le code (valeurs fixes). Réglages de départ, à confirmer sur de vrais enregistrements :

| Profil | Image | Son |
|---|---|---|
| YouTube | définition gardée, `crf 18`, plafond 12 Mbit/s, High, 4:2:0, 30 i/s, `-g 15 -bf 2` | AAC 384 kbit/s, 48 kHz |
| Léger | définition gardée, `crf 28`, préréglage `slow` | recopié |
| Archive | définition gardée, `crf 16`, préréglage `slow` | recopié |
| Formation en ligne | 720p au plus, `crf 24` | recopié |
| Réseaux sociaux | 1080p au plus, `crf 21`, plafond 8 Mbit/s | recopié |

Tous : `yuv420p`, dimensions paires, jamais d'agrandissement, `+faststart`. Le son est déjà en AAC : le recopier évite une seconde perte. Écran en portrait : les bornes de largeur et de hauteur s'inversent.

#### Dernier profil utilisé

**Stocké** : `settings.json`, champ facultatif `last_export_profile` ; absent ou inconnu → « YouTube ».

#### Outil d'export

**Stocké** : chemin recherché à chaque export, jamais gardé : `PATH` d'abord (chemins absolus seulement), puis `%LOCALAPPDATA%\Wouzz\ffmpeg\ffmpeg.exe`. Utilisable = `-encoders` cite exactement `libx264` et `aac`, en moins de 10 s.

**Contrôle d'accès vérifié** : sans objet (données sur le PC du créateur).

### Où chaque règle est vérifiée

| Règle de la spec | Où (base / serveur ; navigateur en plus) |
|---|---|
| L'original reste intact | cœur Rust : ouvert en lecture par `ffmpeg`, sortie toujours dans un autre fichier ; test par empreinte avant et après |
| Aucun fichier écrasé ; numéro ajouté (« (YouTube) 2 ») | cœur Rust : nom libre, puis `move_without_replacing` |
| Rien ne reste après une annulation ou un échec | cœur Rust : fichier caché `.<nom>.part`, effacé ; restes nettoyés au lancement |
| Outil installé repris seulement s'il est utilisable | cœur Rust (`ffmpeg_locator`) |
| Téléchargement seulement après accord ; fichier non conforme effacé sans être lancé | cœur Rust : taille et SHA-256 contrôlés avant toute extraction |
| Originale ou sous-titrée ; choix visible si les deux existent | cœur Rust (la page envoie un choix, jamais un chemin) ; page pour l'affichage |
| Fermeture confirmée pendant un export | cœur Rust (demande de fermeture retenue, Alt + F4 compris) ; page pour la question |

### Sécurité

- **Secrets** : aucun
- **Formulaires** : aucun champ libre ; le profil et la vidéo sont des choix fermés, refusés sinon
- **Checklist** : S5 (choix fermés, arguments passés un à un, jamais par un interpréteur de commandes), S8 (version, taille et empreinte figées), S11 (messages sans chemin ni sortie de `ffmpeg`) ; autres points non concernés
- **Recherche dans le PATH** : dossiers relatifs et dossier courant ignorés, pour ne pas lancer un `ffmpeg.exe` posé à côté d'une vidéo

### Arbitrages

- **Ce que ce changement peut casser** : la fenêtre de fin, la version sous-titrée et le téléchargement du modèle. Les tests existants (`subtitled_video*`, `model_download`, `video_finish`, tests React de `finish`) s'en assurent.
- **Autre façon envisagée** : l'encodeur de Windows déjà en place ; écarté, il offre moins de contrôle sur la qualité et le poids.

### Fichiers

Organisation générale : voir « Organisation des fichiers » dans `docs/technical.md`.

| Fichier | À créer / à modifier | Rôle |
|---|---|---|
| `src-tauri/src/features/export/domain/export_profile.rs` | à créer | les cinq profils et leurs réglages |
| `src-tauri/src/features/export/domain/export_name.rs` | à créer | nom du fichier exporté et numéro |
| `src-tauri/src/features/export/domain/ffmpeg_arguments.rs` | à créer | arguments d'un export, lecture de l'avancement |
| `src-tauri/src/features/export/infrastructure/ffmpeg_locator.rs` | à créer | recherche et contrôle de l'outil |
| `src-tauri/src/features/export/infrastructure/ffmpeg_process.rs` | à créer | lancement sans console, avancement, arrêt complet |
| `src-tauri/src/features/export/infrastructure/export_video.rs` | à créer | export vers `.part`, publication, nettoyage |
| `src-tauri/src/features/export/infrastructure/ffmpeg_download.rs` | à créer | téléchargement, contrôle, extraction |
| `src-tauri/src/features/export/infrastructure/export_window.rs`, `export_commands.rs`, `src-tauri/src/features/export/mod.rs` | à créer | fenêtre du choix, commandes Tauri |
| `src-tauri/src/features/captions/infrastructure/model_download.rs`, `winhttp_source.rs` | à modifier | partager le téléchargement contrôlé |
| `src-tauri/src/features/recording/infrastructure/finish_window.rs` | à modifier | fermeture pendant un export |
| `src-tauri/src/features/settings/domain/settings.rs` | à modifier | dernier profil |
| `src-tauri/src/lib.rs`, `src-tauri/Cargo.toml`, `src-tauri/capabilities/default.json` | à modifier | assemblage, fonction Windows « Job Objects », écoute des événements |
| `src/shared/lib/export-api.ts` | à créer | appels au cœur |
| `src/features/recording/ui/containers/use-export.ts` | à créer | état de l'export dans la fenêtre de fin |
| `src/features/recording/ui/composites/finish-actions.tsx`, `finish-status.tsx`, `finish-card.tsx`, `src/features/recording/ui/containers/finish.tsx` | à modifier | « Exporter… », avancement, résultat, confirmation |
| `src/app/export-choice/export-choice.tsx`, `src/features/export/ui/containers/export-choice.tsx`, `src/features/export/ui/composites/profile-list.tsx` | à créer | choix du profil et téléchargement |
| `src-tauri/tests/export_video.rs`, `src-tauri/tests/ffmpeg_download.rs` | à créer | tests d'intégration |
| `docs/technical.md` | à modifier | `ffmpeg`, son dossier, second accès réseau, variable de développement |

Classes et patrons de conception : `ExportProfile` (valeur) · `ExportName` (valeur) · `FfmpegLocator` (recherche, dossiers reçus en paramètre) · `FfmpegProcess` (enveloppe du programme) · `ModelSource` (port existant, partagé).

### Cas limites et états à couvrir

| Cas | Ce que vit la personne | Tâche | Preuve |
|---|---|---|---|
| `ffmpeg` installé par Scoop (programme relais) puis « Annuler » | l'export s'arrête vraiment, le fichier de travail disparaît | T97 | test d'intégration US-039-3 · @manuel |
| Wouzz quitté pendant un export | `ffmpeg` s'arrête avec lui ; le reste est nettoyé au lancement suivant | T97 | test du nettoyage · @manuel |
| Vidéo sans son | exportée sans piste son | T97 | test d'intégration |
| Nom avec accents, espaces ou apostrophes | exporté normalement | T97 | test d'intégration |
| Vidéo de 640 × 480, ou écran en portrait | jamais agrandie, proportions gardées | T98 | test d'intégration US-039-1 |
| Version sous-titrée supprimée après l'ouverture du choix | message, aucun export | T98 | test d'intégration |
| `ffmpeg` installé sans `libx264` | téléchargement proposé, outil installé intact | T99 | test d'intégration US-039-2 |
| Hors ligne, coupure, archive retirée par l'éditeur | un message propre à chaque cas, rien n'est gardé | T99 | test d'intégration · @manuel |
| Deux clics sur « Exporter », ou second export pendant un premier | un seul export ; un message pour le second | T98 | @manuel |
| Nouvel enregistrement pendant un export | autorisé ; `ffmpeg` tourne en priorité basse | T97 | @manuel |
| Disque plein, vidéo supprimée | message clair, original intact | T100 | test d'intégration · @manuel |
| Antivirus qui tient le fichier neuf | nouvelle tentative pendant 10 s, comme US-013 | T97 | mécanisme existant |

## Tâches

> US terminée quand : depuis la fenêtre de fin, le créateur exporte sa vidéo ou sa version sous-titrée avec l'un des cinq profils, l'original reste intact, et rien ne se télécharge sans son accord.

- [x] **T97 – Exporter la vidéo en « YouTube » depuis la fenêtre de fin** · US-039
  - Objectif : « Exporter… » crée « <nom> (YouTube).mp4 » avec le `ffmpeg` déjà installé, montre « Export YouTube… 45 % » et s'annule.
  - Dépend de : — (US-006 et US-013 terminées)
  - Fichiers : à créer : `src-tauri/src/features/export/mod.rs`, `src-tauri/src/features/export/domain/export_profile.rs`, `src-tauri/src/features/export/domain/export_name.rs`, `src-tauri/src/features/export/domain/ffmpeg_arguments.rs`, `src-tauri/src/features/export/infrastructure/ffmpeg_locator.rs`, `src-tauri/src/features/export/infrastructure/ffmpeg_process.rs`, `src-tauri/src/features/export/infrastructure/export_video.rs`, `src-tauri/src/features/export/infrastructure/export_commands.rs`, `src/shared/lib/export-api.ts`, `src/features/recording/ui/containers/use-export.ts`, `src-tauri/tests/export_video.rs`, `src-tauri/src/features/export/export_jobs.rs`, `src/features/recording/ui/composites/video-export.ts` · à modifier : `src-tauri/src/features/recording/infrastructure/finish_window.rs`, `src-tauri/src/features/recording/infrastructure/subtitled_commands.rs`, `src-tauri/src/features/captions/subtitled_versions.rs`, `src/features/recording/ui/containers/use-finished-video.ts`, `src-tauri/src/lib.rs`, `src-tauri/Cargo.toml`, `src/features/recording/ui/composites/finish-actions.tsx`, `src/features/recording/ui/composites/finish-status.tsx`, `src/features/recording/ui/composites/finish-card.tsx`, `src/features/recording/ui/containers/finish.tsx`
  - Vérification : US-039 critère 1 – un second MP4 apparaît, lisible, avec la voix synchronisée · critère 3 – « Annuler » à 30 % : aucun fichier « (YouTube) » ne reste
  - Tests : « Export réussi : l'original n'a pas changé », "Second export « YouTube » : le premier n'est pas écrasé" (US-039-1), « Export annulé à 30 % : aucun fichier à moitié écrit » (intégration) ; « Export « YouTube » : un second fichier apparaît, lisible et synchronisé », « Outil déjà installé et utilisable : l'export part aussitôt » (@manuel)
  - Attention : le `ffmpeg` de Scoop est un relais qui lance le vrai programme : écrire `q` sur son entrée, puis fermer un « Job Object » s'il tarde. Vider les deux sorties en continu. Une annulation peut finir avec le code 0 : la noter côté Wouzz. Tests lancés avec `-j 3` et `--test-threads=3`.

- [x] **T98 – Choisir le profil et la vidéo à exporter** · US-039
  - Objectif : « Exporter… » ouvre la liste des cinq profils, le dernier utilisé présélectionné ; « Vidéo d'origine » ou « Version sous-titrée » se choisit quand les deux existent.
  - Dépend de : T97
  - Fichiers : à créer : `src-tauri/src/features/export/infrastructure/export_window.rs`, `src/app/export-choice/export-choice.tsx`, `src/features/export/ui/containers/export-choice.tsx`, `src/features/export/ui/composites/profile-list.tsx`, `src-tauri/src/features/export/domain/export_choice.rs`, `src-tauri/src/features/export/infrastructure/export_error.rs`, `src/features/export/ui/composites/export-choice-dialog.tsx`, `src/features/export/ui/containers/export-choice.test.tsx` · à modifier : `src-tauri/src/features/export/export_jobs.rs`, `src-tauri/src/features/export/mod.rs`, `src-tauri/src/features/export/infrastructure/export_video.rs`, `src-tauri/src/features/recording/infrastructure/control_windows.rs`, `src-tauri/src/features/recording/infrastructure/finish_window.rs`, `src-tauri/src/features/settings/mod.rs`, `src/main.tsx`, `src/features/recording/ui/containers/use-export.ts`, `src/features/recording/ui/composites/video-export.ts`, `src/features/recording/ui/composites/finish-actions.tsx`, `src/features/recording/ui/composites/finish-status.tsx`, `src-tauri/src/features/export/domain/export_profile.rs`, `src-tauri/src/features/export/domain/ffmpeg_arguments.rs`, `src-tauri/src/features/export/infrastructure/export_commands.rs`, `src-tauri/src/features/settings/domain/settings.rs`, `src-tauri/capabilities/default.json`, `src-tauri/src/lib.rs`, `src/shared/lib/export-api.ts`, `src-tauri/tests/export_video.rs`
  - Vérification : US-039 critère 1 – chaque profil donne son fichier ; « Formation en ligne » donne du 720p ; la version sous-titrée exportée montre les sous-titres
  - Tests : « Vidéo plus petite que 720p : elle n'est pas agrandie » (intégration) ; « Profil « Léger » : le fichier est plus petit et l'écran reste lisible », « Profil « Archive » : aucune différence visible avec l'original », « Profil « Formation en ligne » : une vidéo 1080p passe en 720p », « Profil « Réseaux sociaux » : la vidéo est acceptée par LinkedIn », « Dernier export en « Archive » : « Archive » est présélectionné », « Les deux existent : la version sous-titrée est exportée », « Pas de version sous-titrée : aucun choix à faire » (@manuel)
  - Attention : la nouvelle fenêtre est protégée de la capture avant d'être affichée, et reçoit `core:event:allow-listen`. Regarder l'écran dans un navigateur avec un faux cœur Tauri avant de rendre la main.

- [x] **T99 – Télécharger l'outil d'export s'il manque** · US-039
  - Objectif : sans `ffmpeg` utilisable, la fenêtre annonce FFmpeg, sa licence GPL, son éditeur et sa taille ; après accord, elle le télécharge une fois, puis l'export démarre.
  - Dépend de : T98
  - Fichiers : à créer : `src-tauri/src/features/export/infrastructure/ffmpeg_download.rs`, `src-tauri/src/features/export/infrastructure/ffmpeg_archive.rs`, `src-tauri/src/features/export/infrastructure/export_tool_window.rs`, `src/features/export/ui/composites/export-tool-dialog.tsx`, `src/shared/ui/progress-bar.tsx`, `src-tauri/tests/ffmpeg_download.rs` · à modifier : `src-tauri/src/features/export/infrastructure/export_error.rs`, `src-tauri/src/features/export/mod.rs`, `src-tauri/src/lib.rs`, `src-tauri/capabilities/default.json`, `src/features/captions/ui/composites/caption-model-dialog.tsx`, `src/features/export/ui/containers/export-choice.test.tsx`, `src-tauri/src/features/export/infrastructure/ffmpeg_locator.rs`, `src-tauri/src/features/export/infrastructure/export_window.rs`, `src-tauri/src/features/export/infrastructure/export_commands.rs`, `src/features/export/ui/containers/export-choice.tsx`, `src/shared/lib/export-api.ts`, `docs/technical.md`
  - Vérification : US-039 critère 2 – `ffmpeg` ignoré par la variable de développement : l'annonce s'affiche, rien ne part avant « Télécharger », puis l'export aboutit ; au second export, plus de téléchargement
  - Tests : « Outil installé mais incomplet : Wouzz ne le reprend pas », « Fichier reçu différent de celui attendu : refusé et effacé » (intégration, sécurité) ; « Aucun outil : le téléchargement est annoncé avec sa taille », « PC hors ligne : un message, aucun fichier » (@manuel)
  - Attention : contrôler l'empreinte avant l'extraction ; extraire seulement `ffmpeg.exe` et le fichier de licence ; vérifier le chemin interne sur l'archive réelle. Le téléchargement du modèle de US-012 garde le même comportement. Tests sur un serveur local, sans Internet.

- [x] **T100 – Comparer les poids, confirmer la fermeture et expliquer les échecs** · US-039
  - Objectif : à la fin, « 95 Mo au lieu de 310 Mo » ; fermer pendant un export demande confirmation ; disque plein ou vidéo supprimée : un message clair.
  - Dépend de : T99
  - Fichiers : à créer : `src/features/recording/ui/composites/export-close-dialog.tsx`, `src/features/recording/ui/composites/export-notice.tsx`, `src/features/recording/ui/composites/finish-notices.tsx`, `src/features/recording/ui/composites/format-weight.ts`, `src/features/recording/ui/composites/format-weight.test.ts`, `src/features/recording/ui/containers/finish-export.test.tsx` · à modifier : `src-tauri/src/features/export/infrastructure/export_video.rs`, `src-tauri/src/features/export/infrastructure/export_commands.rs`, `src-tauri/src/features/export/infrastructure/export_error.rs`, `src-tauri/src/features/export/infrastructure/export_window.rs`, `src-tauri/src/features/export/export_jobs.rs`, `src-tauri/src/features/recording/infrastructure/finish_commands.rs`, `src-tauri/src/lib.rs`, `src/features/export/ui/composites/export-choice-dialog.tsx`, `src/features/export/ui/containers/export-choice.tsx`, `src/features/export/ui/containers/export-choice.test.tsx`, `src/features/recording/ui/composites/finish-card.tsx`, `src/features/recording/ui/composites/video-export.ts`, `src/features/recording/ui/containers/use-export.ts`, `src/features/recording/ui/containers/finish.tsx`, `src/features/recording/ui/composites/finish-status.tsx`, `src/shared/lib/export-api.ts`, `src-tauri/tests/export_video.rs`
  - Vérification : US-039 critère 3 – Échap et Alt + F4 pendant un export : une question, l'export continue ; vidéo supprimée : message · critère 1 – poids comparés à la fin
  - Tests : « Vidéo supprimée avant l'export : un message le dit » (intégration) ; « Export terminé : le poids est comparé », « Échap pendant l'export : une confirmation est demandée », « Disque plein pendant l'export : un message clair » (@manuel)
  - Attention : aujourd'hui, fermer la fenêtre de fin annule aussitôt une version sous-titrée ; ce comportement reste tel quel.

## Ajouts proposés par Pulse

| Détail | Proposition | Pourquoi ça compte | Tâche | Décision |
|---|---|---|---|---|
| Licence de FFmpeg | L'annonce du téléchargement cite FFmpeg, la licence GPL v3 et l'éditeur, avec un lien vers les sources ; la licence est gardée à côté du programme | Transparence, et prudence sur la GPL | T99 | accepté |
| Un export à la fois | Un second export attend la fin du premier : un message le dit | Deux encodages ensemble ralentiraient tout le PC | T98 | accepté |
| Priorité basse | `ffmpeg` laisse la priorité aux autres programmes | Enregistrer pendant un export reste fluide | T97 | accepté |
| Durée limitée par X | La ligne « Réseaux sociaux » rappelle que X limite la durée des vidéos | La limite exacte varie selon le compte et les sources (140 s ou 20 min) | T98 | accepté |
| Variable de développement | `WOUZZ_DEV_IGNORE_FFMPEG=1` fait ignorer le `ffmpeg` installé, en debug seulement | Votre PC a déjà `ffmpeg` : sans elle, le téléchargement ne se teste pas | T99 | accepté |

## Choix faits par Pulse

- T100 · Les poids comptent 1 Mo = 1 000 000 octets, comme la limite de US-040 · Autre possibilité : l'unité de l'Explorateur de Windows (1 048 576 octets) · Raison : un export limité à 25 Mo ne doit pas s'afficher « 24 Mo » · ✅ gardé par la personne (2026-12-22)
- T100 · Fermer la fenêtre de fin pendant le choix du profil ou le téléchargement de l'outil annule sans question · Autre possibilité : demander aussi confirmation · Raison : la spec ne demande une confirmation que pendant l'export · ✅ gardé par la personne (2026-12-22)
- T100 · Textes de la confirmation (« Annuler l'export ? », « Continuer l'export », « Annuler l'export et fermer »), du disque plein et de l'écriture impossible · Autre possibilité : d'autres mots · Raison : la spec n'en donne pas · ✅ gardé par la personne (2026-12-22)

## Points d'attention

| Risque | Tâche | Ce qu'on prévoit |
|---|---|---|
| Des réglages mal choisis (texte flou ou fichier lourd) | T98 | mesurer poids et netteté sur de vrais enregistrements, noter les valeurs retenues |
| L'éditeur retire ou remplace l'archive 9.1 | T99 | l'empreinte refuse un remplacement ; un message invite à installer `ffmpeg` soi-même |
| Portée exacte de la GPL quand l'app déclenche le téléchargement | T99 | Wouzz ne l'héberge ni ne l'embarque ; à faire valider par un juriste avant une diffusion large |
| Un `ffmpeg` du PATH remplacé par un programme malveillant | T97 | limite connue : sur un PC partagé, un dossier du PATH créé à la racine (`C:\ffmpeg\bin`) est modifiable par les autres comptes ; dossiers relatifs ignorés ; installer FFmpeg dans son profil ou dans `Program Files` |

## Journal

> Une ligne par événement (règles de réalisation) : tâche enregistrée, plan validé ou modifié, correction, annulation, test groupé. La remarque est obligatoire pour un mode autonome, un test reporté ou non concluant, une relecture absente ou un constat laissé sans correction.

| Date | Tâche | Commit | Remarque (écart, limite connue, idée pour plus tard) |
|---|---|---|---|
| 2026-12-22 | — | — | plan validé · téléchargement de contrôle de l'archive ffmpeg 9.1 autorisé pour T99 |
| 2026-12-22 | T97 | feat(T97): exporte la vidéo en « YouTube » depuis la fenêtre de fin | mode autonome · test reporté · rythme rapide · relecture de l'US à la fin · écart : `export_jobs.rs` et `video-export.ts` créés, exclusion avec la version sous-titrée vérifiée aussi par le cœur · app réelle pas encore essayée |
| 2026-12-22 | T98 | feat(T98): laisse choisir le profil et la vidéo à exporter | mode autonome · test reporté · rythme rapide · relecture de l'US à la fin · écart : contrôle du choix, erreurs et dialogue dans leurs propres fichiers ; `core:event:allow-listen` laissé à T99 (la fenêtre n'écoute rien) · limite : un écran très large est réduit en largeur (3440x1440 donne 1280x536 en « Formation en ligne ») · réglages mesurés sur vidéos fictives seulement, à juger sur de vrais enregistrements |
| 2026-12-22 | T99 | feat(T99): télécharge l'outil d'export s'il manque sur le PC | mode autonome · test reporté · rythme rapide · relecture de l'US à la fin · écart : téléchargement de US-012 réutilisé sans le modifier, archive et étape « outil » dans leurs propres fichiers, barre d'avancement partagée · archive réelle contrôlée : taille, empreinte, chemins et encodeurs conformes · parcours complet et téléchargement par Wouzz pas encore essayés dans l'app · limite : « Annuler » peut attendre 30 s si le serveur ne répond plus |
| 2026-12-22 | T100 | feat(T100): compare les poids et confirme la fermeture pendant un export | mode autonome · test reporté · rythme rapide · relecture de l'US à la fin · écart : `finish_window.rs` intact, la fermeture est retenue par `export_commands.rs` · corrige un défaut de T99 (« Annuler » sans effet pendant la recherche de ffmpeg) et un test instable de T98 · limites : disque plein reconnu par le code -28 ou moins de 16 Mio libres, jamais provoqué en vrai ; Alt + F4 à essayer dans l'app · hors tâche : le test des raccourcis « Échap pendant la capture » (US-018) échoue parfois |
| 2026-12-22 | US-039 | fix(US-039): refuse un outil trop ancien et un export incomplet | corrections de la relecture de l'US · mode autonome · test reporté · limites : durée de la relecture du fichier non mesurée sur une longue vidéo ; une vidéo source elle-même coupée est refusée |
| 2026-12-22 | US-039 | docs: résultat du test groupé de US-039 et US-040 | test groupé concluant |
