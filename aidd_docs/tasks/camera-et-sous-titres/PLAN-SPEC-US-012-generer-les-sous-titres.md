# Plan – Wouzz – US-012 Générer les sous-titres en français

> Produit par `/pulse:plan` le 2026-12-07 à partir de `SPEC-US-012-generer-les-sous-titres.md` (même dossier, verrouillée) et de `docs/technical.md`.
> La spec dit **ce que** l'utilisateur obtient ; ce plan décide **comment** le construire (« Conception technique »), puis le découpe en tâches.
> Un plan par spec, donc par user story. Numéros de tâche uniques dans tout le projet : ce plan reprend après le plus grand `Tn` des autres plans de `aidd_docs/tasks/`.
> La tâche « Mettre en ligne la première version » figure uniquement dans le plan de la **dernière US Indispensable du parcours** (`docs/user-stories.md`).
> Statuts : `[ ]` à faire · `[~]` en cours · `[x]` terminé : c'est le tableau de suivi des tâches.
> Une tâche qui attend une décision de la personne porte la sous-ligne facultative `En pause : Q<n> (votre décision)`.
> Chaque tâche est petite (une seule chose visible à tester) et livre de la valeur (découpage vertical).

## Vue d'ensemble

- **US** : US-012 – Générer les sous-titres en français · **Groupe** : Caméra et sous-titres · **Priorité** : Essentiel
- **Tâches** : 4 (T37 à T40)
- **S'appuie sur** : US-005 (voie de la voix `VoiceFeed`, « Enregistrer sans voix »), US-006 (fenêtre de fin, renommage), US-014 (mélange voix et son du PC : la copie de la voix se prend avant le mélange), US-015 (pauses retirées de l'horloge commune)
- **Statut** : validé le 2026-12-07
- **Envoi** : local
- **En parallèle avec** : aucune

## Ordre des tâches

```mermaid
flowchart LR
    T37[T37 – .srt créé après l'arrêt] --> T38[T38 – Avancement et Annuler]
    T38 --> T39[T39 – Télécharger le modèle une fois]
    T39 --> T40[T40 – Aucune parole, renommage, erreurs]
```

## Avant de commencer

