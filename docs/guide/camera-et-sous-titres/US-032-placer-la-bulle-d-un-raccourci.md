# US-032 – Placer la bulle caméra d'un raccourci – mouzz-windows

> Généré automatiquement à partir de `aidd_docs/tasks/camera-et-sous-titres/PLAN-SPEC-US-032-placer-la-bulle-d-un-raccourci.md`. Retour au sommaire : [index.md](../index.md).
> Groupe : camera-et-sous-titres · Priorité : Essentiel

### T67 – Placer la bulle dans un coin par Ctrl + Maj + 1 à 4

Statut : ⬜ à faire · US-032

> Ctrl + Maj + 1 à 4 placent la bulle (1 en haut à gauche, 2 en haut à droite, 3 en bas à gauche, 4 en bas à droite) sur l'écran où elle se trouve, dans la zone de travail, ombre comprise ; la place est gardée ; bulle masquée, rien ; les quatre raccourcis apparaissent dans la rubrique « Raccourcis » et sont réglables

- [ ] 🔵 Réaliser
  ```
  /pulse:implement US-032 T67
  ```
- [ ] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T67
  ```
- [ ] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-032 T67`

🧪 Ce que vous vérifierez : US-032 critère 1 – bulle en bas à droite, Ctrl + Maj + 1 : en haut à gauche ; relance : même place ; US-032 critère 3 – bulle masquée, Ctrl + Maj + 2 : rien
📄 Fichiers concernés : à modifier : `src-tauri/src/features/camera/domain/bubble_placement.rs`, `src-tauri/src/features/camera/mod.rs`, `src-tauri/src/features/camera/infrastructure/bubble_window.rs`, `src-tauri/src/features/input/domain/shortcut.rs`, `src/features/settings/ui/sections/shortcuts-section.tsx`, `src-tauri/tests/bubble_shape.rs`

### T68 – Mettre la webcam en plein écran par Ctrl + Maj + 0

Statut : ⬜ à faire · US-032

> Ctrl + Maj + 0 met la webcam sur tout l'écran de la bulle (image recadrée), à l'écran et dans la vidéo ; seul Ctrl + Maj + 1 à 4 la ramène, dans ce coin, à sa taille ; Ctrl + Maj + 0 et Échap n'y font rien ; jamais gardé à la relance ; réglable dans la rubrique « Raccourcis »

- ⚠️ Avant : terminer et enregistrer T67 – Placer la bulle dans un coin par Ctrl + Maj + 1 à 4.
- [ ] 🔵 Réaliser
  ```
  /pulse:implement US-032 T68
  ```
- [ ] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T68
  ```
- [ ] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-032 T68`

🧪 Ce que vous vérifierez : US-032 critère 2 – enregistrement, Ctrl + Maj + 0 : la webcam couvre l'écran, la vidéo ne montre qu'elle ; Ctrl + Maj + 4 : bulle en bas à droite, à sa taille ; Wouzz relancé après un plein écran : bulle à sa place
📄 Fichiers concernés : à modifier : `src-tauri/src/features/camera/domain/bubble_placement.rs`, `src-tauri/src/features/camera/mod.rs`, `src-tauri/src/features/camera/infrastructure/bubble_window.rs`, `src-tauri/src/features/input/domain/shortcut.rs`, `src-tauri/tests/bubble_shape.rs`

## Fin de US-032

- 🔵 Mettre la nouvelle version en ligne (une fois la première version en ligne) : `/pulse:deploy`
- ⚪ Contrôle de sécurité rapide : `/pulse:security rapide` (ou l'audit complet : `/pulse:security`)
- ⚪ Erreurs rouges dans le code : `/pulse:auto-fix`
- ⚪ Lancer les tests automatiques (s'il y en a) : `/pulse:test`
- ⚪ Vérifier que la mémoire du projet est à jour : `/pulse:memory actualiser`
