# US-031 – Choisir la forme de la bulle caméra – mouzz-windows

> Généré automatiquement à partir de `aidd_docs/tasks/camera-et-sous-titres/PLAN-SPEC-US-031-choisir-la-forme-de-la-bulle.md`. Retour au sommaire : [index.md](../index.md).
> Groupe : camera-et-sous-titres · Priorité : Essentiel

### T65 – Choisir une bulle ronde, carrée ou rectangulaire

Statut : ⬜ à faire · US-031

> « Forme » dans Réglages > Bulle caméra ; la bulle prend la forme choisie aussitôt (carré et rectangle aux coins légèrement arrondis, rectangle en 16:9), image recadrée au centre ; place ramenée dans l'écran ; choix gardé à la relance et porté par les préréglages

- [ ] 🔵 Réaliser
  ```
  /pulse:implement US-031 T65
  ```
- [ ] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T65
  ```
- [ ] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-031 T65`

🧪 Ce que vous vérifierez : US-031 critère 1 – « Rectangle » : rectangle 16:9 aux coins arrondis, à l'écran et dans la vidéo, visage non étiré ; US-031 critère 3 – « Carré », relance : carré
📄 Fichiers concernés : à créer : `src-tauri/tests/bubble_shape.rs` · à modifier : `src-tauri/src/features/camera/domain/bubble_placement.rs`, `src-tauri/src/features/camera/infrastructure/bubble_window.rs`, `src/app/camera-bubble/camera-bubble.tsx`, `src-tauri/src/features/settings/domain/appearance.rs`, `src/features/settings/ui/sections/camera-section.tsx`

### T66 – Ajouter une ombre à la bulle, toujours entière à l'écran

Statut : ⬜ à faire · US-031

> « Ombre » dans Réglages > Bulle caméra ; une ombre portée douce autour de la bulle, à l'écran et dans la vidéo ; bulle et ombre restent entières à l'écran, même collées au bord

- ⚠️ Avant : terminer et enregistrer T65 – Choisir une bulle ronde, carrée ou rectangulaire.
- [ ] 🔵 Réaliser
  ```
  /pulse:implement US-031 T66
  ```
- [ ] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T66
  ```
- [ ] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-031 T66`

🧪 Ce que vous vérifierez : US-031 critère 1 – « Rectangle » + « Ombre » : rectangle ombré, à l'écran et dans la vidéo ; US-031 critère 2 – glissé contre le bord droit : bulle et ombre entières
📄 Fichiers concernés : à modifier : `src-tauri/src/features/camera/domain/bubble_placement.rs`, `src-tauri/src/features/camera/infrastructure/bubble_window.rs`, `src/app/camera-bubble/camera-bubble.tsx`, `src/features/settings/ui/sections/camera-section.tsx`

## Fin de US-031

- 🔵 Mettre la nouvelle version en ligne (une fois la première version en ligne) : `/pulse:deploy`
- ⚪ Contrôle de sécurité rapide : `/pulse:security rapide` (ou l'audit complet : `/pulse:security`)
- ⚪ Erreurs rouges dans le code : `/pulse:auto-fix`
- ⚪ Lancer les tests automatiques (s'il y en a) : `/pulse:test`
- ⚪ Vérifier que la mémoire du projet est à jour : `/pulse:memory actualiser`
