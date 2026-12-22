# US-039 – Exporter la vidéo selon un profil – mouzz-windows

> Généré automatiquement à partir de `aidd_docs/tasks/enregistrer-une-video/PLAN-SPEC-US-039-exporter-la-video-selon-un-profil.md`. Retour au sommaire : [index.md](../index.md).
> Groupe : enregistrer-une-video · Priorité : Essentiel

### T97 – Exporter la vidéo en « YouTube » depuis la fenêtre de fin

Statut : ✅ terminée · US-039

> « Exporter… » crée « <nom> (YouTube).mp4 » avec le `ffmpeg` déjà installé, montre « Export YouTube… 45 % » et s'annule.

- ⚠️ Action de votre part : Tests : « Export réussi : l'original n'a pas changé », "Second export « YouTube » : le premier n'est pas écrasé" (US-039-1), « Export annulé à 30 % : aucun fichier à moitié écrit » (intégration) ; « Export « YouTube » : un second fichier apparaît, lisible et synchronisé », « Outil déjà installé et utilisable : l'export part aussitôt » (@manuel)
- [x] 🔵 Réaliser
  ```
  /pulse:implement US-039 T97
  ```
- [x] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T97
  ```
- [x] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-039 T97`

🧪 Ce que vous vérifierez : US-039 critère 1 – un second MP4 apparaît, lisible, avec la voix synchronisée · critère 3 – « Annuler » à 30 % : aucun fichier « (YouTube) » ne reste
📄 Fichiers concernés : à créer : `src-tauri/src/features/export/mod.rs`, `src-tauri/src/features/export/domain/export_profile.rs`, `src-tauri/src/features/export/domain/export_name.rs`, `src-tauri/src/features/export/domain/ffmpeg_arguments.rs`, `src-tauri/src/features/export/infrastructure/ffmpeg_locator.rs`, `src-tauri/src/features/export/infrastructure/ffmpeg_process.rs`, `src-tauri/src/features/export/infrastructure/export_video.rs`, `src-tauri/src/features/export/infrastructure/export_commands.rs`, `src/shared/lib/export-api.ts`, `src/features/recording/ui/containers/use-export.ts`, `src-tauri/tests/export_video.rs`, `src-tauri/src/features/export/export_jobs.rs`, `src/features/recording/ui/composites/video-export.ts` · à modifier : `src-tauri/src/features/recording/infrastructure/finish_window.rs`, `src-tauri/src/features/recording/infrastructure/subtitled_commands.rs`, `src-tauri/src/features/captions/subtitled_versions.rs`, `src/features/recording/ui/containers/use-finished-video.ts`, `src-tauri/src/lib.rs`, `src-tauri/Cargo.toml`, `src/features/recording/ui/composites/finish-actions.tsx`, `src/features/recording/ui/composites/finish-status.tsx`, `src/features/recording/ui/composites/finish-card.tsx`, `src/features/recording/ui/containers/finish.tsx`

### T98 – Choisir le profil et la vidéo à exporter

Statut : ✅ terminée · US-039

> « Exporter… » ouvre la liste des cinq profils, le dernier utilisé présélectionné ; « Vidéo d'origine » ou « Version sous-titrée » se choisit quand les deux existent.

- ⚠️ Action de votre part : Tests : « Vidéo plus petite que 720p : elle n'est pas agrandie » (intégration) ; « Profil « Léger » : le fichier est plus petit et l'écran reste lisible », « Profil « Archive » : aucune différence visible avec l'original », « Profil « Formation en ligne » : une vidéo 1080p passe en 720p », « Profil « Réseaux sociaux » : la vidéo est acceptée par LinkedIn », « Dernier export en « Archive » : « Archive » est présélectionné », « Les deux existent : la version sous-titrée est exportée », « Pas de version sous-titrée : aucun choix à faire » (@manuel)
- [x] 🔵 Réaliser
  ```
  /pulse:implement US-039 T98
  ```
- [x] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T98
  ```
- [x] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-039 T98`

🧪 Ce que vous vérifierez : US-039 critère 1 – chaque profil donne son fichier ; « Formation en ligne » donne du 720p ; la version sous-titrée exportée montre les sous-titres
📄 Fichiers concernés : à créer : `src-tauri/src/features/export/infrastructure/export_window.rs`, `src/app/export-choice/export-choice.tsx`, `src/features/export/ui/containers/export-choice.tsx`, `src/features/export/ui/composites/profile-list.tsx`, `src-tauri/src/features/export/domain/export_choice.rs`, `src-tauri/src/features/export/infrastructure/export_error.rs`, `src/features/export/ui/composites/export-choice-dialog.tsx`, `src/features/export/ui/containers/export-choice.test.tsx` · à modifier : `src-tauri/src/features/export/export_jobs.rs`, `src-tauri/src/features/export/mod.rs`, `src-tauri/src/features/export/infrastructure/export_video.rs`, `src-tauri/src/features/recording/infrastructure/control_windows.rs`, `src-tauri/src/features/recording/infrastructure/finish_window.rs`, `src-tauri/src/features/settings/mod.rs`, `src/main.tsx`, `src/features/recording/ui/containers/use-export.ts`, `src/features/recording/ui/composites/video-export.ts`, `src/features/recording/ui/composites/finish-actions.tsx`, `src/features/recording/ui/composites/finish-status.tsx`, `src-tauri/src/features/export/domain/export_profile.rs`, `src-tauri/src/features/export/domain/ffmpeg_arguments.rs`, `src-tauri/src/features/export/infrastructure/export_commands.rs`, `src-tauri/src/features/settings/domain/settings.rs`, `src-tauri/capabilities/default.json`, `src-tauri/src/lib.rs`, `src/shared/lib/export-api.ts`, `src-tauri/tests/export_video.rs`

