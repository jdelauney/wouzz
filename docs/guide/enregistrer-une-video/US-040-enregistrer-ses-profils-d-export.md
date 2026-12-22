# US-040 – Enregistrer ses profils d'export – mouzz-windows

> Généré automatiquement à partir de `aidd_docs/tasks/enregistrer-une-video/PLAN-SPEC-US-040-enregistrer-ses-profils-d-export.md`. Retour au sommaire : [index.md](../index.md).
> Groupe : enregistrer-une-video · Priorité : Essentiel

### T101 – Personnaliser un profil et l'enregistrer

Statut : ✅ terminée · US-040

> « Personnaliser » ouvre les réglages sous la liste ; le créateur exporte une fois avec, ou les enregistre sous un nom et les retrouve aux exports suivants.

- ⚠️ Action de votre part : Tests : « Nom refusé : un message, rien d'écrasé », « 20 profils personnels : le 21e est refusé » (intégration) ; "« YouTube » réduit à 720p et enregistré : « Formation interne » est proposé", « Wouzz relancé : le profil est toujours là », « Export avec un profil personnel : la vidéo porte son nom », « Réglages non enregistrés : ils servent une seule fois » (@manuel)
- [x] 🔵 Réaliser
  ```
  /pulse:implement US-040 T101
  ```
- [x] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T101
  ```
- [x] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-040 T101`

🧪 Ce que vous vérifierez : US-040 critère 1 – « YouTube » passé en 720p, enregistré sous « Formation interne », proposé après une relance · critère 2 – nom vide ou déjà pris : message, rien d'écrasé
📄 Fichiers concernés : à créer : `src-tauri/src/features/export/domain/export_profile_book.rs`, `src-tauri/src/features/export/domain/profile_settings.rs`, `src-tauri/src/features/export/infrastructure/export_profiles_store.rs`, `src-tauri/src/features/export/infrastructure/export_profile_commands.rs`, `src/features/export/ui/containers/use-profile-editor.ts`, `src/features/export/ui/composites/profile-settings.tsx`, `src-tauri/tests/export_profiles.rs` · à modifier : `src-tauri/src/features/export/domain/export_profile.rs`, `src-tauri/src/features/export/domain/ffmpeg_arguments.rs`, `src-tauri/src/features/export/infrastructure/export_commands.rs`, `src-tauri/src/lib.rs`, `src/features/export/ui/containers/export-choice.tsx`, `src/features/export/ui/composites/profile-list.tsx`, `src/shared/lib/export-api.ts`, `docs/technical.md`

### T102 – Mettre à jour, renommer et supprimer un profil personnel

Statut : ✅ terminée · US-040

> un profil personnel se met à jour, se renomme dans la liste et se supprime après confirmation ; un profil fourni ne propose rien de tout cela.

- ⚠️ Action de votre part : Tests : "« YouTube » : ni suppression ni modification", "Dernier profil utilisé supprimé : « YouTube » est présélectionné" (US-040-3, intégration) ; "« Mettre à jour » : le profil garde les nouveaux réglages", "« Formation interne » renommé « Intranet » : la liste suit", « Suppression confirmée : le profil disparaît, les vidéos restent » (@manuel)
- [x] 🔵 Réaliser
  ```
  /pulse:implement US-040 T102
  ```
- [x] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T102
  ```
- [x] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-040 T102`

🧪 Ce que vous vérifierez : US-040 critère 3 – « YouTube » ne se renomme ni ne se supprime ; « Intranet » supprimé après confirmation, ses vidéos restent
📄 Fichiers concernés : à créer : `src/features/export/ui/composites/profile-row.tsx`, `src/features/export/ui/containers/use-profiles.ts` · à modifier : `src-tauri/src/features/export/domain/export_profile_book.rs`, `src-tauri/src/features/export/infrastructure/export_commands.rs`, `src-tauri/src/lib.rs`, `src/features/export/ui/composites/profile-list.tsx`, `src/features/export/ui/containers/export-choice.tsx`, `src/shared/lib/export-api.ts`, `src-tauri/tests/export_profiles.rs`

### T103 – Exporter sous une limite de poids

Statut : ✅ terminée · US-040

> « Taille maximale » exporte sous la limite saisie en Mo, préremplie la fois suivante ; un profil personnel peut porter une limite.

- ⚠️ Action de votre part : Tests : « Limite de 25 Mo : le fichier pèse 25 Mo au plus », « Limite trop basse : refusée avant l'export » (intégration) ; « Limite mal saisie : un message, l'export ne part pas », « Dernière limite de 25 Mo : elle est préremplie » (@manuel)
- [x] 🔵 Réaliser
  ```
  /pulse:implement US-040 T103
  ```
- [x] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T103
  ```
- [x] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-040 T103`

🧪 Ce que vous vérifierez : US-040 critère 4 – 25 Mo : le fichier pèse 25 000 000 octets au plus ; 1 Mo pour une longue vidéo : refus avant l'export, aucun fichier
📄 Fichiers concernés : à créer : `src-tauri/src/features/export/domain/weight_limit.rs`, `src-tauri/src/features/export/infrastructure/limited_export.rs`, `src-tauri/src/features/export/infrastructure/encode_run.rs`, `src-tauri/src/features/export/infrastructure/pass_logs.rs`, `src/features/export/ui/composites/weight-limit-input.tsx`, `src/features/export/ui/containers/use-weight-limit.ts`, `src/features/export/ui/containers/use-choice-window.ts`, `src-tauri/tests/export_weight_limit.rs` · à modifier : `src-tauri/src/features/export/domain/export_profile.rs`, `src-tauri/src/features/export/domain/ffmpeg_arguments.rs`, `src-tauri/src/features/export/infrastructure/export_video.rs`, `src-tauri/src/features/export/infrastructure/export_commands.rs`, `src-tauri/src/features/settings/domain/settings.rs`, `src/features/export/ui/composites/profile-settings.tsx`, `src/features/export/ui/composites/profile-list.tsx`, `src/features/export/ui/containers/export-choice.tsx`, `src/shared/lib/export-api.ts`

## Fin de US-040

- 🔵 Mettre la nouvelle version en ligne (une fois la première version en ligne) : `/pulse:deploy`
- ⚪ Contrôle de sécurité rapide : `/pulse:security rapide` (ou l'audit complet : `/pulse:security`)
- ⚪ Erreurs rouges dans le code : `/pulse:auto-fix`
- ⚪ Lancer les tests automatiques (s'il y en a) : `/pulse:test`
- ⚪ Vérifier que la mémoire du projet est à jour : `/pulse:memory actualiser`
