# US-004 – Enregistrer l'écran avec les effets – mouzz-windows

> Généré automatiquement à partir de `aidd_docs/tasks/enregistrer-une-video/PLAN-SPEC-US-004-enregistrer-l-ecran-avec-les-effets.md`. Retour au sommaire : [index.md](../index.md).
> Groupe : enregistrer-une-video · Priorité : Indispensable

### T10 – Enregistrer l'écran du curseur en MP4 depuis le menu de l'icône

Statut : ✅ terminée · US-004

> « Démarrer l'enregistrement » puis « Arrêter l'enregistrement » dans le menu de l'icône produisent `Vidéos\Wouzz\AAAA-MM-JJ HH-MM.mp4`, en 1080p à 30 i/s, de l'écran où était le curseur, avec l'anneau, les clics et les touches ; jamais d'écrasement

- [x] 🔵 Réaliser
  ```
  /pulse:implement US-004 T10
  ```
- [x] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T10
  ```
- [x] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-004 T10`

🧪 Ce que vous vérifierez : US-004 critère 1 – enregistrer 1 minute avec clics et Ctrl + T, ouvrir le MP4 : 1920 × 1080, anneau, ondes et « Ctrl + T » visibles ; US-004 critère 4 – curseur sur le second écran au démarrage : c'est lui qui est enregistré
📄 Fichiers concernés : à créer : `src-tauri/src/features/recording/mod.rs`, `src-tauri/src/features/recording/session.rs`, `src-tauri/src/features/recording/domain/video_naming.rs`, `src-tauri/src/features/recording/domain/video_format.rs`, `src-tauri/src/features/recording/domain/recording_state.rs`, `src-tauri/src/features/recording/infrastructure/screen_recorder.rs`, `src-tauri/src/features/recording/infrastructure/frame_scaler.rs`, `src-tauri/src/features/recording/infrastructure/system_context.rs`, `src-tauri/src/features/recording/infrastructure/video_folder.rs`, `src-tauri/src/features/tray/menu_protection.rs`, `src-tauri/tests/video_naming.rs` · à modifier : `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock`, `src-tauri/src/features/tray/mod.rs`, `src-tauri/src/lib.rs`

### T11 – Voir le compte à rebours et la barre d'enregistrement, jamais dans la vidéo

Statut : ✅ terminée · US-004

> après « Démarrer », 3-2-1 au centre de l'écran, puis la pilule (poignée, voyant violet qui pulse, REC, chrono, micro, Arrêter) en haut au centre, déplaçable ; « Arrêter » arrête ; ni le compte à rebours, ni la pilule, ni le menu ne sont dans la vidéo

- ⚠️ Action de votre part : Tests : aucun (rythme rapide : « Barre d'enregistrement et menu de l'icône ouverts pendant l'enregistrement : absents de la vidéo », « Compte à rebours : il n'apparaît pas dans la vidéo » sont `@manuel`)
- [x] 🔵 Réaliser
  ```
  /pulse:implement US-004 T11
  ```
- [x] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T11
  ```
- [x] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-004 T11`

🧪 Ce que vous vérifierez : US-004 critère 2 – enregistrer en ouvrant le menu et en déplaçant la pilule : la vidéo ne montre ni la pilule ni le menu, mais l'anneau et les clics ; reproduit `docs/design/maquettes/US-004-enregistrer-l-ecran-avec-les-effets/retenue/` : zones pilule, compte à rebours, infobulle et focus d'Arrêter, sur fond clair et sombre
📄 Fichiers concernés : à créer : `src/app/recording-bar/recording-bar.tsx`, `src/app/recording-bar/countdown.tsx`, `src/app/recording-bar/recording-bar.css`, `src-tauri/src/features/recording/infrastructure/control_windows.rs` · à modifier : `src/main.tsx`, `src-tauri/src/lib.rs`, `src-tauri/capabilities/default.json`, `src-tauri/src/features/recording/mod.rs`, `src-tauri/src/features/recording/session.rs`, `src-tauri/src/features/tray/mod.rs`, `src-tauri/tests/video_naming.rs`

### T12 – Démarrer et arrêter par Ctrl + Maj + R, quitter sans rien perdre, garder les proportions

Statut : ✅ terminée · US-004

> Ctrl + Maj + R démarre ou arrête ; « Quitter Wouzz » pendant un enregistrement l'arrête et garde la vidéo ; un écran qui n'est pas en 16:9 garde ses proportions à 1080 px de haut

