# US-015 – Mettre l'enregistrement en pause – mouzz-windows

> Généré automatiquement à partir de `aidd_docs/tasks/enregistrer-une-video/PLAN-SPEC-US-015-mettre-l-enregistrement-en-pause.md`. Retour au sommaire : [index.md](../index.md).
> Groupe : enregistrer-une-video · Priorité : Essentiel

### T32 – Mettre en pause et reprendre depuis la barre, sans rien de la pause dans la vidéo

Statut : ⬜ à faire · US-015

> bouton « Pause » dans la barre ; en pause : voyant ambre fixe, « PAUSE », chrono figé, bouton « Reprendre » ; la vidéo ne contient rien de la pause, dure le temps hors pauses, son calé ; « Arrêter » en pause donne la vidéo jusqu'à la pause

- [ ] 🔵 Réaliser
  ```
  /pulse:implement US-015 T32
  ```
- [ ] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T32
  ```
- [ ] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-015 T32`

🧪 Ce que vous vérifierez : US-015 critère 1 – pause pendant le chargement d'un classeur : la vidéo passe directement au classeur ouvert, rien n'est entendu de la pause ; 2 min + 1 min de pause + 1 min : vidéo de 3 min, voix calée ; US-015 critère 2 – « Arrêter » en pause à 03:40 : vidéo de 3 min 40 s ; US-015 critère 3 – « PAUSE », voyant ambre fixe, chrono figé ; reproduit le style de la pilule retenue
📄 Fichiers concernés : à créer : `src-tauri/tests/pause.rs` · à modifier : `src-tauri/src/features/recording/domain/recording_state.rs`, `src-tauri/src/features/recording/domain/av_clock.rs`, `src-tauri/src/features/recording/session.rs`, `src-tauri/src/features/recording/mod.rs`, `src/features/recording/ui/composites/recording-pill.tsx`, `src/shared/lib/recording-api.ts`

### T33 – Mettre en pause depuis le menu de l'icône, arrêter par Ctrl + Maj + R, reprendre après 3 secondes

Statut : ⬜ à faire · US-015

> le menu de l'icône propose « Mettre en pause » ou « Reprendre » pendant un enregistrement ; Ctrl + Maj + R en pause arrête ; « Reprendre » lance un compte à rebours de 3 secondes, absent de la vidéo

- ⚠️ Avant : terminer et enregistrer T32 – Mettre en pause et reprendre depuis la barre, sans rien de la pause dans la vidéo.
- ⚠️ Action de votre part : Tests : aucun (rythme rapide : comportement visible, scénarios `@manuel`)
- [ ] 🔵 Réaliser
  ```
  /pulse:implement US-015 T33
  ```
- [ ] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T33
  ```
- [ ] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-015 T33`

🧪 Ce que vous vérifierez : US-015 critère 1 – barre cachée : « Mettre en pause » depuis le menu, puis « Reprendre » : compte à rebours « 3 », « 2 », « 1 », absent de la vidéo ; US-015 critère 2 – Ctrl + Maj + R en pause à 03:40 : vidéo de 3 min 40 s
📄 Fichiers concernés : à modifier : `src-tauri/src/features/tray/menu_items.rs`, `src-tauri/src/features/tray/recording_actions.rs`, `src-tauri/src/features/recording/mod.rs`

## Fin de US-015

- 🔵 Mettre la nouvelle version en ligne (une fois la première version en ligne) : `/pulse:deploy`
- ⚪ Contrôle de sécurité rapide : `/pulse:security rapide` (ou l'audit complet : `/pulse:security`)
- ⚪ Erreurs rouges dans le code : `/pulse:auto-fix`
- ⚪ Lancer les tests automatiques (s'il y en a) : `/pulse:test`
- ⚪ Vérifier que la mémoire du projet est à jour : `/pulse:memory actualiser`
