# US-005 – Ajouter la voix du micro – mouzz-windows

> Généré automatiquement à partir de `aidd_docs/tasks/enregistrer-une-video/PLAN-SPEC-US-005-ajouter-la-voix-du-micro.md`. Retour au sommaire : [index.md](../index.md).
> Groupe : enregistrer-une-video · Priorité : Indispensable

### T14 – Entendre sa voix dans la vidéo, synchronisée avec l'image

Statut : ✅ terminée · US-005

> le micro par défaut de Windows est enregistré dans la vidéo MP4, sur la même horloge que l'image ; aucun décalage, même après 30 minutes

- [x] 🔵 Réaliser
  ```
  /pulse:implement US-005 T14
  ```
- [x] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T14
  ```
- [x] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-005 T14`

🧪 Ce que vous vérifierez : US-005 critère 1 – dire « Je clique sur Insertion » en cliquant : dans la vidéo, la voix et l'onde du clic arrivent ensemble ; US-005 critère 4 – à la fin d'un enregistrement de 30 minutes, « top » et clic arrivent ensemble
📄 Fichiers concernés : à créer : `src-tauri/src/features/recording/domain/av_clock.rs`, `src-tauri/src/features/recording/infrastructure/microphone.rs`, `src-tauri/tests/av_clock.rs`, `src-tauri/src/features/recording/voice_feed.rs`, `src-tauri/src/features/recording/infrastructure/video_encoding.rs` · à modifier : `src-tauri/src/features/recording/infrastructure/screen_recorder.rs`, `src-tauri/src/features/recording/mod.rs`, `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock`

### T15 – Être averti sans micro ou sans accès, et pouvoir enregistrer sans voix

Statut : ✅ terminée · US-005

> avant le compte à rebours, sans micro : « Aucun micro trouvé » avec « Enregistrer sans voix » et « Annuler » ; accès refusé : l'explication, « Ouvrir les paramètres du micro », « Enregistrer sans voix », « Annuler » ; la fenêtre n'est jamais dans la vidéo

- ⚠️ Action de votre part : Tests : aucun (rythme rapide : « Aucun micro branché : avertissement, puis enregistrement sans voix », « Aucun micro branché, « Annuler » : rien ne démarre », « Accès au micro refusé dans Windows : explication et lien vers les paramètres » sont `@manuel`)
- [x] 🔵 Réaliser
  ```
  /pulse:implement US-005 T15
  ```
- [x] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T15
  ```
- [x] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-005 T15`

🧪 Ce que vous vérifierez : US-005 critère 2 – micro débranché, « Démarrer » : avertissement ; « Enregistrer sans voix » : vidéo muette ; « Annuler » : aucune vidéo ; US-005 critère 3 – micro bloqué dans les paramètres de confidentialité : explication ; le bouton ouvre la page du micro des paramètres de Windows
📄 Fichiers concernés : à créer : `src/app/mic-warning/mic-warning.tsx`, `src/features/recording/ui/composites/mic-warning-dialog.tsx`, `src/features/recording/ui/containers/mic-warning.tsx`, `src/features/recording/ui/containers/mic-warning.test.tsx`, `src-tauri/src/features/recording/microphone_gate.rs`, `src-tauri/src/features/recording/infrastructure/mic_warning_window.rs`, `src-tauri/tests/mic_choice.rs` · à modifier : `src-tauri/src/features/recording/mod.rs`, `src-tauri/src/lib.rs`, `src-tauri/src/features/recording/infrastructure/microphone.rs`, `src-tauri/src/features/recording/session.rs`, `src-tauri/src/features/recording/infrastructure/screen_recorder.rs`, `src-tauri/src/features/recording/recording_service.rs`, `src-tauri/src/features/recording/infrastructure/control_windows.rs`, `src-tauri/src/features/tray/recording_actions.rs`, `src-tauri/capabilities/default.json`, `src/shared/lib/recording-api.ts`, `src/main.tsx`

### T16 – Voir si la voix est enregistrée, et garder la vidéo si le micro se débranche

Statut : ✅ terminée · US-005

> l'icône du micro de la barre est barrée quand la vidéo est sans voix ; un micro débranché en cours : l'image continue, la suite est muette, une notification Windows le signale

- ⚠️ Action de votre part : Tests : aucun (rythme rapide : « Micro débranché au bout de 2 minutes : la vidéo continue, muette ensuite », « Voyant du micro : barré quand la vidéo est sans voix » sont `@manuel`)
- [x] 🔵 Réaliser
  ```
  /pulse:implement US-005 T16
  ```
- [x] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T16
  ```
- [x] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-005 T16`

🧪 Ce que vous vérifierez : US-005 critère 1 – débrancher le micro-casque à la 2e minute, continuer 1 minute : notification, vidéo de 3 minutes, voix pendant les 2 premières, icône barrée ensuite ; reproduit l'icône du micro de `docs/design/maquettes/US-004-enregistrer-l-ecran-avec-les-effets/retenue/` (normale et `est-coupe`)
📄 Fichiers concernés : à créer : `src-tauri/src/features/recording/infrastructure/microphone_probe.rs`, `src-tauri/tests/microphone_lost.rs`, `src/features/recording/ui/composites/recording-pill.test.tsx`, `src/features/recording/ui/containers/recording-bar.test.tsx` · à modifier : `src-tauri/src/features/recording/infrastructure/microphone.rs`, `src-tauri/src/features/recording/mod.rs`, `src/features/recording/ui/composites/recording-pill.tsx`, `src/features/recording/ui/containers/recording-bar.tsx`, `src/shared/lib/recording-api.ts`, `src-tauri/src/features/recording/voice_feed.rs`, `src-tauri/src/features/recording/domain/av_clock.rs`, `src-tauri/src/features/recording/domain/notice.rs`, `src-tauri/src/features/recording/infrastructure/screen_recorder.rs`, `src-tauri/src/features/recording/session.rs`, `src-tauri/src/features/recording/shared_recording.rs`, `src-tauri/src/features/recording/recording_service.rs`, `src-tauri/src/features/recording/capture_watch.rs`, `src-tauri/src/features/recording/infrastructure/control_windows.rs`, `src-tauri/src/lib.rs`

## Fin de US-005

- 🔵 Mettre la nouvelle version en ligne (une fois la première version en ligne) : `/pulse:deploy`
- ⚪ Contrôle de sécurité rapide : `/pulse:security rapide` (ou l'audit complet : `/pulse:security`)
- ⚪ Erreurs rouges dans le code : `/pulse:auto-fix`
- ⚪ Lancer les tests automatiques (s'il y en a) : `/pulse:test`
- ⚪ Vérifier que la mémoire du projet est à jour : `/pulse:memory actualiser`