- rien (le modèle de transcription est téléchargé par l'implementer pour le développement en T37, puis par Wouzz lui-même à partir de T39)

## Conception technique

> D'après « Pile retenue », « Organisation des fichiers », « Données et contrôle d'accès » et « Secrets et variables d'environnement » de `docs/technical.md` : y renvoyer plutôt que les recopier.

### Pile et services

| Élément | Choix | Pourquoi (en une phrase) |
|---|---|---|
| Pile | Transcription par `whisper-rs` `=0.16.0` (whisper.cpp sur le processeur, déjà dans « Pile retenue », ajouté au `Cargo.toml` avec T37), langue fixée au français, sur un fil à part ; découpage des répliques et écriture `.srt` dans un domaine Rust pur | La pile le prévoit ; le découpage, pur, se teste sans whisper. |
| Voix seule | Pendant l'enregistrement, la voix du micro est copiée **avant le mélange** avec le son du PC dans un fichier temporaire (16 kHz mono), sur l'horloge commune (pauses retirées, silences compris) ; il est effacé après la transcription | Les répliques tombent au même instant que dans la vidéo, sans le son du PC. |
| Téléchargement du modèle | WinHTTP de Windows (fonctionnalité `Win32_Networking_WinHttp` du crate `windows` déjà présent), adresse HTTPS fixe dans le code, empreinte SHA-256 fixe vérifiée par CNG (`Win32_Security_Cryptography`), écriture dans un fichier temporaire puis remplacement | Aucune bibliothèque de plus ; un fichier abîmé ou substitué n'est jamais utilisé. |
| Modèle | un modèle whisper multilingue de la famille « small » (version quantifiée si la mesure de T37 l'exige pour tenir « au plus la durée de la vidéo »), gardé dans `%LOCALAPPDATA%\Wouzz\models\` | Le dossier d'installation n'est pas inscriptible sans droits d'administrateur. |
| Données | `.srt` dans `Vidéos\Wouzz\`, à côté de la vidéo ; case « Sous-titres » dans `settings.json` | — |
| Services externes | Hugging Face, dépôt public des modèles de whisper.cpp : **un seul téléchargement, en lecture**, à la première coche, après accord | Seul accès réseau de Wouzz (décidé dans la spec) ; aucune donnée du créateur n'est envoyée. |

### Écrans

| Écran de la spec | Adresse | Public ou réservé | Référencement (écran public) |
|---|---|---|---|
| Le choix « Sous-titres » | case du menu de l'icône (présentation : sans objet) | réservé (PC du créateur) | sans objet |
| Le téléchargement du modèle | fenêtre de contrôle `caption-model`, protégée de la capture, sur le modèle de `mic-warning` (présentation : sans objet) | réservé | sans objet |
| L'avancement de la transcription | fenêtre de fin existante (US-006), ligne sous le nom de la vidéo (présentation : sans objet) | réservé | sans objet |
| La fin de la transcription | même ligne de la fenêtre de fin | réservé | sans objet |

Maquette : aucune · Design : `docs/design.md` (fenêtre de fin, boîte de dialogue de l'avertissement du micro)

Motifs : fenêtre modale (téléchargement), attente avec texte (« Transcription… 45 % »).

### Données

#### Sous-titres d'une vidéo

**Stockée** : fichier texte UTF-8 `<nom de la vidéo>.srt`, dans le dossier de la vidéo

| Champ | Type | Obligatoire | Contrainte |
|---|---|---|---|
| numéro | entier | oui | de 1 à n, dans l'ordre |
| début, fin | `HH:MM:SS,mmm` | oui | début < fin ; durée de 1 à 7 s ; aucune réplique ne chevauche la suivante |
| texte | 1 ou 2 lignes | oui | 42 caractères par ligne environ, coupé entre deux mots |

#### Copie temporaire de la voix

**Stockée** : `%TEMP%\Wouzz\<identifiant de l'enregistrement>.pcm`, effacée après la transcription, l'annulation ou l'échec, et au lancement suivant si Wouzz s'est arrêté brutalement

#### Modèle de transcription

**Stockée** : `%LOCALAPPDATA%\Wouzz\models\<nom du modèle>.bin` ; présent seulement si son empreinte SHA-256 est la bonne

#### Case « Sous-titres »

**Stockée** : champ facultatif `captions_enabled` de `settings.json` (absent : décochée) ; un ancien fichier reste valide

**Contrôle d'accès vérifié** : sans objet (données sur le PC du créateur seulement)

### Où chaque règle est vérifiée

| Règle de la spec | Où (base / serveur ; navigateur en plus) |
|---|---|
| 🔒 Répliques calées sur la voix (même instant que dans la vidéo) | cœur Rust (copie de la voix sur `AvClock`, temps de whisper repris tels quels) |
| Deux lignes de 42 caractères, 1 à 7 s | cœur Rust (domaine `CaptionCues`) |
| Voix seule, jamais le son du PC | cœur Rust (copie prise avant `AudioMix`) |
| Aucune parole : aucun fichier | cœur Rust (aucune réplique retenue ⇒ aucun fichier écrit) |
| Rien ne quitte le PC ; un seul téléchargement, après accord | cœur Rust (adresse fixe, appel seulement après « Télécharger ») |
| Modèle intègre | cœur Rust (SHA-256 avant usage) |

### Sécurité

- **Secrets** : aucun
- **Formulaires** : aucun ; les commandes des fenêtres n'acceptent qu'une valeur d'une liste fermée, seulement de la fenêtre qui porte le bon nom
- **Checklist** : S8 (`whisper-rs` à version fixée, `Cargo.lock` versionné, `cargo audit`) ; S9 (voix et texte restent sur le PC, copie temporaire effacée) ; S11 (messages sans code d'erreur ni chemin de fichier) ; S5 (adresse du modèle fixe dans le code, jamais reçue d'une page ; empreinte vérifiée)

### Arbitrages

- **Ce que ce changement peut casser** : la voie de la voix (une copie de plus des échantillons, avant le mélange) ; la fenêtre de fin (une ligne de plus) ; le renommage de US-006 (il renomme aussi le `.srt`) ; le temps de compilation (whisper.cpp se compile une fois avec CMake). Les tests existants `av_clock`, `audio_mix`, `video_rename` et les tests vitest de la fenêtre de fin restent verts.
- **Autre façon envisagée** : transcrire la piste son de la vidéo après coup ; écartée : elle contient le son du PC (US-014), contraire à la règle « voix seule ».

### Fichiers

Organisation générale : voir « Organisation des fichiers » dans `docs/technical.md` (`features/captions/` y est déjà prévu).

| Fichier | À créer / à modifier | Rôle |
|---|---|---|
| `src-tauri/Cargo.toml` | à modifier | `whisper-rs = "=0.16.0"` ; fonctionnalités `windows` WinHTTP et CNG |
| `src-tauri/src/features/captions/mod.rs` | à créer | service des sous-titres : lancer, suivre, annuler une transcription ; état de la case |
| `src-tauri/src/features/captions/domain/caption_cues.rs` | à créer | segments → répliques (lignes, durées, chevauchements), texte `.srt` ; parole ou non |
| `src-tauri/src/features/captions/infrastructure/whisper_transcriber.rs` | à créer | whisper-rs : français, avancement, arrêt sur demande |
| `src-tauri/src/features/captions/infrastructure/voice_copy.rs` | à créer | copie temporaire de la voix (48 kHz stéréo → 16 kHz mono), effacement |
| `src-tauri/src/features/captions/infrastructure/model_download.rs` | à créer | WinHTTP, avancement, SHA-256, remplacement d'un coup |
| `src-tauri/src/features/captions/infrastructure/model_window.rs` | à créer | fenêtre `caption-model` : annonce, avancement, hors ligne |
| `src-tauri/src/features/recording/voice_feed.rs` | à modifier | la voix part aussi vers la copie, avant le mélange |
| `src-tauri/src/features/recording/finish.rs` | à modifier | l'arrêt lance la transcription si la case est cochée |
| `src-tauri/src/features/recording/infrastructure/finish_commands.rs` | à modifier | « Annuler » la transcription ; renommage du `.srt` avec la vidéo |
| `src-tauri/src/features/recording/domain/video_rename.rs` | à modifier | nom du `.srt` qui suit celui de la vidéo |
| `src-tauri/src/features/settings/mod.rs` | à modifier | champ facultatif `captions_enabled` |
| `src-tauri/src/features/tray/menu_items.rs`, `src-tauri/src/features/tray/mod.rs` | à modifier | case « Sous-titres » |
| `src-tauri/src/lib.rs`, `src-tauri/capabilities/default.json` | à modifier | module, commandes, fenêtre `caption-model` |
| `src/features/recording/ui/composites/finish-status.tsx` | à modifier | « Transcription… 45 % », « Annuler », résultat |
| `src/shared/lib/finish-api.ts` | à modifier | événements d'avancement et de résultat |
| `src/app/caption-model/caption-model.tsx`, `src/main.tsx` | à créer / à modifier | fenêtre du téléchargement |
| `src-tauri/tests/caption_cues.rs` | à créer | tests du découpage et du format `.srt` |
| `docs/technical.md` | à modifier (par l'orchestrateur) | emplacement du modèle, seul accès réseau |

Classes et patrons de conception : `CaptionCues` (domaine, valeurs pures) · `Transcriber` (port ; `WhisperTranscriber` adaptateur) · `ModelSource` (port ; `WinHttpModelSource` adaptateur, doublé dans les tests) · `CaptionService` (cas d'usage)

### Cas limites et états à couvrir

| Cas | Ce que vit la personne | Tâche | Preuve |
|---|---|---|---|
| Une réplique de 120 caractères | coupée en répliques de deux lignes au plus | T37 | test « longue phrase découpée » |
| Une réplique de 0,3 s ou de 15 s | allongée à 1 s, ou coupée sous 7 s | T37 | test « durées bornées » |
| Enregistrement avec pauses (US-015) | répliques calées sur la vidéo, pauses retirées | T37 | test d'intégration de la copie sur `AvClock` · @manuel |
| whisper invente une phrase sur un silence (« Sous-titres réalisés par… ») | aucune réplique dans le silence | T40 | test « segments vides ou de silence écartés » · @manuel |
| Enregistrement « sans voix » | « Aucune parole détectée », aucun fichier | T40 | @manuel |
| Nouvel enregistrement pendant une transcription | la transcription continue ; la suivante attend son tour | T38 | @manuel |
| Wouzz quitté pendant une transcription | transcription arrêtée, aucun `.srt` partiel, copie effacée au lancement suivant | T38 | @manuel |
| Téléchargement coupé à 60 % | message, fichier partiel effacé, case décochée | T39 | test « téléchargement interrompu » (doublure) |
| Fichier téléchargé abîmé (empreinte fausse) | message, fichier effacé | T39 | test « empreinte fausse refusée » (doublure) |
| Disque plein au moment d'écrire le `.srt` | message clair, vidéo intacte | T40 | @manuel |
| Vidéo renommée pendant la transcription | le `.srt` prend le nouveau nom | T40 | test « nom du .srt » · @manuel |

## Tâches

> US terminée quand : « Sous-titres » coché, l'arrêt d'un enregistrement donne, en moins de temps que la vidéo et sans Internet une fois le modèle présent, un `.srt` en français de la seule voix du créateur, du même nom que la vidéo ; sans parole, un message et aucun fichier.

- [x] **T37 – Cocher « Sous-titres » et trouver le .srt de sa voix à côté de la vidéo** · US-012
  - Objectif : la case « Sous-titres » du menu de l'icône, gardée d'un lancement à l'autre ; cochée, l'arrêt de l'enregistrement produit `<nom de la vidéo>.srt` en français, de la voix seule, répliques de deux lignes de 42 caractères au plus, de 1 à 7 s, calées sur la vidéo (modèle posé à la main pour cette tâche)
  - Dépend de : T30 (mélange de US-014), T32 (pauses de US-015)
  - Fichiers : à créer : `src-tauri/src/features/captions/mod.rs`, `src-tauri/src/features/captions/domain/caption_cues.rs`, `src-tauri/src/features/captions/infrastructure/whisper_transcriber.rs`, `src-tauri/src/features/captions/infrastructure/voice_copy.rs`, `src-tauri/tests/caption_cues.rs` · à modifier : `src-tauri/Cargo.toml`, `src-tauri/src/features/recording/voice_feed.rs`, `src-tauri/src/features/recording/finish.rs`, `src-tauri/src/features/settings/mod.rs`, `src-tauri/src/features/tray/menu_items.rs`, `src-tauri/src/features/tray/mod.rs`, `src-tauri/src/lib.rs`
  - Vérification : US-012 critère 1 – tutoriel fictif de 8 min : `TCD – épisode 1.srt` à côté de la vidéo, « tableau croisé dynamique » bien écrit, réplique de 1 min 12 calée à une demi-seconde ; son du PC coché avec une vidéo qui parle : seules les paroles du créateur ; case décochée : aucun `.srt` ; relance : case gardée
  - Tests : unitaire / intégration : « Phrase de 120 caractères : coupée en répliques de deux lignes au plus », durées bornées 1–7 s, répliques sans chevauchement, format `.srt` (numéros, `HH:MM:SS,mmm`) ; copie de la voix placée sur `AvClock` avec une pause ; réglages : un ancien `settings.json` reste lu ; `av_clock`, `audio_mix` restent verts
  - Performance : un enregistrement de 8 min se transcrit en 8 min au plus sur le PC du créateur (mesure de `base`, `small` et `small` quantifié, la plus précise qui tient le seuil est retenue et notée au journal)
  - Attention : vérifier dans la documentation de `whisper-rs` 0.16 les noms exacts des réglages (langue, avancement, arrêt) avant de les employer ; première compilation de whisper.cpp longue (CMake, disque lent : `-j 3`)

- [x] **T38 – Suivre « Transcription… 45 % » dans la fenêtre de fin, et pouvoir l'annuler** · US-012
  - Objectif : la fenêtre de fin affiche sous le nom de la vidéo l'avancement de la transcription, puis « Sous-titres créés » ; « Annuler » l'arrête, aucun `.srt`, vidéo intacte ; une transcription en cours n'empêche pas un nouvel enregistrement ; Wouzz quitté : rien de partiel
  - Dépend de : T37
  - Fichiers : à modifier : `src-tauri/src/features/captions/mod.rs`, `src-tauri/src/features/recording/infrastructure/finish_commands.rs`, `src/features/recording/ui/composites/finish-status.tsx`, `src/shared/lib/finish-api.ts`
  - Vérification : US-012 critère 1 – arrêt : « Transcription… n % » qui avance, puis « Sous-titres créés » ; « Annuler » à 30 % : aucun `.srt`, vidéo lisible ; nouvel enregistrement pendant la transcription : il démarre
  - Tests : les tests vitest de la fenêtre de fin restent verts ; un test vitest de l'affichage de l'avancement et du résultat ; scénario `@manuel` « Transcription annulée à 30 %… »

- [x] **T39 – À la première coche, télécharger le modèle une fois, annoncé avec sa taille** · US-012
  - Objectif : modèle absent, cocher « Sous-titres » ouvre une petite fenêtre de Wouzz qui annonce le téléchargement et sa taille ; « Télécharger » le lance avec son avancement, empreinte vérifiée ; « Annuler », hors ligne, coupure ou empreinte fausse : message, rien de gardé, case décochée ; ensuite la transcription marche en mode Avion
  - Dépend de : T38
  - Fichiers : à créer : `src-tauri/src/features/captions/infrastructure/model_download.rs`, `src-tauri/src/features/captions/infrastructure/model_window.rs`, `src/app/caption-model/caption-model.tsx` · à modifier : `src-tauri/src/features/captions/mod.rs`, `src-tauri/src/features/tray/mod.rs`, `src-tauri/Cargo.toml`, `src-tauri/capabilities/default.json`, `src/main.tsx`
  - Vérification : US-012 critère 2 – modèle effacé, première coche : fenêtre avec la taille, rien avant « Télécharger » ; mode Avion à la première coche : message, case décochée ; une fois téléchargé, mode Avion : la transcription aboutit
  - Tests : intégration (doublure de `ModelSource`) : « téléchargement interrompu », « empreinte fausse refusée », « modèle présent : aucun téléchargement » ; scénarios `@manuel` « Première coche… »
  - Attention : adresse et empreinte fixes dans le code ; la fenêtre est protégée de la capture ; aucun téléchargement sans le clic « Télécharger »

- [x] **T40 – « Aucune parole détectée », .srt renommé avec la vidéo, et messages d'erreur** · US-012
  - Objectif : sans voix ou sans parole, la fenêtre de fin dit « Aucune parole détectée » et aucun fichier n'est créé (inventions de whisper sur un silence écartées) ; renommer la vidéo renomme son `.srt` ; disque plein ou transcription impossible : message clair, vidéo intacte
  - Dépend de : T39
  - Fichiers : à modifier : `src-tauri/src/features/captions/domain/caption_cues.rs`, `src-tauri/src/features/recording/domain/video_rename.rs`, `src-tauri/src/features/recording/infrastructure/finish_commands.rs`, `src/features/recording/ui/composites/finish-status.tsx`
  - Vérification : US-012 critère 3 – « Enregistrer sans voix » et une minute de silence : « Aucune parole détectée », aucun `.srt` ; US-012 critère 1 – renommée « TCD – épisode 2 » : `TCD – épisode 2.srt`
  - Tests : unitaire : « segments vides ou de silence écartés », « aucune réplique : aucun fichier », « nom du .srt qui suit la vidéo » ; `video_rename` reste vert ; scénarios `@manuel` « Vidéo enregistrée sans voix… », « Une minute de silence… »
- [x] **T78 – Caler le début de chaque réplique sur le premier mot dit (DTW de whisper)** · US-012 (décidé par la personne le 2026-12-09 : .srt décalé de −3,2 à +1,4 s, car whisper ne date ses segments que sur une grille de 1 à 2 s)
  - Objectif : la transcription active le calage mot par mot de whisper-rs (`WhisperContextParameters::dtw_parameters`, préréglage du modèle small, `set_token_timestamps`) ; le début de chaque réplique est l'instant `t_dtw` du premier mot réel du segment (jetons spéciaux et ponctuation ignorés), repli sur le début du segment si aucun mot n'est daté ; fin et découpage inchangés ; aucun décalage fixe
  - Dépend de : T40
  - Fichiers : à modifier : `src-tauri/src/features/captions/infrastructure/whisper_transcriber.rs`, au besoin `src-tauri/src/features/captions/domain/caption_cues.rs` · à créer : au besoin une règle pure du début de segment
  - Vérification : vidéo du 2026-12-09 13 h 04 (78,5 s) : débuts à 0,6 s près de la première parole là où le texte est juste (1,45 ; 5,10 ; 57,15 ; 61,0 s) ; temps de transcription au plus 1,2 × l'actuel
  - Tests : unitaire : « début = premier mot daté », « jetons spéciaux ignorés », « repli sur le début du segment » ; suite verte

## Choix faits par Pulse

- T37 · modèle gardé dans `%LOCALAPPDATA%\Wouzz\models\` plutôt que dans le dossier d'installation (prévu par `docs/technical.md`) · Autre possibilité : dossier d'installation · Raison : il n'est pas inscriptible sans droits d'administrateur ; `docs/technical.md` sera mis à jour.
- T39 · téléchargement par WinHTTP et empreinte par CNG (fonctionnalités du crate `windows` déjà présent) · Autre possibilité : un crate HTTP (`ureq`) et un crate de hachage (`sha2`) · Raison : aucune bibliothèque de plus.

## Points d'attention

| Risque | Tâche | Ce qu'on prévoit |
|---|---|---|
| Transcription plus lente que la vidéo | T37 | mesure de trois modèles d'abord ; si aucun ne tient le seuil, arrêt et question à la personne |
| whisper invente du texte sur les silences | T40 | écarter les segments sans parole (probabilité de silence, énergie de la voix) ; scénario de la minute de silence |
| Règle de mémoire « 100 % local : aucun envoi réseau » | T39 | un téléchargement en lecture, décidé dans la spec ; proposer de mettre à jour la mémoire du projet à la fin de l'US |
| Fichier du modèle de plusieurs centaines de Mo sur un disque lent | T39 | écriture par blocs dans un fichier temporaire, remplacement d'un coup |
| La compilation de whisper.cpp alourdit chaque `cargo test` | T37 | compilée une fois puis en cache ; noté au journal si le temps double |

## Journal

> Une ligne par événement (règles de réalisation) : tâche enregistrée, plan validé ou modifié, correction, annulation, test groupé. La remarque est obligatoire pour un mode autonome, un test reporté ou non concluant, une relecture absente ou un constat laissé sans correction.

| Date | Tâche | Commit | Remarque (écart, limite connue, idée pour plus tard) |
|---|---|---|---|
| 2026-12-07 | — | — | plan validé ; avertissements gardés : T37 (12 fichiers), T38 (4), T39 (8), T40 (4) |
| 2026-12-07 | T37 | — | plan modifié : votre décision, un seul modèle téléchargé pour le développement, `ggml-small-q5_1.bin` (≈ 190 Mo) ; la mesure ne porte que sur lui (8 min transcrites en 8 min au plus) ; s'il ne tient pas le seuil, arrêt et question |
| 2026-12-07 | T37 | — | plan modifié : votre décision, la mesure de performance se fait sur 1 min de voix (1 min transcrite en 1 min au plus) au lieu de 8 min |
| 2026-12-07 | T37 | feat(T37): écrit le .srt de la voix à côté de la vidéo | mode autonome · test reporté · rythme rapide · relecture de l'US à la fin ; mesure : `ggml-small-q5_1.bin`, 60 s de voix de synthèse française transcrites en 6,3 à 6,7 s (0,10 à 0,11 du temps réel, seuil tenu) ; écarts : copie de la voix branchée dans `frame_writer.rs` avant le mélange (`voice_feed.rs` et `finish.rs` intacts), `screen_recorder.rs`, `audio_start.rs`, `shared_recording.rs` modifiés, `whisper-rs` =0.16.0 ajouté (13 paquets) ; piège : `set_abort_callback_safe` de whisper-rs 0.16.0 exige un `Box<dyn FnMut() -> bool>` ; choix à confirmer : modèle absent → aucun .srt en silence jusqu'à T39, « Enregistrer sans voix » sans son du PC → aucun .srt, durée minimale de 1 s qui cède devant l'absence de chevauchement ; whisper.cpp compilé en 47 s ; 14 tests, 1 mesure ignorée, suite verte (lib 166) |
| 2026-12-07 | T38 | feat(T38): suit et annule la transcription dans la fenêtre de fin | mode autonome · test reporté · rythme rapide · relecture de l'US à la fin ; écarts : `captions/jobs.rs` créé, `finished_video.rs`, `finish.rs`, `finish_commands.rs`, `lib.rs` modifiés ; choix à confirmer : fermer la fenêtre de fin n'annule pas la transcription (le .srt arrive quand même), textes « Transcription annulée » et « Sous-titres créés », file d'attente affichée « Transcription… 0 % » ; limite : états « aucune parole » et « échec » sans texte jusqu'à T40 ; copies .pcm résiduelles effacées au lancement ; 7 tests Rust, 6 vitest, suites vertes (lib 166, vitest 59) |
| 2026-12-07 | T39 | feat(T39): télécharge le modèle à la première coche | mode autonome · test reporté · rythme rapide · relecture de l'US à la fin ; écarts : `sha256.rs` et `winhttp_source.rs` créés (fichier trop long sinon), api, composite et container React en plus, `lib.rs` modifié, 2 features de `windows` ajoutées (aucune bibliothèque) ; choix à confirmer : taille annoncée « environ 190 Mo », case décochée tant que le modèle n'est pas posé, modèle « présent » = taille exacte (empreinte vérifiée au téléchargement seulement), case sauvegardée décochée au lancement si le modèle a disparu, fenêtre fermée = téléchargement arrêté ; limite : téléchargement HTTPS réel jamais exécuté (adaptateur prouvé sur un serveur local), aucun vitest pour la fenêtre ; mémoire à mettre à jour : exception au 100 % local ; 10 tests d'intégration verts, clippy, fmt, check propres, vitest 59 |
| 2026-12-07 | T40 | feat(T40): dit « Aucune parole détectée » et renomme le .srt avec la vidéo | mode autonome · test reporté · rythme rapide · relecture de l'US à la fin ; écarts : `video_rename.rs` intact (il valide seulement le nom), renommage du .srt dans `finish_commands.rs`, `finish.rs`, `jobs.rs` ; filtre du silence dans `whisper_transcriber.rs` ; `mod.rs`, `finish-api.ts` modifiés ; choix à confirmer : seuil de silence 0,6 (défaut de whisper.cpp), état « écriture impossible (disque plein ?) » distinct de l'échec de transcription, un .srt existant du nouveau nom n'est jamais écrasé ; limite : seuil non mesuré sur une vraie minute de silence ; 7 tests Rust, 2 vitest, suites vertes (lib 166, vitest 61) |
| 2026-12-07 | US-012 | fix(US-012): affiche « Aucune parole détectée » sans voix et protège les .srt | examen de l'US : relecture ⛔ (critère 3 en partie), vérification ❓ ; 8 constats corrigés en 2 lots du fixer ; laissés : import de `recording.css` par `captions` (défaut antérieur, aussi dans camera et onboarding), `*.srt.tmp` après un arrêt brutal ; mémoire « 100 % local » à compléter en fin de série ; vitesse mesurée 0,83 contre 0,10 en T37, à refaire au test groupé ; fiche SMOKE-TEST écrite |
| 2026-12-09 | US-012 | e435355 | test groupé conforme sur l'installeur du 2026-12-09 (12:41) : premier téléchargement réel du modèle réussi, transcription d'une minute sous la durée de la vidéo, silence sans phrase inventée ; 5 choix faits par Pulse gardés ; fiche mise à jour (interrupteurs du panneau) |
| 2026-12-09 | T78 | feat(T78): cale le début de chaque réplique sur le premier mot dit | décidé par la personne après le test groupé (US-013 : sous-titres « en retard ») ; cause prouvée : whisper ne date ses segments que sur une grille de 1 à 2 s (écart −3,2 à +1,4 s), notre chaîne n'ajoute rien ; DTW de whisper-rs (`DtwModelPreset::Small`, 128 Mo) + `set_token_timestamps`, début = `t_dtw` du premier mot réel, repli sur le début du segment ; mesure sur la vidéo réelle de 78,5 s : débuts à +0,08 à +0,58 s de la parole, transcription 6,0 s (inchangée) ; sonde `#[ignore]` gardée (chemins par variables d'environnement) ; limite : préréglage DTW lié au modèle small ; 4 tests, suites vertes (lib 348, vitest 181) |
| 2026-12-09 | T78 | (vérification) | vérifié par la personne en mode dev : sous-titres à l'heure dans la version sous-titrée |