### T99 – Télécharger l'outil d'export s'il manque

Statut : ✅ terminée · US-039

> sans `ffmpeg` utilisable, la fenêtre annonce FFmpeg, sa licence GPL, son éditeur et sa taille ; après accord, elle le télécharge une fois, puis l'export démarre.

- ⚠️ Action de votre part : Tests : « Outil installé mais incomplet : Wouzz ne le reprend pas », « Fichier reçu différent de celui attendu : refusé et effacé » (intégration, sécurité) ; « Aucun outil : le téléchargement est annoncé avec sa taille », « PC hors ligne : un message, aucun fichier » (@manuel)
- [x] 🔵 Réaliser
  ```
  /pulse:implement US-039 T99
  ```
- [x] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T99
  ```
- [x] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-039 T99`

🧪 Ce que vous vérifierez : US-039 critère 2 – `ffmpeg` ignoré par la variable de développement : l'annonce s'affiche, rien ne part avant « Télécharger », puis l'export aboutit ; au second export, plus de téléchargement
📄 Fichiers concernés : à créer : `src-tauri/src/features/export/infrastructure/ffmpeg_download.rs`, `src-tauri/src/features/export/infrastructure/ffmpeg_archive.rs`, `src-tauri/src/features/export/infrastructure/export_tool_window.rs`, `src/features/export/ui/composites/export-tool-dialog.tsx`, `src/shared/ui/progress-bar.tsx`, `src-tauri/tests/ffmpeg_download.rs` · à modifier : `src-tauri/src/features/export/infrastructure/export_error.rs`, `src-tauri/src/features/export/mod.rs`, `src-tauri/src/lib.rs`, `src-tauri/capabilities/default.json`, `src/features/captions/ui/composites/caption-model-dialog.tsx`, `src/features/export/ui/containers/export-choice.test.tsx`, `src-tauri/src/features/export/infrastructure/ffmpeg_locator.rs`, `src-tauri/src/features/export/infrastructure/export_window.rs`, `src-tauri/src/features/export/infrastructure/export_commands.rs`, `src/features/export/ui/containers/export-choice.tsx`, `src/shared/lib/export-api.ts`, `docs/technical.md`

### T100 – Comparer les poids, confirmer la fermeture et expliquer les échecs

Statut : ✅ terminée · US-039

> à la fin, « 95 Mo au lieu de 310 Mo » ; fermer pendant un export demande confirmation ; disque plein ou vidéo supprimée : un message clair.

- ⚠️ Action de votre part : Tests : « Vidéo supprimée avant l'export : un message le dit » (intégration) ; « Export terminé : le poids est comparé », « Échap pendant l'export : une confirmation est demandée », « Disque plein pendant l'export : un message clair » (@manuel)
- [x] 🔵 Réaliser
  ```
  /pulse:implement US-039 T100
  ```
- [x] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T100
  ```
- [x] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-039 T100`

🧪 Ce que vous vérifierez : US-039 critère 3 – Échap et Alt + F4 pendant un export : une question, l'export continue ; vidéo supprimée : message · critère 1 – poids comparés à la fin
📄 Fichiers concernés : à créer : `src/features/recording/ui/composites/export-close-dialog.tsx`, `src/features/recording/ui/composites/export-notice.tsx`, `src/features/recording/ui/composites/finish-notices.tsx`, `src/features/recording/ui/composites/format-weight.ts`, `src/features/recording/ui/composites/format-weight.test.ts`, `src/features/recording/ui/containers/finish-export.test.tsx` · à modifier : `src-tauri/src/features/export/infrastructure/export_video.rs`, `src-tauri/src/features/export/infrastructure/export_commands.rs`, `src-tauri/src/features/export/infrastructure/export_error.rs`, `src-tauri/src/features/export/infrastructure/export_window.rs`, `src-tauri/src/features/export/export_jobs.rs`, `src-tauri/src/features/recording/infrastructure/finish_commands.rs`, `src-tauri/src/lib.rs`, `src/features/export/ui/composites/export-choice-dialog.tsx`, `src/features/export/ui/containers/export-choice.tsx`, `src/features/export/ui/containers/export-choice.test.tsx`, `src/features/recording/ui/composites/finish-card.tsx`, `src/features/recording/ui/composites/video-export.ts`, `src/features/recording/ui/containers/use-export.ts`, `src/features/recording/ui/containers/finish.tsx`, `src/features/recording/ui/composites/finish-status.tsx`, `src/shared/lib/export-api.ts`, `src-tauri/tests/export_video.rs`

## Fin de US-039

- 🔵 Mettre la nouvelle version en ligne (une fois la première version en ligne) : `/pulse:deploy`
- ⚪ Contrôle de sécurité rapide : `/pulse:security rapide` (ou l'audit complet : `/pulse:security`)
- ⚪ Erreurs rouges dans le code : `/pulse:auto-fix`
- ⚪ Lancer les tests automatiques (s'il y en a) : `/pulse:test`
- ⚪ Vérifier que la mémoire du projet est à jour : `/pulse:memory actualiser`
