# US-006 – Retrouver la vidéo à la fin – mouzz-windows

> Généré automatiquement à partir de `aidd_docs/tasks/enregistrer-une-video/PLAN-SPEC-US-006-retrouver-la-video-a-la-fin.md`. Retour au sommaire : [index.md](../index.md).
> Groupe : enregistrer-une-video · Priorité : Indispensable

### T20 – Voir sa vidéo à l'arrêt, l'ouvrir ou la retrouver dans son dossier

Statut : ✅ terminée · US-006

> à l'arrêt d'un enregistrement, la fenêtre de fin s'ouvre en haut au centre : « Finalisation de la vidéo… » tant que le fichier s'écrit, puis le nom, la durée, « Ouvrir », « Afficher dans le dossier » ; « Fermer » ou Échap la ferment ; une vidéo supprimée entre-temps est signalée

- ⚠️ Action de votre part : Tests : US-006-1, « Vidéo supprimée entre-temps : « Ouvrir » le dit clairement » (intégration) ; « Arrêt d'un enregistrement de 4 min 12 s… », « « Ouvrir » : la vidéo se lit dans le lecteur de Windows », « « Afficher dans le dossier »… », « Vidéo encore en finalisation : boutons inactifs » sont `@manuel`
- [x] 🔵 Réaliser
  ```
  /pulse:implement US-006 T20
  ```
- [x] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T20
  ```
- [x] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-006 T20`

🧪 Ce que vous vérifierez : US-006 critère 1 – arrêter un enregistrement de 4 min 12 s : « 2026-12-06 14-32.mp4 · 4 min 12 s » ; « Ouvrir » lit la vidéo dans le lecteur de Windows ; « Afficher dans le dossier » ouvre l'Explorateur sur `Vidéos\Wouzz`, la vidéo sélectionnée ; reproduit `docs/design/maquettes/US-006-retrouver-la-video-a-la-fin/retenue/` : états prête, finalisation, introuvable, sur 1366 × 768 à 150 %
📄 Fichiers concernés : à créer : `src-tauri/src/features/recording/finish.rs`, `src-tauri/src/features/recording/domain/finished_video.rs`, `src-tauri/src/features/recording/infrastructure/finish_window.rs`, `src/app/finish/finish.tsx`, `src/features/recording/ui/` (containers `finish`, `use-finished-video`, composites `finish-*`, elements), `src/shared/lib/finish-api.ts`, `src-tauri/tests/video_finish.rs` · à modifier : `src-tauri/src/lib.rs`, `src/main.tsx`, `src-tauri/src/features/recording/mod.rs`, `src-tauri/src/features/recording/session.rs`, `src-tauri/src/features/recording/recording_service.rs`, `src-tauri/src/features/recording/infrastructure/control_windows.rs`, `src-tauri/src/features/recording/infrastructure/mic_warning_window.rs`, `src-tauri/src/features/settings/infrastructure/onboarding_window.rs`, `src-tauri/capabilities/default.json`, `src/features/recording/ui/recording.css`

### T21 – Renommer sa vidéo au clavier, sans jamais la perdre ni en écraser une autre

Statut : ✅ terminée · US-006

> le nom est un champ, sélectionné à l'ouverture ; Entrée, « Renommer » ou la perte du focus renomment ; un nom vide, déjà pris ou interdit est refusé avec la raison sous le champ, la vidéo garde son ancien nom

- [x] 🔵 Réaliser
  ```
  /pulse:implement US-006 T21
  ```
- [x] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T21
  ```
- [x] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-006 T21`

🧪 Ce que vous vérifierez : US-006 critère 2 – taper « TCD – épisode 1 », Entrée : le fichier s'appelle « TCD – épisode 1.mp4 » ; US-006 critère 3 – « TCD : épisode 1 », « Ventes/2026 », un nom déjà pris, un nom vide : message, ancien nom gardé ; reproduit les états d'erreur et « renommée » de la maquette retenue
📄 Fichiers concernés : à créer : `src-tauri/src/features/recording/domain/video_rename.rs`, `src-tauri/src/features/recording/infrastructure/video_move.rs`, `src/features/recording/ui/composites/rename-field.tsx` · à modifier : `src-tauri/src/features/recording/finish.rs`, `src-tauri/src/features/recording/domain/finished_video.rs`, `src-tauri/src/features/recording/infrastructure/finish_window.rs`, `src-tauri/src/features/recording/mod.rs`, `src-tauri/src/lib.rs`, `src-tauri/tests/video_finish.rs`, `src/shared/lib/finish-api.ts`, `src/features/recording/ui/` (containers, composites, elements ; `elements/video-name.tsx` supprimé)

### T22 – Mettre en ligne la première version

Statut : ✅ terminée · US-006

> construire l'installeur `Wouzz_0.1.0_x64-setup.exe` et l'installer sur un PC Windows 11 : de l'installation au premier enregistrement en moins de 2 minutes (définition de la première version du PRD)

- ⚠️ Avant : terminer les tâches de toutes les US Indispensables (voir [index.md](../index.md)).
- ⚠️ Action de votre part : Tests : aucun (vérification manuelle de la première version)
- [x] 🔵 Mettre en ligne
  ```
  /pulse:deploy
  ```

🧪 Ce que vous vérifierez : US-006 critère 1 – sur le PC, installer, choisir « Tutoriel », lancer un enregistrement d'un clic, l'arrêter : la fenêtre de fin montre la vidéo, qui contient l'anneau, les clics, les touches et la voix ; chronomètre : moins de 2 minutes
📄 Fichiers concernés : à modifier : `src-tauri/tauri.conf.json`

## Fin de US-006

- ⚪ Contrôle de sécurité rapide : `/pulse:security rapide` (ou l'audit complet : `/pulse:security`)
- ⚪ Erreurs rouges dans le code : `/pulse:auto-fix`
- ⚪ Lancer les tests automatiques (s'il y en a) : `/pulse:test`
- ⚪ Vérifier que la mémoire du projet est à jour : `/pulse:memory actualiser`
