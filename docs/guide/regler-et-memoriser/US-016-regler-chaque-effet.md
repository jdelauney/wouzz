# US-016 – Régler chaque effet – mouzz-windows

> Généré automatiquement à partir de `aidd_docs/tasks/regler-et-memoriser/PLAN-SPEC-US-016-regler-chaque-effet.md`. Retour au sommaire : [index.md](../index.md).
> Groupe : regler-et-memoriser · Priorité : Essentiel

### T52 – Ouvrir la fenêtre Réglages et parcourir ses huit rubriques

Statut : ⬜ à faire · US-016

> « Réglages » dans le panneau et le menu de secours ouvre une fenêtre protégée de la capture : barre latérale à huit rubriques (vides pour l'instant, sauf leur titre), ligne d'état « Wouzz est actif » ; pendant un enregistrement : « Arrêtez l'enregistrement pour régler les effets », et un enregistrement lancé la ferme

- [ ] 🔵 Réaliser
  ```
  /pulse:implement US-016 T52
  ```
- [ ] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T52
  ```
- [ ] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-016 T52`

🧪 Ce que vous vérifierez : US-016 critère 1 – « Réglages » du panneau puis du menu de secours : la fenêtre s'ouvre, huit rubriques, absente d'une vidéo ; pendant un enregistrement : le message
📄 Fichiers concernés : à créer : `src-tauri/src/features/settings/infrastructure/settings_window.rs`, `src/app/settings/settings.tsx`, `src/features/settings/ui/containers/settings.tsx` · à modifier : `src-tauri/src/features/tray/panel_state.rs`, `src-tauri/src/features/tray/menu_items.rs`, `src-tauri/src/lib.rs`, `src-tauri/capabilities/default.json`, `src/main.tsx`

### T53 – Régler l'anneau en direct, le retrouver à la relance, et le « Rétablir »

Statut : ⬜ à faire · US-016

> rubrique Anneau : pastilles de couleur, taille, épaisseur, opacité (valeur affichée à droite) ; l'anneau change aussitôt ; gardé à la relance ; « Rétablir » ramène l'anneau du « Tutoriel » sans toucher aux autres rubriques

- ⚠️ Avant : terminer et enregistrer T52 – Ouvrir la fenêtre Réglages et parcourir ses huit rubriques.
- [ ] 🔵 Réaliser
  ```
  /pulse:implement US-016 T53
  ```
- [ ] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T53
  ```
- [ ] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-016 T53`

🧪 Ce que vous vérifierez : US-016 critère 1 – bleu, 32 px : l'anneau change aussitôt ; US-016 critère 2 – relance : toujours bleu, 32 px ; US-016 critère 4 – « Rétablir » : anneau du « Tutoriel », autres rubriques inchangées
📄 Fichiers concernés : à créer : `src-tauri/src/features/settings/domain/appearance.rs`, `src/features/settings/ui/sections/ring-section.tsx`, `src/features/settings/ui/composites/color-swatches.tsx`, `src/features/settings/ui/composites/value-slider.tsx`, `src/shared/ui/slider.tsx`, `src/shared/lib/settings-api.ts`, `src-tauri/tests/appearance.rs` · à modifier : `src-tauri/src/features/settings/mod.rs`, `src-tauri/src/features/settings/domain/presets.rs`, `src-tauri/src/features/overlay/domain/ring.rs`, `src-tauri/src/features/overlay/infrastructure/ring_bitmap.rs`

### T54 – Régler les effets de clic et l'affichage des touches, et retrouver le « Tutoriel » si le fichier est abîmé

Statut : ⬜ à faire · US-016

> rubriques Effets de clic (couleurs gauche et droit, taille, durée) et Affichage des touches (position, taille du texte, durée), en direct, gardées, « Rétablir » ; fichier abîmé ou valeur hors bornes au lancement : réglages du « Tutoriel » et notification

- ⚠️ Avant : terminer et enregistrer T53 – Régler l'anneau en direct, le retrouver à la relance, et le « Rétablir ».
- [ ] 🔵 Réaliser
  ```
  /pulse:implement US-016 T54
  ```
- [ ] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T54
  ```
- [ ] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-016 T54`

🧪 Ce que vous vérifierez : US-016 critère 1 – onde verte au clic gauche, bandeau en haut au centre : aussitôt ; US-016 critère 3 – fichier rendu illisible : « Tutoriel » et notification
📄 Fichiers concernés : à créer : `src/features/settings/ui/sections/clicks-section.tsx`, `src/features/settings/ui/sections/keys-section.tsx` · à modifier : `src-tauri/src/features/settings/domain/appearance.rs`, `src-tauri/src/features/settings/mod.rs`, `src-tauri/src/features/overlay/domain/click_wave.rs`, `src-tauri/src/features/overlay/domain/keys_banner.rs`, `src-tauri/tests/appearance.rs`

### T55 – Régler le projecteur, le zoom et les annotations

Statut : ⬜ à faire · US-016

> rubriques Projecteur (rayon, assombrissement), Zoom (grossissement de départ), Annotations (couleur, épaisseur), en direct (au prochain zoom, au prochain trait), gardées, « Rétablir »

- ⚠️ Avant : terminer et enregistrer T54 – Régler les effets de clic et l'affichage des touches, et retrouver le « Tutoriel » si le fichier est abîmé.
- [ ] 🔵 Réaliser
  ```
  /pulse:implement US-016 T55
  ```
- [ ] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T55
  ```
- [ ] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-016 T55`

🧪 Ce que vous vérifierez : US-016 critère 1 – assombrissement 70 % : aussitôt plus sombre ; zoom de départ 3× : le prochain zoom part à 3× ; trait bleu de 8 px : le prochain trait
📄 Fichiers concernés : à créer : `src/features/settings/ui/sections/spotlight-section.tsx`, `src/features/settings/ui/sections/zoom-section.tsx`, `src/features/settings/ui/sections/annotations-section.tsx` · à modifier : `src-tauri/src/features/settings/domain/appearance.rs`, `src-tauri/src/features/overlay/domain/spotlight.rs`, les fichiers de domaine du zoom (US-009) et des annotations (US-010)

### T56 – Choisir la caméra et la forme de la bulle, et le dossier des vidéos

Statut : ⬜ à faire · US-016

> rubrique Bulle caméra (caméra utilisée parmi celles branchées, forme rond ou carré arrondi), rubrique Enregistrement (dossier des vidéos par la boîte « Choisir un dossier » de Windows, refusé s'il n'est pas inscriptible) ; caméra ou dossier absents plus tard : défaut et notification

- ⚠️ Avant : terminer et enregistrer T55 – Régler le projecteur, le zoom et les annotations.
- [ ] 🔵 Réaliser
  ```
  /pulse:implement US-016 T56
  ```
- [ ] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T56
  ```
- [ ] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-016 T56`

🧪 Ce que vous vérifierez : US-016 critère 1 – forme carré arrondi : la bulle change ; dossier « D:\Tutoriels » : la vidéo suivante y est ; dossier en lecture seule : message, ancien dossier gardé ; US-016 critère 4 – « Rétablir » : `Vidéos\Wouzz`, bulle ronde
📄 Fichiers concernés : à créer : `src-tauri/src/features/settings/infrastructure/folder_picker.rs`, `src/features/settings/ui/sections/camera-section.tsx`, `src/features/settings/ui/sections/recording-section.tsx` · à modifier : `src-tauri/src/features/settings/domain/appearance.rs`, `src-tauri/src/features/camera/infrastructure/bubble_window.rs`, `src-tauri/src/features/recording/infrastructure/video_folder.rs`

## Fin de US-016

- 🔵 Mettre la nouvelle version en ligne (une fois la première version en ligne) : `/pulse:deploy`
- ⚪ Contrôle de sécurité rapide : `/pulse:security rapide` (ou l'audit complet : `/pulse:security`)
- ⚪ Erreurs rouges dans le code : `/pulse:auto-fix`
- ⚪ Lancer les tests automatiques (s'il y en a) : `/pulse:test`
- ⚪ Vérifier que la mémoire du projet est à jour : `/pulse:memory actualiser`
