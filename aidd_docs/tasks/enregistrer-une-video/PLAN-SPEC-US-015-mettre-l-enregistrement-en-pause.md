# Plan – Wouzz – US-015 Mettre l'enregistrement en pause

> Produit par `/pulse:plan` le 2026-12-07 à partir de `SPEC-US-015-mettre-l-enregistrement-en-pause.md` (même dossier, verrouillée) et de `docs/technical.md`.
> La spec dit **ce que** l'utilisateur obtient ; ce plan décide **comment** le construire (« Conception technique »), puis le découpe en tâches.
> Un plan par spec, donc par user story. Numéros de tâche uniques dans tout le projet : ce plan reprend après le plus grand `Tn` des autres plans de `aidd_docs/tasks/`.
> La tâche « Mettre en ligne la première version » figure uniquement dans le plan de la **dernière US Indispensable du parcours** (`docs/user-stories.md`).
> Statuts : `[ ]` à faire · `[~]` en cours · `[x]` terminé : c'est le tableau de suivi des tâches.
> Une tâche qui attend une décision de la personne porte la sous-ligne facultative `En pause : Q<n> (votre décision)`.
> Chaque tâche est petite (une seule chose visible à tester) et livre de la valeur (découpage vertical).

## Vue d'ensemble

- **US** : US-015 – Mettre l'enregistrement en pause · **Groupe** : Enregistrer une vidéo · **Priorité** : Essentiel
- **Tâches** : 2 (T32 à T33)
- **S'appuie sur** : US-004 (état de l'enregistrement, barre, compte à rebours, menu, Ctrl + Maj + R), US-005 et US-014 (voie du son sur l'horloge commune, T30 et T31), US-006 (fenêtre de fin)
- **Statut** : validé le 2026-12-07
- **Envoi** : local
- **En parallèle avec** : aucune

## Ordre des tâches

```mermaid
flowchart LR
    T32[T32 – Pause et reprise depuis la barre] --> T33[T33 – Menu, Ctrl + Maj + R, compte à rebours]
```

## Avant de commencer

- rien

## Conception technique

> D'après « Pile retenue », « Organisation des fichiers », « Données et contrôle d'accès » et « Secrets et variables d'environnement » de `docs/technical.md` : y renvoyer plutôt que les recopier.

### Pile et services

| Élément | Choix | Pourquoi (en une phrase) |
|---|---|---|
| Pile | Cœur Rust : un état « en pause » de l'enregistrement ; l'horloge commune `AvClock` retire la durée de chaque pause des positions de l'image et du son ; les images et le son reçus pendant la pause sont jetés. Barre en React (pilule de US-004) | La vidéo reste continue et synchronisée sans montage après coup. |
| Données | aucune donnée nouvelle : la durée des pauses vit en mémoire pendant l'enregistrement | — |
| Services externes | aucun | 100 % local. |

### Écrans

| Écran de la spec | Adresse | Public ou réservé | Référencement (écran public) |
|---|---|---|---|
| La barre d'enregistrement, enrichie | fenêtre de contrôle « barre » existante (présentation : sans objet) | réservé (jamais dans la vidéo) | sans objet |
| Menu de l'icône | menu natif existant | réservé | sans objet |

Maquette : `docs/design/maquettes/US-004-enregistrer-l-ecran-avec-les-effets/retenue/` (bouton « Pause » au style du bouton « Arrêter ») · Design : `docs/design.md` (§ 9, ambre = alerte, jamais rouge pour REC)

### Données

#### Enregistrement

**Stockée** : en mémoire pendant l'enregistrement

| Champ | Type | Obligatoire | Contrainte |
|---|---|---|---|
| état | prêt, compte à rebours, en cours, en pause, reprise (compte à rebours), arrêt | oui | transitions permises seulement (domaine) |
| durée des pauses | somme des pauses, en unités de l'horloge commune | oui | retirée des positions de l'image et du son |
| chrono | durée enregistrée hors pauses | oui | figé en pause |

**Contrôle d'accès vérifié** : sans objet (données sur le PC du créateur seulement)

### Où chaque règle est vérifiée

| Règle de la spec | Où (base / serveur ; navigateur en plus) |
|---|---|
| Rien de la pause dans la vidéo | cœur Rust (images et paquets son jetés pendant la pause) |
| 🔒 Durée = temps hors pauses ; son synchronisé après reprise | cœur Rust (`AvClock`, décalage des pauses) |
| Transitions permises (pause seulement en cours, reprise seulement en pause) | cœur Rust (`RecordingState`) |
| Chrono figé, « PAUSE » visible | barre (état reçu du cœur) |
| Ctrl + Maj + R en pause : arrêt | cœur Rust (action du raccourci) |

### Sécurité

- **Secrets** : aucun
- **Formulaires** : aucun
- **Checklist** : S8 (aucune nouvelle bibliothèque) ; S9 (rien n'est capté dans la vidéo pendant la pause) ; règle propre au projet : la barre et le compte à rebours n'apparaissent jamais dans la vidéo

### Arbitrages

- **Ce que ce changement peut casser** : la synchronisation de la voix et du son du PC (positions décalées après chaque pause) ; l'arrêt (depuis la pause) ; les tests `av_clock`, `capture_ended`, `disk_full`, `microphone_lost` et les tests vitest de la barre, qui restent verts ; nouveaux tests d'intégration de la pause.
- **Autre façon envisagée** : enregistrer une vidéo par segment puis les recoller ; écartée : recoller un MP4 demande un outil de plus et un temps d'attente à l'arrêt.

### Fichiers

Organisation générale : voir « Organisation des fichiers » dans `docs/technical.md`.

| Fichier | À créer / à modifier | Rôle |
|---|---|---|
| `src-tauri/src/features/recording/domain/recording_state.rs` | à modifier | états « en pause » et « reprise », transitions permises |
| `src-tauri/src/features/recording/domain/av_clock.rs` | à modifier | début et fin de pause : la durée des pauses est retirée des positions de l'image et du son |
| `src-tauri/src/features/recording/session.rs` | à modifier | pause et reprise de la session : images et son jetés pendant la pause |
| `src-tauri/src/features/recording/mod.rs` | à modifier | commandes « pause » et « reprendre » pour la barre ; état envoyé à la barre |
| `src-tauri/tests/pause.rs` | à créer | tests d'intégration : durée hors pauses, son synchronisé après reprise, arrêt depuis la pause |
| `src/features/recording/ui/composites/recording-pill.tsx` | à modifier | bouton « Pause » / « Reprendre », état « PAUSE » (voyant ambre fixe, chrono figé) |
| `src/shared/lib/recording-api.ts` | à modifier | commandes et état de pause |
| `src-tauri/src/features/tray/menu_items.rs` | à modifier | « Mettre en pause » / « Reprendre » pendant un enregistrement |
| `src-tauri/src/features/tray/recording_actions.rs` | à modifier | actions du menu et Ctrl + Maj + R en pause (arrêt) ; compte à rebours à la reprise |

Classes et patrons de conception : `RecordingState` (machine à états existante, deux états de plus) · `AvClock` (décalage des pauses)

### Cas limites et états à couvrir

| Cas | Ce que vit la personne | Tâche | Preuve |
|---|---|---|---|
| Plusieurs pauses dans un enregistrement | durée = somme des parties ; son calé | T32 | test d'intégration « deux pauses : durée hors pauses, son calé » |
| Pause pendant le compte à rebours du démarrage | impossible : le bouton n'est pas encore là | T32 | @manuel |
| Arrêt pendant la pause | vidéo jusqu'à l'instant de la pause | T32 | test d'intégration « arrêt depuis la pause » · @manuel |
| Disque plein pendant la pause | rien n'est écrit pendant la pause ; la règle du disque plein s'applique à la reprise | T32 | test existant `disk_full` vert |
| Micro débranché pendant la pause | à la reprise, même règle que US-005 (suite muette, notification) | T32 | @manuel |
| Double clic rapide sur « Pause » | une seule pause, puis « Reprendre » | T32 | @manuel |
| Ctrl + Maj + R pendant le compte à rebours de reprise | l'enregistrement s'arrête, vidéo jusqu'à la pause | T33 | @manuel |

## Tâches

> US terminée quand : la barre et le menu mettent en pause et reprennent ; la vidéo ne contient rien des pauses, dure le temps enregistré et reste synchronisée ; en pause, « PAUSE » et le chrono figé sont clairs.

- [x] **T32 – Mettre en pause et reprendre depuis la barre, sans rien de la pause dans la vidéo** · US-015
  - Objectif : bouton « Pause » dans la barre ; en pause : voyant ambre fixe, « PAUSE », chrono figé, bouton « Reprendre » ; la vidéo ne contient rien de la pause, dure le temps hors pauses, son calé ; « Arrêter » en pause donne la vidéo jusqu'à la pause
  - Dépend de : T31
  - Fichiers : à créer : `src-tauri/tests/pause.rs` · à modifier : `src-tauri/src/features/recording/domain/recording_state.rs`, `src-tauri/src/features/recording/domain/av_clock.rs`, `src-tauri/src/features/recording/session.rs`, `src-tauri/src/features/recording/mod.rs`, `src/features/recording/ui/composites/recording-pill.tsx`, `src/shared/lib/recording-api.ts`
  - Vérification : US-015 critère 1 – pause pendant le chargement d'un classeur : la vidéo passe directement au classeur ouvert, rien n'est entendu de la pause ; 2 min + 1 min de pause + 1 min : vidéo de 3 min, voix calée ; US-015 critère 2 – « Arrêter » en pause à 03:40 : vidéo de 3 min 40 s ; US-015 critère 3 – « PAUSE », voyant ambre fixe, chrono figé ; reproduit le style de la pilule retenue
  - Tests : intégration : « Deux pauses : la durée est celle hors pauses », « Son calé après une reprise », « Arrêt depuis la pause : vidéo jusqu'à la pause » ; les tests `av_clock`, `capture_ended`, `disk_full`, `microphone_lost` et vitest de la barre restent verts
  - Attention : la pilule ne change pas de largeur entre « REC » et « PAUSE » (note de la maquette retenue) ; avec « Réduire les animations », le voyant reste fixe dans les deux états

- [x] **T33 – Mettre en pause depuis le menu de l'icône, arrêter par Ctrl + Maj + R, reprendre après 3 secondes** · US-015
  - Objectif : le menu de l'icône propose « Mettre en pause » ou « Reprendre » pendant un enregistrement ; Ctrl + Maj + R en pause arrête ; « Reprendre » lance un compte à rebours de 3 secondes, absent de la vidéo
  - Dépend de : T32
  - Fichiers : à modifier : `src-tauri/src/features/tray/menu_items.rs`, `src-tauri/src/features/tray/recording_actions.rs`, `src-tauri/src/features/recording/mod.rs`
  - Vérification : US-015 critère 1 – barre cachée : « Mettre en pause » depuis le menu, puis « Reprendre » : compte à rebours « 3 », « 2 », « 1 », absent de la vidéo ; US-015 critère 2 – Ctrl + Maj + R en pause à 03:40 : vidéo de 3 min 40 s
  - Tests : aucun (rythme rapide : comportement visible, scénarios `@manuel`)

## Points d'attention

| Risque | Tâche | Ce qu'on prévoit |
|---|---|---|
| Désynchronisation du son après une reprise | T32 | décalage des pauses porté par l'horloge commune, prouvé par un test d'intégration |
| L'encodeur attend des données sur chaque piste pendant la pause | T32 | aucune donnée n'est envoyée pendant la pause ; les positions reprennent là où elles s'étaient arrêtées (vérifié par le test « son calé ») |

## Journal

> Une ligne par événement (règles de réalisation) : tâche enregistrée, plan validé ou modifié, correction, annulation, test groupé. La remarque est obligatoire pour un mode autonome, un test reporté ou non concluant, une relecture absente ou un constat laissé sans correction.

| Date | Tâche | Commit | Remarque (écart, limite connue, idée pour plus tard) |
|---|---|---|---|
| 2026-12-07 | — | — | plan validé ; avertissement gardé : T32 (7 fichiers dont les tests) |
| 2026-12-07 | T32 | feat(T32): met l'enregistrement en pause depuis la barre | mode autonome · test reporté · rythme rapide · relecture de l'US à la fin ; écarts : `recorded_time.rs`, `qpc.rs`, `audio_start.rs`, `recording_pause.rs`, `pill-button.tsx` créés, `av_clock_pause.rs` et `pause_stop.rs` en plus de `pause.rs` ; `audio_mix.rs`, `voice_feed.rs`, `frame_writer.rs`, `screen_recorder.rs`, `system_sound.rs`, `control_windows.rs`, `tray/mod.rs`, `lib.rs`, `Cargo.toml` (feature `Win32_System_Performance`) modifiés ; choix à confirmer : disque plein pendant la pause → arrêt aussitôt, vidéo gardée jusqu'à la pause (au lieu d'attendre la reprise) ; limites : image après une pause par le tampon CPU (coût à observer), voix muette calée à 20 ms près après une pause ; 7 tests d'intégration, 5 vitest, suites vertes (lib 152, vitest 46) |
| 2026-12-07 | T33 | feat(T33): met en pause depuis le menu et reprend après 3 secondes | mode autonome · test reporté · rythme rapide · relecture de l'US à la fin ; écarts : `finish_window.rs` corrigé (`set_pause` manquant : la barre ne recevait pas `pause-state` en vrai, défaut de T32), `control_windows.rs` (compte à rebours partagé), `session.rs`, `shared_recording.rs`, `recording_service.rs`, `recording_pause.rs`, `tray/mod.rs` modifiés, `pause_resume.rs` créé ; choix à confirmer : entrée « Mettre en pause » toujours présente, grisée hors enregistrement ; limite : second « Reprendre » pendant le compte à rebours ignoré sans retour ; 1 test unitaire, 1 d'intégration, suite verte (lib 153) |
| 2026-12-07 | US-015 | fix(US-015): stabilise le compte à rebours de reprise et la pilule | correction : 1 Moyenne et 5 Basse de la relecture de l'US ; `countdown_window.rs` et `window_placement.rs` créés, étiquette `resume-countdown` (capability et `main.tsx`), garde `ResumingGuard`, REC et PAUSE superposés, infobulle « en pause », `pick_voice` ; suite verte (lib 153, vitest 46) ; test `voice_unavailable` instable (1 échec sur 3 en relance seule), à examiner |
| 2026-12-07 | US-015 | fix(US-015): ferme le compte à rebours de reprise à l'arrêt | 2e cycle : relecture de contrôle (`resume-countdown` non fermé à l'arrêt) ; appuis raccourci, menu, Pause et Reprendre attendus 20 ms au plus pendant un coup d'œil de surveillance (même défaut que 8697980) ; suite verte (lib 156, vitest 46) ; US prête au test groupé |
| 2026-12-09 | US-015 | e435355 | test groupé conforme sur l'installeur du 2026-12-09 (12:41) ; la pause passe par la barre et le panneau de l'icône (le menu ne la propose plus depuis US-027 à US-029) ; disque plein en pause : arrêt aussitôt, gardé |
