# US-032 – Placer la bulle caméra d'un raccourci – mouzz-windows

> Généré automatiquement à partir de `aidd_docs/tasks/camera-et-sous-titres/PLAN-SPEC-US-032-placer-la-bulle-d-un-raccourci.md`. Retour au sommaire : [index.md](../index.md).
> Groupe : camera-et-sous-titres · Priorité : Essentiel

### T67 – Placer la bulle dans un coin par Ctrl + Alt + pavé 7, 9, 1 ou 3

Statut : ✅ terminée · US-032

> Ctrl + Alt + pavé 7, 9, 1 ou 3 placent la bulle (7 en haut à gauche, 9 en haut à droite, 1 en bas à gauche, 3 en bas à droite, comme la disposition du pavé) sur l'écran où elle se trouve, dans la zone de travail, ombre comprise ; la place est gardée ; bulle masquée, rien ; les quatre raccourcis apparaissent dans la rubrique « Raccourcis » et sont réglables

- [x] 🔵 Réaliser
  ```
  /pulse:implement US-032 T67
  ```
- [x] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T67
  ```
- [x] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-032 T67`

🧪 Ce que vous vérifierez : US-032 critère 1 – bulle en bas à droite, Ctrl + Alt + pavé 7 : en haut à gauche ; relance : même place ; US-032 critère 3 – bulle masquée, Ctrl + Alt + pavé 9 : rien
📄 Fichiers concernés : à modifier : `src-tauri/src/features/camera/domain/bubble_placement.rs`, `src-tauri/src/features/camera/mod.rs`, `src-tauri/src/features/camera/infrastructure/bubble_window.rs`, `src-tauri/src/features/input/domain/shortcut.rs`, `src/features/settings/ui/sections/shortcuts-section.tsx`, `src-tauri/tests/bubble_shape.rs`

### T68 – Mettre la webcam en plein écran par Ctrl + Alt + pavé 0

Statut : ✅ terminée · US-032

> Ctrl + Alt + pavé 0 met la webcam sur tout l'écran de la bulle (image recadrée), à l'écran et dans la vidéo ; seul Ctrl + Alt + pavé 7, 9, 1 ou 3 la ramène, dans ce coin, à sa taille ; Ctrl + Alt + pavé 0 et Échap n'y font rien ; jamais gardé à la relance ; réglable dans la rubrique « Raccourcis »

- [x] 🔵 Réaliser
  ```
  /pulse:implement US-032 T68
  ```
- [x] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T68
  ```
- [x] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-032 T68`

🧪 Ce que vous vérifierez : US-032 critère 2 – enregistrement, Ctrl + Alt + pavé 0 : la webcam couvre l'écran, la vidéo ne montre qu'elle ; Ctrl + Alt + pavé 3 : bulle en bas à droite, à sa taille ; Wouzz relancé après un plein écran : bulle à sa place
📄 Fichiers concernés : à modifier : `src-tauri/src/features/camera/domain/bubble_placement.rs`, `src-tauri/src/features/camera/mod.rs`, `src-tauri/src/features/camera/infrastructure/bubble_window.rs`, `src-tauri/src/features/input/domain/shortcut.rs`, `src-tauri/tests/bubble_shape.rs`

### T74 – Allumer ou éteindre la bulle caméra par Ctrl + Maj + C

Statut : ✅ terminée · US-032 (ajout du test groupé, décidé par la personne le 2026-12-09)

> nouvelle action « Bulle caméra » (allumer ou éteindre), Ctrl + Maj + C par défaut, comme l'interrupteur du panneau ; réglable dans Réglages > Raccourcis, ajoutée à la fin de la liste des actions ; sans effet si les effets sont coupés

- [x] 🔵 Réaliser
  ```
  /pulse:implement US-032 T74
  ```
- [x] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T74
  ```
- [x] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-032 T74`

🧪 Ce que vous vérifierez : Ctrl + Maj + C allume la bulle, la rappuyer l'éteint ; le panneau suit ; le raccourci se change dans Réglages > Raccourcis
📄 Fichiers concernés : à modifier : `src-tauri/src/features/input/domain/shortcut_action.rs`, `src-tauri/src/startup.rs`, `src-tauri/src/features/camera/mod.rs`, `src-tauri/tests/shortcuts.rs`

## Fin de US-032

- 🔵 Mettre la nouvelle version en ligne (une fois la première version en ligne) : `/pulse:deploy`
- ⚪ Contrôle de sécurité rapide : `/pulse:security rapide` (ou l'audit complet : `/pulse:security`)
- ⚪ Erreurs rouges dans le code : `/pulse:auto-fix`
- ⚪ Lancer les tests automatiques (s'il y en a) : `/pulse:test`
- ⚪ Vérifier que la mémoire du projet est à jour : `/pulse:memory actualiser`