- ⚠️ Action de votre part : Tests : aucun (rythme rapide : « Ctrl + Maj + R : démarre, puis arrête l'enregistrement », « Arrêt depuis le menu de l'icône », « Quitter Wouzz pendant un enregistrement : la vidéo est gardée », « Écran de 1920 × 1200 : la vidéo garde ses proportions », « Enregistrement de 4 minutes : une vidéo MP4 en 1080p avec l'anneau, les clics et les touches », « Deux écrans, curseur sur le second : c'est le second écran qui est enregistré » sont `@manuel`)
- [x] 🔵 Réaliser
  ```
  /pulse:implement US-004 T12
  ```
- [x] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T12
  ```
- [x] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-004 T12`

🧪 Ce que vous vérifierez : US-004 critère 1 – Ctrl + Maj + R, 10 s, Ctrl + Maj + R : vidéo de 10 s ; « Quitter Wouzz » après 1 minute : vidéo lisible jusqu'au bout ; sur un écran 1920 × 1200 : vidéo 1728 × 1080
📄 Fichiers concernés : à créer : `src-tauri/src/features/input/infrastructure/hotkey.rs` · à modifier : `src-tauri/src/features/tray/mod.rs`, `src-tauri/src/features/recording/domain/video_format.rs`, `src-tauri/src/features/input/mod.rs`, `src-tauri/src/lib.rs`, `src-tauri/src/features/recording/mod.rs`, `src-tauri/src/features/recording/session.rs`, `src-tauri/src/features/recording/infrastructure/system_context.rs`, `src-tauri/src/features/recording/infrastructure/screen_recorder.rs`, `src-tauri/src/features/recording/infrastructure/control_windows.rs`, `src-tauri/tests/video_naming.rs`

### T13 – Arrêter proprement quand le disque est plein, et prévenir

Statut : ✅ terminée · US-004

> sous le seuil d'espace libre, l'enregistrement ne démarre pas, ou s'arrête en gardant une vidéo lisible ; une notification Windows l'explique

- [x] 🔵 Réaliser
  ```
  /pulse:implement US-004 T13
  ```
- [x] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T13
  ```
- [x] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-004 T13`

🧪 Ce que vous vérifierez : US-004 critère 3 – avec un seuil abaissé pour le test (variable de développement documentée), l'enregistrement s'arrête, la vidéo se lit jusqu'au bout, la notification s'affiche ; seuil au-dessus de l'espace libre : rien ne démarre
📄 Fichiers concernés : à créer : `src-tauri/src/features/recording/infrastructure/disk_space.rs`, `src-tauri/tests/disk_full.rs`, `src-tauri/src/features/recording/domain/notice.rs`, `src-tauri/src/features/recording/disk_guard.rs`, `src-tauri/src/features/recording/infrastructure/toast_notifier.rs` · à modifier : `src-tauri/src/features/recording/domain/recording_state.rs`, `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock`, `src-tauri/src/lib.rs`, `src-tauri/src/features/recording/mod.rs`, `src-tauri/src/features/recording/session.rs`, `src-tauri/src/features/recording/infrastructure/video_folder.rs`, `src-tauri/src/features/tray/mod.rs`, `docs/technical.md`

### T75 – Prévenir quand un enregistrement ne démarre pas

Statut : ✅ terminée · US-004 (correction du test groupé, 2026-12-09)

> un échec au démarrage (dossier, écran, encodeur, capture) ne laisse plus seulement une infobulle : une notification Windows « L'enregistrement n'a pas pu démarrer » le dit, avec la cause en mots simples

- [x] 🔵 Réaliser
  ```
  /pulse:implement US-004 T75
  ```
- [x] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T75
  ```
- [x] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-004 T75`

🧪 Ce que vous vérifierez : dossier Vidéos inaccessible : notification
📄 Fichiers concernés : à modifier : `src-tauri/src/features/tray/recording_actions.rs`, `src-tauri/src/features/recording/domain/notice.rs`, `src-tauri/src/features/recording/recording_service.rs`, `src-tauri/src/features/recording/mod.rs` · à créer : `src-tauri/src/features/recording/domain/start_failure.rs`, `src-tauri/src/features/recording/start_failure.rs`

## Fin de US-004

- 🔵 Mettre la nouvelle version en ligne (une fois la première version en ligne) : `/pulse:deploy`
- ⚪ Contrôle de sécurité rapide : `/pulse:security rapide` (ou l'audit complet : `/pulse:security`)
- ⚪ Erreurs rouges dans le code : `/pulse:auto-fix`
- ⚪ Lancer les tests automatiques (s'il y en a) : `/pulse:test`
- ⚪ Vérifier que la mémoire du projet est à jour : `/pulse:memory actualiser`
