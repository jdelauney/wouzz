# Plan – Wouzz – US-013 Incruster les sous-titres dans la vidéo

> Produit par `/pulse:plan` le 2026-12-07 à partir de `SPEC-US-013-incruster-les-sous-titres.md` (même dossier, verrouillée) et de `docs/technical.md`.
> La spec dit **ce que** l'utilisateur obtient ; ce plan décide **comment** le construire (« Conception technique »), puis le découpe en tâches.
> Un plan par spec, donc par user story. Numéros de tâche uniques dans tout le projet : ce plan reprend après le plus grand `Tn` des autres plans de `aidd_docs/tasks/`.
> La tâche « Mettre en ligne la première version » figure uniquement dans le plan de la **dernière US Indispensable du parcours** (`docs/user-stories.md`).
> Statuts : `[ ]` à faire · `[~]` en cours · `[x]` terminé : c'est le tableau de suivi des tâches.
> Une tâche qui attend une décision de la personne porte la sous-ligne facultative `En pause : Q<n> (votre décision)`.
> Chaque tâche est petite (une seule chose visible à tester) et livre de la valeur (découpage vertical).

## Vue d'ensemble

- **US** : US-013 – Incruster les sous-titres dans la vidéo · **Groupe** : Caméra et sous-titres · **Priorité** : Essentiel
- **Tâches** : 4 (T41 à T44)
- **S'appuie sur** : US-012 (`.srt`, `CaptionService`, transcription, avancement et « Annuler » dans la fenêtre de fin), US-011 (place et taille de la bulle caméra), US-006 (fenêtre de fin), US-004 (encodeur MP4, réduction à 1080 lignes)
- **Statut** : validé le 2026-12-07
- **Envoi** : local
- **En parallèle avec** : aucune

## Ordre des tâches

```mermaid
flowchart LR
    T41[T41 – Version sous-titrée créée] --> T42[T42 – Avancement, Annuler, erreurs]
    T42 --> T43[T43 – Au-dessus de la bulle]
    T43 --> T44[T44 – Sans .srt : générer d'abord]
```

## Avant de commencer

- rien

## Conception technique

> D'après « Pile retenue », « Organisation des fichiers », « Données et contrôle d'accès » et « Secrets et variables d'environnement » de `docs/technical.md` : y renvoyer plutôt que les recopier.

### Pile et services

| Élément | Choix | Pourquoi (en une phrase) |
|---|---|---|
| Pile | Cœur Rust, sur un fil à part : lecture de la vidéo d'origine image par image par Media Foundation (Source Reader, fonctionnalité `Win32_Media_MediaFoundation` du crate `windows`) ; réplique dessinée sur chaque image par Direct2D et DirectWrite (déjà employés par le calque) ; écriture par l'encodeur de `windows-capture` 2.0.1 (`send_frame_buffer`, `send_audio_buffer`), réglé comme l'original (définition, images par seconde, débit) | Aucune bibliothèque de plus ; le même encodeur que l'enregistrement, donc la même qualité. |
| Son | piste son de l'original décodée en PCM puis réencodée par le même encodeur | Le son reste calé sur l'image ; une seule piste comme l'original. |
| Texte | `.srt` relu sur le disque au moment de créer la version (domaine `SrtReader` tolérant : fins de ligne Windows ou Unix, BOM, numéros manquants) | Les corrections faites au Bloc-notes sont reprises. |
| Bulle caméra | pendant l'enregistrement, chaque place et taille de la bulle sur l'écran enregistré est notée avec son instant (`AvClock`) dans la session de la fenêtre de fin, en mémoire | Les sous-titres évitent la bulle là où elle était à cet instant ; rien n'est écrit sur le disque. |
| Données | un second MP4 dans le dossier de la vidéo ; fichier temporaire caché pendant la création, renommé à la fin | — |
| Services externes | aucun | 100 % local. |

### Écrans

| Écran de la spec | Adresse | Public ou réservé | Référencement (écran public) |
|---|---|---|---|
| La fenêtre de fin | fenêtre existante `finish-*` (US-006) : bouton « Créer une version sous-titrée », ligne d'avancement, « Ouvrir » la version (présentation : sans objet) | réservé (PC du créateur) | sans objet |
| La proposition de générer d'abord | fenêtre de contrôle `captions-prompt`, protégée de la capture, sur le modèle de `mic-warning` (présentation : sans objet) | réservé | sans objet |

