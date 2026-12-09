# Plan – Wouzz – US-014 Ajouter le son du PC

> Produit par `/pulse:plan` le 2026-12-07 à partir de `SPEC-US-014-ajouter-le-son-du-pc.md` (même dossier, verrouillée) et de `docs/technical.md`.
> La spec dit **ce que** l'utilisateur obtient ; ce plan décide **comment** le construire (« Conception technique »), puis le découpe en tâches.
> Un plan par spec, donc par user story. Numéros de tâche uniques dans tout le projet : ce plan reprend après le plus grand `Tn` des autres plans de `aidd_docs/tasks/`.
> La tâche « Mettre en ligne la première version » figure uniquement dans le plan de la **dernière US Indispensable du parcours** (`docs/user-stories.md`).
> Statuts : `[ ]` à faire · `[~]` en cours · `[x]` terminé : c'est le tableau de suivi des tâches.
> Une tâche qui attend une décision de la personne porte la sous-ligne facultative `En pause : Q<n> (votre décision)`.
> Chaque tâche est petite (une seule chose visible à tester) et livre de la valeur (découpage vertical).

## Vue d'ensemble

- **US** : US-014 – Ajouter le son du PC · **Groupe** : Enregistrer une vidéo · **Priorité** : Essentiel
- **Tâches** : 2 (T30 à T31)
- **S'appuie sur** : US-005 (voix sur l'horloge commune, silence de remplacement, voyant du micro, « Enregistrer sans voix »), US-004 (encodeur MP4, barre d'enregistrement, notifications)
- **Statut** : validé le 2026-12-07
- **Envoi** : local
- **En parallèle avec** : aucune

## Ordre des tâches

```mermaid
flowchart LR
    T30[T30 – Son du PC mélangé à la voix] --> T31[T31 – Voyant, sans voix, sans sortie son]
```

## Avant de commencer

- rien

## Conception technique

> D'après « Pile retenue », « Organisation des fichiers », « Données et contrôle d'accès » et « Secrets et variables d'environnement » de `docs/technical.md` : y renvoyer plutôt que les recopier.

### Pile et services

| Élément | Choix | Pourquoi (en une phrase) |
|---|---|---|
| Pile | Cœur Rust ; son du PC capté par WASAPI en mode « loopback » sur la sortie par défaut (`wasapi` 0.28, déjà dans la pile), sur son propre fil, comme le micro ; mélange avec la voix dans le cœur, sur l'horloge commune `AvClock`, avant l'unique piste AAC de la vidéo | Aucune bibliothèque de plus ; une seule piste son, lisible partout. |
| Données | aucune donnée gardée hors de la vidéo ; la case vit en mémoire, décochée à chaque lancement | — |
| Services externes | aucun | 100 % local. |

### Écrans

| Écran de la spec | Adresse | Public ou réservé | Référencement (écran public) |
|---|---|---|---|
| La case « Son du PC » | menu de l'icône près de l'horloge (présentation : sans objet) | réservé (PC du créateur) | sans objet |
| Voyant du son du PC | barre d'enregistrement existante (US-004, US-005) | réservé | sans objet |

Maquette : aucune · Design : `docs/design.md` (icônes de la barre d'enregistrement)

### Données

#### Piste son de la vidéo

**Stockée** : dans la vidéo MP4 seulement (`Vidéos\Wouzz\`)

| Champ | Type | Obligatoire | Contrainte |
|---|---|---|---|
| voix | paquets 48 kHz stéréo 16 bits, horodatés | non | absente si « Enregistrer sans voix » |
| son du PC | paquets de la sortie par défaut, convertis par Windows en 48 kHz stéréo 16 bits, horodatés | non | seulement si la case est cochée au démarrage |
| mélange | somme des deux, son du PC à environ 0,5 quand la voix parle, sans saturation | oui si au moins une source | silence aux instants où aucune source n'a de paquet |

#### Case « Son du PC »

**Stockée** : en mémoire ; décochée à chaque lancement ; lue au démarrage de chaque enregistrement

**Contrôle d'accès vérifié** : sans objet (données sur le PC du créateur seulement)

### Où chaque règle est vérifiée

| Règle de la spec | Où (base / serveur ; navigateur en plus) |
|---|---|
| 🔒 Son du PC synchronisé avec l'image et la voix | cœur Rust (`AvClock`, mêmes instants QPC que la voix) |
| Son du PC baissé quand la voix parle, sans saturer | cœur Rust (domaine `AudioMix`) |
| Case lue au démarrage seulement | cœur Rust (session d'enregistrement) |
| Sans sortie son : voix seule + notification | cœur Rust (ouverture du loopback, `Notifier`) |

### Sécurité

- **Secrets** : aucun
- **Formulaires** : aucun
- **Checklist** : S8 (aucune nouvelle bibliothèque) ; S9 (son du PC décoché par défaut, capté seulement pendant un enregistrement, sans fichier à part ni envoi réseau) ; S11 (notification sans nom de périphérique brut ni code d'erreur)

### Arbitrages

- **Ce que ce changement peut casser** : la voix et sa synchronisation (le mélange passe entre la voix et l'encodeur) ; une vidéo sans voix (piste son créée si le son du PC est coché). Les tests d'intégration existants `av_clock`, `microphone_lost` et `voice_unavailable` restent verts ; les nouveaux tests du mélange le prouvent.
- **Autre façon envisagée** : deux pistes son séparées dans le MP4 ; écartée : la plupart des lecteurs et des sites n'en jouent qu'une, le son du PC serait perdu.

### Fichiers

Organisation générale : voir « Organisation des fichiers » dans `docs/technical.md`.

| Fichier | À créer / à modifier | Rôle |
|---|---|---|
| `src-tauri/src/features/recording/domain/audio_mix.rs` | à créer | mélange de deux sources sur l'horloge commune : somme, baisse du son du PC quand la voix parle, limite sans saturation, silence pour les trous |
| `src-tauri/src/features/recording/infrastructure/system_sound.rs` | à créer | son du PC par WASAPI loopback sur son propre fil (port `Microphone` réutilisé) |
| `src-tauri/src/features/recording/voice_feed.rs` | à modifier | la voie du son reçoit une ou deux sources et passe par le mélange |
| `src-tauri/src/features/recording/infrastructure/screen_recorder.rs` | à modifier | ouvre le son du PC si la case est cochée ; piste son créée si au moins une source |
| `src-tauri/src/features/tray/menu_items.rs` | à modifier | case « Son du PC », décochée au lancement ; « au prochain enregistrement » pendant un enregistrement |
| `src-tauri/src/features/tray/mod.rs` | à modifier | état de la case, lu au démarrage de l'enregistrement |
| `src-tauri/tests/audio_mix.rs` | à créer | tests d'intégration du mélange avec des doublures (synchronisation, baisse, silence) |
| `src-tauri/src/features/recording/domain/notice.rs` | à modifier | « Le son du PC n'a pas pu être capté » |
| `src/features/recording/ui/composites/recording-pill.tsx` | à modifier | icône de haut-parleur quand le son du PC est enregistré |
| `src/shared/lib/recording-api.ts` | à modifier | état « son du PC enregistré » reçu du cœur |

Classes et patrons de conception : `AudioMix` (domaine, valeurs pures) · `SystemSound` (adaptateur du port `Microphone`, comme le micro WASAPI)

### Cas limites et états à couvrir

| Cas | Ce que vit la personne | Tâche | Preuve |
|---|---|---|---|
| Aucun son joué pendant tout l'enregistrement (le loopback n'envoie rien) | vidéo valide, voix intacte | T30 | test d'intégration « silence quand le son du PC ne livre rien » · @manuel |
| Son du PC et voix forts en même temps | pas de grésillement (saturation) | T30 | test d'intégration « somme limitée » |
| 30 minutes avec une vidéo montrée | son calé sur l'image | T30 | test d'intégration « synchronisation sur 30 min » · @manuel |
| Case cochée pendant un enregistrement | vaut pour le suivant ; le menu le dit | T31 | @manuel |
| Aucun micro, « Enregistrer sans voix », case cochée | la vidéo a le son du PC | T31 | @manuel |
| Aucune sortie son | voix seule, notification | T31 | @manuel |
| Casque débranché pendant l'enregistrement (sortie qui change) | la suite du son du PC est muette, la voix continue | T31 | @manuel |

## Tâches

> US terminée quand : « Son du PC » coché, la vidéo fait entendre la voix et le son du PC, calés sur l'image, la voix restant compréhensible ; décoché (par défaut), rien du PC n'y entre.

- [x] **T30 – Cocher « Son du PC » et l'entendre dans la vidéo, mélangé à la voix** · US-014
  - Objectif : la case « Son du PC » du menu de l'icône, décochée au lancement ; cochée au démarrage, la vidéo contient le son du PC mélangé à la voix, baissé quand elle parle, calé sur l'image ; décochée, rien du PC n'y entre
  - Dépend de : — (T14 à T16 terminées)
  - Fichiers : à créer : `src-tauri/src/features/recording/domain/audio_mix.rs`, `src-tauri/src/features/recording/infrastructure/system_sound.rs`, `src-tauri/tests/audio_mix.rs` · à modifier : `src-tauri/src/features/recording/voice_feed.rs`, `src-tauri/src/features/recording/infrastructure/screen_recorder.rs`, `src-tauri/src/features/tray/menu_items.rs`, `src-tauri/src/features/tray/mod.rs`
  - Vérification : US-014 critère 1 – case cochée, alerte Outlook en parlant : voix et sonnerie dans la vidéo, voix compréhensible ; US-014 critère 2 – décochée : voix seule ; relance : décochée ; US-014 critère 3 – case cochée, 2 min sans son : vidéo valide, voix intacte
  - Tests : intégration (doublures) : « Son du PC et voix mélangés sur l'horloge commune », « Son du PC baissé quand la voix parle », « Somme limitée, sans saturation », « Silence quand le son du PC ne livre rien » ; les tests `av_clock`, `microphone_lost`, `voice_unavailable` restent verts
  - Attention : le loopback WASAPI ne livre aucun paquet quand rien ne joue : la voie du son ne doit jamais attendre ce paquet (silence de remplacement, comme pour le micro perdu)

- [x] **T31 – Voir le son du PC dans la barre, et l'enregistrer sans voix ou sans sortie son** · US-014
  - Objectif : icône de haut-parleur dans la barre d'enregistrement ; case changée pendant un enregistrement : « au prochain enregistrement » ; « Enregistrer sans voix » garde le son du PC ; sans sortie son : voix seule et notification
  - Dépend de : T30
  - Fichiers : à modifier : `src-tauri/src/features/recording/infrastructure/screen_recorder.rs`, `src-tauri/src/features/recording/domain/notice.rs`, `src-tauri/src/features/tray/menu_items.rs`, `src/features/recording/ui/composites/recording-pill.tsx`, `src/shared/lib/recording-api.ts`
  - Vérification : US-014 critère 1 – barre d'enregistrement : icône de haut-parleur ; sans micro, « Enregistrer sans voix » : la sonnerie s'entend ; US-014 critère 2 – case cochée en cours : « au prochain enregistrement », vidéo en cours sans son du PC ; US-014 critère 3 – sans haut-parleur ni casque : notification, voix seule
  - Tests : aucun (rythme rapide : comportement visible, scénarios `@manuel`) ; les tests vitest de `recording-pill` restent verts

## Points d'attention

| Risque | Tâche | Ce qu'on prévoit |
|---|---|---|
| Écho : avec des haut-parleurs, le micro capte aussi le son du PC | T30 | limite connue, notée au journal ; un casque l'évite (à dire dans la fiche de test) |
| Désynchronisation entre deux sources aux horloges différentes | T30 | chaque paquet placé par son instant QPC sur `AvClock`, comme la voix ; test sur 30 minutes simulées |

## Journal

> Une ligne par événement (règles de réalisation) : tâche enregistrée, plan validé ou modifié, correction, annulation, test groupé. La remarque est obligatoire pour un mode autonome, un test reporté ou non concluant, une relecture absente ou un constat laissé sans correction.

| Date | Tâche | Commit | Remarque (écart, limite connue, idée pour plus tard) |
|---|---|---|---|
| 2026-12-07 | — | — | plan validé ; avertissements gardés : T30 (7 fichiers dont les tests) et T31 (5 fichiers) |
| 2026-12-07 | T30 | feat(T30): mélange le son du PC à la voix dans la vidéo | mode autonome · test reporté · rythme rapide · relecture de l'US à la fin ; écarts : mélange par un `MixingSink` enveloppant l'encodeur (`voice_feed.rs` intact), 17 fichiers au lieu de 7 (`mixing_sink.rs`, `system_sound_option.rs` créés ; `av_clock.rs`, `microphone.rs`, `frame_writer.rs`, `shared_recording.rs`, `lib.rs` modifiés) ; choix à confirmer : son du PC capté seulement si le micro s'ouvre (cas sans voix en T31), seuil de voix ≈ -30 dBFS, gain 0,5, maintien 300 ms, limiteur doux à 80 % ; limite : loopback réel à écouter au test groupé, écho avec haut-parleurs ; 6 tests d'intégration, suite verte (lib 142) |
| 2026-12-07 | T31 | feat(T31): montre le son du PC dans la barre, sans voix ou sans sortie son | mode autonome · test reporté · rythme rapide · relecture de l'US à la fin ; écarts : `silent_voice.rs` créé (voix muette pour « Enregistrer sans voix »), `session.rs`, `recording_service.rs`, `control_windows.rs`, `finish_window.rs`, `recording_actions.rs`, `recording-bar.tsx` modifiés ; choix à confirmer : micro voulu mais en échec avec la case cochée → son du PC non capté (seule « Micro indisponible » part) ; limite : `recording_service.rs` à ~317 lignes (déjà > 300 avant), encodeur qui refuse l'audio laisse l'icône ; 3 tests d'intégration, 2 vitest, suites vertes (lib 143, vitest 41) |
| 2026-12-07 | US-014 | fix(US-014): garde le son du PC sans micro et clarifie la voix muette | correction : 5 Moyenne et 1 Basse de la relecture de l'US ; constat 7 (ouvertures successives, jusqu'à 10 s si un pilote tarde) écarté ; voix muette par `VoiceFeed::run_silent` (`silent_voice.rs` supprimé), `SystemSoundState::of` dans le domaine, `recording_watches.rs` créé ; suite verte (lib 148) |
| 2026-12-07 | US-014 | docs(US-014): relecture de contrôle | relecture de contrôle ✅ ; 3 Basse écartés (nom de paramètre, deux tests de bord) ; US prête au test groupé |
| 2026-12-09 | US-014 | e435355 | test groupé conforme sur l'installeur du 2026-12-09 (12:41) ; réglages du mélange gardés (gain 0,5 quand la voix parle, seuil ≈ -30 dBFS) ; fiche mise à jour : « Son du PC » est un interrupteur du panneau de l'icône |
