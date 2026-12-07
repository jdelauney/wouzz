# US-009 – Zoomer en direct – mouzz-windows

> Généré automatiquement à partir de `aidd_docs/tasks/montrer-en-direct/PLAN-SPEC-US-009-zoomer-en-direct.md`. Retour au sommaire : [index.md](../index.md).
> Groupe : montrer-en-direct · Priorité : Essentiel

### T25 – Zoomer par Ctrl + Maj + G autour du curseur ; un clic ramène à la normale

Statut : 🔄 en cours · US-009

> Ctrl + Maj + G grossit l'écran 2 fois autour du curseur, en douceur ; la zone suit la souris sans bande noire aux bords ; pendant le zoom, un clic ramène l'écran à la normale sans atteindre l'application (Q1) ; un second appui revient aussi à la normale

- ⚠️ Action de votre part : Tests : aucun (rythme rapide : comportement visible, scénarios `@manuel`)
- [x] 🔵 Réaliser
  ```
  /pulse:implement US-009 T25
  ```
- [ ] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T25
  ```
- [ ] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-009 T25`

🧪 Ce que vous vérifierez : US-009 critère 1 – Ctrl + Maj + G dans les options de Word : l'écran grossit 2 fois autour du curseur, suit la souris ; un clic sur une case grossie : l'écran revient à la normale, la case n'est pas cochée ; coin de l'écran : pas de bande noire ; nouvel appui : retour en douceur ; Wouzz quitté pendant le zoom : écran normal
📄 Fichiers concernés : à créer : `src-tauri/src/features/zoom/domain/live_zoom.rs`, `src-tauri/src/features/zoom/infrastructure/magnifier.rs`, `src-tauri/src/features/zoom/mod.rs` · à modifier : `src-tauri/src/lib.rs`, `src-tauri/src/startup.rs`, `src-tauri/src/features/input/infrastructure/mouse_hook.rs`

### T26 – Régler le grossissement à la molette, Ctrl + Maj maintenus

Statut : ⬜ à faire · US-009

> zoom actif, la molette avec Ctrl + Maj fait passer de 1,5 à 4 fois par pas de 0,5, sans faire défiler l'application ; le dernier grossissement est repris au zoom suivant

- ⚠️ Avant : terminer et enregistrer T25 – Zoomer par Ctrl + Maj + G autour du curseur ; un clic ramène à la normale.
- ⚠️ Action de votre part : Tests : aucun (rythme rapide : comportement visible, scénarios `@manuel`)
- [ ] 🔵 Réaliser
  ```
  /pulse:implement US-009 T26
  ```
- [ ] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T26
  ```
- [ ] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-009 T26`

🧪 Ce que vous vérifierez : US-009 critère 2 – un cran vers l'avant à 2 fois : 2,5 fois ; à 4 fois : reste 4 ; à 1,5 vers l'arrière : reste 1,5 ; page web : ne défile pas ; molette seule : la page défile ; zoom relancé : même grossissement
📄 Fichiers concernés : à modifier : `src-tauri/src/features/input/infrastructure/mouse_hook.rs`, `src-tauri/src/features/zoom/domain/live_zoom.rs`, `src-tauri/src/features/zoom/mod.rs`

### T27 – Voir le zoom dans la vidéo, sur l'écran du curseur, selon l'état des effets

Statut : ⬜ à faire · US-009

> pendant un enregistrement, la vidéo montre le zoom comme à l'écran ; le zoom suit le curseur d'un écran à l'autre ; effets coupés, il s'arrête et Ctrl + Maj + G n'a pas d'effet ; notification si le raccourci est pris

- ⚠️ Avant : terminer et enregistrer T26 – Régler le grossissement à la molette, Ctrl + Maj maintenus.
- ⚠️ Action de votre part : Tests : aucun (rythme rapide : comportement visible, scénarios `@manuel`)
- [ ] 🔵 Réaliser
  ```
  /pulse:implement US-009 T27
  ```
- [ ] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T27
  ```
- [ ] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-009 T27`

🧪 Ce que vous vérifierez : US-009 critère 3 – enregistrer en zoomant sur une case, arrêter le zoom : la vidéo montre la case grossie puis l'écran normal, sans double grossissement ; deux écrans : le zoom suit le curseur ; effets coupés : retour à la normale, raccourci sans effet
📄 Fichiers concernés : à modifier : `src-tauri/src/features/recording/infrastructure/screen_recorder.rs`, `src-tauri/src/features/recording/infrastructure/frame_scaler.rs`, `src-tauri/src/features/recording/domain/notice.rs`, `src-tauri/src/features/zoom/infrastructure/magnifier.rs`

## Fin de US-009

- 🔵 Mettre la nouvelle version en ligne (une fois la première version en ligne) : `/pulse:deploy`
- ⚪ Contrôle de sécurité rapide : `/pulse:security rapide` (ou l'audit complet : `/pulse:security`)
- ⚪ Erreurs rouges dans le code : `/pulse:auto-fix`
- ⚪ Lancer les tests automatiques (s'il y en a) : `/pulse:test`
- ⚪ Vérifier que la mémoire du projet est à jour : `/pulse:memory actualiser`