Maquette : aucune · Design : `docs/design.md` (fenêtre de fin, boîte de dialogue de l'avertissement du micro)

Motifs : attente avec texte (« Version sous-titrée… 45 % ») ; fenêtre modale (proposition).

### Données

#### Version sous-titrée

**Stockée** : `<nom de la vidéo> (sous-titres).mp4` dans le dossier de la vidéo ; pendant la création, `.<nom> (sous-titres).mp4.part` caché, effacé si annulée ou en échec ; un nom déjà pris reçoit « (2) », « (3) »… comme les vidéos (US-004)

| Champ | Type | Obligatoire | Contrainte |
|---|---|---|---|
| image | H.264 | oui | même définition et mêmes images par seconde que l'original |
| son | AAC | si l'original en a | même durée, calé sur l'image |
| réplique dessinée | texte blanc sur bandeau sombre semi-transparent | aux instants du `.srt` | hauteur du texte ≈ 1/20 de l'image ; centrée ; en bas, ou juste au-dessus de la bulle |

#### Trace de la bulle pendant l'enregistrement

**Stockée** : en mémoire, dans la session de la fenêtre de fin ; perdue à sa fermeture (la création n'est proposée que depuis elle)

| Champ | Type | Obligatoire | Contrainte |
|---|---|---|---|
| instant | durée depuis le début de la vidéo | oui | sur `AvClock`, pauses retirées |
| rectangle | position et diamètre dans l'image de la vidéo | non (bulle absente ou sur un autre écran) | converti de l'écran à l'image (réduction à 1080 lignes comprise) |

**Contrôle d'accès vérifié** : sans objet (données sur le PC du créateur seulement)

### Où chaque règle est vérifiée

| Règle de la spec | Où (base / serveur ; navigateur en plus) |
|---|---|
| 🔒 Original jamais modifié | cœur Rust (l'original est ouvert en lecture seule ; écriture dans un autre fichier seulement) |
| Sous-titres jamais cachés par la bulle | cœur Rust (domaine `BurnLayout` : bandeau placé au-dessus du rectangle de la bulle s'ils se croisent) |
| Synchronisés | cœur Rust (instant de chaque image comparé aux répliques) |
| Aucun fichier à moitié écrit | cœur Rust (fichier `.part`, renommé seulement à la fin) |
| Sans `.srt`, proposer de générer d'abord | cœur Rust (présence du `.srt` vérifiée au clic) |

### Sécurité

- **Secrets** : aucun
- **Formulaires** : aucun ; les commandes n'acceptent que l'identifiant de la fenêtre de fin qui les appelle, jamais un chemin reçu d'une page
- **Checklist** : S5 (chemins construits par le cœur à partir de la vidéo de la session, jamais reçus d'une page) ; S8 (aucune nouvelle bibliothèque) ; S9 (rien d'envoyé) ; S11 (messages sans chemin ni code d'erreur)

### Arbitrages

- **Ce que ce changement peut casser** : la fenêtre de fin (un bouton et une ligne de plus) ; la session d'enregistrement (la trace de la bulle) ; l'encodeur partagé avec l'enregistrement (réglages repris, jamais modifiés). Les tests vitest de la fenêtre de fin et les tests `video_naming` restent verts.
- **Autre façon envisagée** : appeler `ffmpeg` pour incruster le `.srt` ; écartée : un programme externe de plus à fournir avec l'installeur, hors de la pile retenue.

### Fichiers

Organisation générale : voir « Organisation des fichiers » dans `docs/technical.md`.

| Fichier | À créer / à modifier | Rôle |
|---|---|---|
| `src-tauri/src/features/captions/domain/srt_reader.rs` | à créer | lecture tolérante d'un `.srt` en répliques |
| `src-tauri/src/features/captions/domain/burn_layout.rs` | à créer | taille du texte, coupure en lignes, place du bandeau (bas, ou au-dessus de la bulle) |
| `src-tauri/src/features/captions/infrastructure/subtitled_video.rs` | à créer | lire l'original, dessiner, réencoder ; avancement ; arrêt sur demande ; fichier `.part` |
| `src-tauri/src/features/captions/infrastructure/video_sound.rs` | à créer | piste son de la vidéo en 16 kHz mono pour la transcription |
| `src-tauri/src/features/captions/infrastructure/captions_prompt_window.rs` | à créer | fenêtre « générer d'abord » |
| `src-tauri/src/features/captions/mod.rs` | à modifier | créer, suivre, annuler une version sous-titrée ; générer depuis la piste son |
| `src-tauri/src/features/camera/mod.rs` | à modifier | noter place et taille de la bulle avec leur instant pendant l'enregistrement |
| `src-tauri/src/features/recording/finish.rs` | à modifier | trace de la bulle confiée à la session de la fenêtre de fin |
| `src-tauri/src/features/recording/infrastructure/finish_commands.rs` | à modifier | « Créer une version sous-titrée », « Annuler », « Ouvrir » la version |
| `src-tauri/Cargo.toml` | à modifier | fonctionnalité `Win32_Media_MediaFoundation` du crate `windows` |
| `src/features/recording/ui/composites/finish-actions.tsx`, `finish-status.tsx` | à modifier | bouton, avancement, résultat |
| `src/shared/lib/finish-api.ts` | à modifier | commandes et événements de la version sous-titrée |
| `src/app/captions-prompt/captions-prompt.tsx`, `src/main.tsx`, `src-tauri/capabilities/default.json` | à créer / à modifier | fenêtre de la proposition |
| `src-tauri/tests/burn_layout.rs` | à créer | tests de la mise en place du texte et de la lecture du `.srt` |

Classes et patrons de conception : `SrtReader`, `BurnLayout` (domaine, valeurs pures) · `SubtitledVideoWriter` (adaptateur Media Foundation + Direct2D + encodeur) · `BubbleTrack` (valeur : rectangles horodatés)

### Cas limites et états à couvrir

| Cas | Ce que vit la personne | Tâche | Preuve |
|---|---|---|---|
| `.srt` enregistré par le Bloc-notes (BOM, fins de ligne Windows) | la correction est reprise | T41 | test « .srt du Bloc-notes lu » |
| Réplique trop longue pour deux lignes (texte modifié à la main) | coupée en trois lignes au plus, jamais hors de l'image | T41 | test « texte long tenu dans l'image » |
| « (sous-titres).mp4 » existe déjà | « (sous-titres) (2).mp4 », rien d'écrasé | T41 | test du nom · @manuel |
| `.srt` vide ou illisible | message clair, aucun fichier | T42 | test « .srt illisible refusé » · @manuel |
| Disque plein pendant la création | message, `.part` effacé, original intact | T42 | @manuel |
| Fenêtre de fin fermée pendant la création | création annulée, `.part` effacé | T42 | @manuel |
| Bulle déplacée pendant l'enregistrement | les sous-titres évitent la bulle là où elle était à chaque instant | T43 | test « bandeau au-dessus de la bulle à l'instant de la réplique » |
| Bulle sur un autre écran que l'écran enregistré | sous-titres en bas, comme sans bulle | T43 | test « bulle hors de l'image ignorée » |
| Vidéo sans voix ni son | « Aucune parole détectée » (US-012), aucune version créée | T44 | @manuel |

## Tâches

> US terminée quand : depuis la fenêtre de fin, « Créer une version sous-titrée » donne un second MP4 de même qualité, sous-titres lisibles et synchronisés, jamais cachés par la bulle ; l'original est intact ; sans `.srt`, Wouzz propose de les générer d'abord.

- [x] **T41 – « Créer une version sous-titrée » et lire les sous-titres dans l'image** · US-013
  - Objectif : le bouton « Créer une version sous-titrée » de la fenêtre de fin crée `<nom> (sous-titres).mp4` à côté de l'original : chaque réplique du `.srt` (tel qu'il est sur le disque) écrite en blanc sur un bandeau sombre, en bas et centrée, hauteur ≈ 1/20 de l'image ; même définition, fluidité et son ; original intact ; « Ouvrir » lit la version
  - Dépend de : T40
  - Fichiers : à créer : `src-tauri/src/features/captions/domain/srt_reader.rs`, `src-tauri/src/features/captions/domain/burn_layout.rs`, `src-tauri/src/features/captions/infrastructure/subtitled_video.rs`, `src-tauri/tests/burn_layout.rs` · à modifier : `src-tauri/src/features/captions/mod.rs`, `src-tauri/src/features/recording/infrastructure/finish_commands.rs`, `src-tauri/Cargo.toml`, `src/features/recording/ui/composites/finish-actions.tsx`, `src/shared/lib/finish-api.ts`
  - Vérification : US-013 critère 1 – tutoriel fictif avec `.srt` : la version apparaît, réplique de 1 min 12 lisible à 1 min 12 sur fond blanc de tableur ; mot corrigé au Bloc-notes repris ; original sans sous-titres ; propriétés du fichier : même définition et images par seconde
  - Tests : intégration : « .srt du Bloc-notes lu », « répliques dans l'ordre et aux bons instants », « texte long tenu dans l'image », « bandeau en bas, centré, texte ≈ 1/20 de l'image », nom « (sous-titres) » sans écrasement
  - Attention : vérifier dans la documentation Microsoft le format de sortie du Source Reader (RGB32 ou NV12) attendu par `send_frame_buffer` ; ne jamais ouvrir l'original en écriture

- [x] **T42 – Suivre la création, l'annuler, et un message clair en cas d'échec** · US-013
  - Objectif : « Version sous-titrée… 45 % » et « Annuler » dans la fenêtre de fin ; annulée, fermée ou en échec (disque plein, `.srt` illisible) : message clair, aucun fichier à moitié écrit, original intact
  - Dépend de : T41
  - Fichiers : à modifier : `src-tauri/src/features/captions/infrastructure/subtitled_video.rs`, `src-tauri/src/features/captions/mod.rs`, `src/features/recording/ui/composites/finish-status.tsx`, `src/shared/lib/finish-api.ts`
  - Vérification : US-013 critère 1 – l'avancement monte ; « Annuler » à 30 % : aucun « (sous-titres) », original lisible ; `.srt` vidé à la main : message, aucun fichier
  - Tests : intégration : « .srt illisible refusé », « annulation : fichier .part effacé » ; un test vitest de l'avancement et du message

- [x] **T43 – Des sous-titres jamais cachés par la bulle caméra** · US-013
  - Objectif : la place et la taille de la bulle sont notées pendant l'enregistrement ; dans la version sous-titrée, une réplique qui croiserait la bulle passe juste au-dessus d'elle, centrée ; bulle absente ou sur un autre écran : en bas
  - Dépend de : T42, T36 (bulle de US-011)
  - Fichiers : à modifier : `src-tauri/src/features/camera/mod.rs`, `src-tauri/src/features/recording/finish.rs`, `src-tauri/src/features/captions/domain/burn_layout.rs`, `src-tauri/tests/burn_layout.rs`
  - Vérification : US-013 critère 2 – bulle en bas à droite, puis déplacée en bas à gauche pendant l'enregistrement : chaque réplique entièrement visible, au-dessus de la bulle
  - Tests : unitaire / intégration : « bandeau au-dessus de la bulle à l'instant de la réplique », « bulle hors de l'image ignorée », « bulle en haut : sous-titres en bas »

- [x] **T44 – Sans .srt, proposer de générer d'abord les sous-titres** · US-013
  - Objectif : sans `.srt`, le bouton ouvre une petite fenêtre « Cette vidéo n'a pas encore de sous-titres. Les générer d'abord ? », qui prévient si le son du PC a été enregistré ; « Générer les sous-titres » transcrit la piste son de la vidéo (US-012 : avancement, aucune parole), puis crée la version sous-titrée ; « Annuler » : rien n'est créé
  - Dépend de : T43
  - Fichiers : à créer : `src-tauri/src/features/captions/infrastructure/video_sound.rs`, `src-tauri/src/features/captions/infrastructure/captions_prompt_window.rs`, `src/app/captions-prompt/captions-prompt.tsx` · à modifier : `src-tauri/src/features/captions/mod.rs`, `src/main.tsx`, `src-tauri/capabilities/default.json`
  - Vérification : US-013 critère 3 – vidéo enregistrée « Sous-titres » décoché : la proposition s'ouvre ; avec le son du PC : elle prévient ; « Générer » : `.srt` puis version sous-titrée ; « Annuler » : aucun fichier
  - Tests : scénarios `@manuel` « Vidéo sans .srt… », « Vidéo avec le son du PC… », « Générer les sous-titres… », « Proposition refusée… » ; la conversion de la piste son en 16 kHz mono reprend la fonction testée en T37

## Choix faits par Pulse

- T41 · décodage par Media Foundation et encodage par l'encodeur de `windows-capture` · Autre possibilité : `ffmpeg` fourni avec l'installeur · Raison : aucune dépendance externe, même encodeur que l'enregistrement.
- T43 · trace de la bulle gardée en mémoire dans la session de la fenêtre de fin · Autre possibilité : un fichier à côté de la vidéo · Raison : la création n'est proposée que depuis la fenêtre de fin ; aucun fichier de plus dans le dossier des vidéos.

## Points d'attention

| Risque | Tâche | Ce qu'on prévoit |
|---|---|---|
| Réencoder une vidéo de 8 min prend du temps et occupe le processeur | T41, T42 | fil à part, avancement, « Annuler » ; durée mesurée et notée au journal |
| Décalage du son après réencodage | T41 | instants repris de la source, image et son ; contrôle à la fin de la vidéo (dernière réplique) |
| Bulle déplacée pendant l'enregistrement | T43 | trace horodatée plutôt qu'une seule place |

## Journal

> Une ligne par événement (règles de réalisation) : tâche enregistrée, plan validé ou modifié, correction, annulation, test groupé. La remarque est obligatoire pour un mode autonome, un test reporté ou non concluant, une relecture absente ou un constat laissé sans correction.

| Date | Tâche | Commit | Remarque (écart, limite connue, idée pour plus tard) |
|---|---|---|---|
| 2026-12-07 | — | — | plan validé ; avertissements gardés : T41 (9 fichiers), T42 (4), T43 (4), T44 (6) |
| 2026-12-07 | T41 | feat(T41): crée une version sous-titrée de la vidéo | mode autonome · test reporté · rythme rapide · relecture de l'US à la fin ; écarts : créés en plus `subtitled_name.rs`, `video_reader.rs`, `media_session.rs`, `caption_painter.rs`, `memory_budget.rs`, `file_flags.rs`, `subtitled_versions.rs`, `tests/subtitled_video.rs`, `use-subtitled-version.ts`, `subtitled-version.ts` ; modifiés en plus `finish_window.rs`, `lib.rs`, `finish-card.tsx`, `finish-status.tsx`, `finish.tsx`, `use-finished-video.ts` ; 2 features de `windows` (aucune bibliothèque) ; choix à confirmer : texte dessiné par GDI (Segoe UI) plutôt que Direct2D, bandeau gris foncé à 70 %, nom suivant `(sous-titres) (2)`, frein mémoire à +1 Go ; limites : .srt en ANSI mal lu (accents), durée de réencodage d'une vraie vidéo 1080p non mesurée (à noter en T42), pas d'avancement ni d'annulation avant T42 ; 13 tests verts, clippy, fmt, check propres, vitest 61 |
| 2026-12-07 | T42 | feat(T42): suit et annule la création de la version sous-titrée | mode autonome · test reporté · rythme rapide · relecture de l'US à la fin ; écarts : avancement de bout en bout, modifiés en plus `video_reader.rs`, `subtitled_versions.rs`, `finish_commands.rs`, `finish_window.rs`, `lib.rs`, `Cargo.toml` (2 features de `windows`), `tests/subtitled_video.rs` (378 lignes), `subtitled-version.ts`, `finish-card.tsx`, `finish.tsx`, `use-subtitled-version.ts`, créé `finish-subtitled.test.tsx` ; choix à confirmer : fermer la fenêtre de fin annule la création, annulation affichée en gris et non en erreur ; mesure : 15 s de 1080p/30 i/s bruitée réencodées en 14,2 s en debug (≈ 0,95 du temps réel : 8 min de vidéo ≈ 7 à 8 min) ; limites : annulation pas instantanée (l'encodeur vide sa file, quelques secondes), avancement à 0 % si la durée manque, frein mémoire sourd à l'annulation (60 s au plus), disque plein non testé automatiquement ; 5 tests Rust, 3 vitest, suites vertes (lib 175, vitest 64) |
| 2026-12-07 | T43 | feat(T43): place les sous-titres au-dessus de la bulle caméra | mode autonome · test reporté · rythme rapide · relecture de l'US à la fin ; écarts : `finish.rs` intact (traces rangées par nom d'origine dans `BubbleTraces`) ; créés `bubble_trace.rs`, `bubble_tracking.rs`, `bubble_sampler.rs` ; modifiés en plus `bubble_window.rs`, `caption_painter.rs`, `subtitled_video.rs`, `finish_commands.rs`, `screen_recorder.rs` (320 lignes, au-dessus de 300), `frame_writer.rs`, `shared_recording.rs`, `recording/mod.rs`, `lib.rs` ; choix à confirmer : bulle suivie à chaque image (le bandeau suit une bulle glissée pendant une réplique), bandeau collé en haut s'il n'y a pas de place au-dessus, réplique courte qui ne croise pas la bulle laissée en bas ; limites : trace gardée en mémoire pour la session seulement (vidéo d'une session précédente : sous-titres en bas), changement d'échelle d'écran pendant l'enregistrement ignoré ; 8 tests, suites vertes (lib 179, burn_layout 13, vitest 64) |
| 2026-12-07 | T44 | feat(T44): propose de générer les sous-titres avant la version sous-titrée | mode autonome · test reporté · rythme rapide · relecture de l'US à la fin ; écarts : créés en plus `captions/generate.rs`, `finish_captions_first.rs`, `pc_sound_notes.rs`, `tests/video_sound.rs`, composite, container, api et test vitest de la proposition ; modifiés en plus `jobs.rs`, `video_reader.rs`, `recording/mod.rs`, `finish_window.rs`, `finish_commands.rs` (tous deux à 301 lignes), `lib.rs`, `finish-api.ts`, `use-subtitled-version.ts`, `finish-card.tsx`, `finish-subtitled.test.tsx` ; capability `captions-prompt` sans permission (état lu par commande) ; choix à confirmer : son du PC connu depuis l'enregistrement (perdu au redémarrage de Wouzz), modèle absent → fenêtre de T39 (son texte « Sous-titres reste décoché » décalé ici, refus sans message), création demandée pendant une transcription → message d'attente, piste son transcrite en mémoire (≈ 30 Mo pour 8 min), barre de la version masquée pendant la transcription ; 5 tests Rust, 4 vitest, suites vertes (lib 181, vitest 68) |
| 2026-12-07 | US-013 | fix(US-013): range la version sous-titrée et fiabilise ses fenêtres | examen de l'US : relecture ⚠️ (9 constats), vérification ❓ sans ❌ ; 9 constats corrigés en 6 lots du fixer (lot 6 autorisé à 7 fichiers, simples déplacements) ; défaut trouvé : création d'encodeur parfois refusée quand plusieurs démarrent (0xC00D6D60), cause retenue non démontrée (MFShutdown et CoUninitialize de chaque lecture), MFStartup une fois par processus, MTA gardé, création des encodeurs sous verrou ; non reproduit ensuite ; `media_types.rs` laissé en sous-module du lecteur ; fiche SMOKE-TEST écrite |
| 2026-12-09 | US-013 | fix(US-013): compte le temps de l'incrustation depuis la première image | test groupé conforme sur l'installeur du 2026-12-09 (12:41), sauf un retard de 2 à 3 s des répliques ; mesure sur la vidéo réelle : la version affiche chaque réplique exactement aux heures du .srt (0 ms au début, −33 ms à la fin), cause dans le .srt (whisper), corrigée par T78 (US-012) ; corrigé en passant ici un décalage latent (zéro de l'encodeur = première image, sans effet sur les vidéos actuelles) : `burn_timeline.rs`, test à cadence variable ; `captions/mod.rs` à 411 lignes (déjà au-delà de 300) ; à revérifier avec T78 |
