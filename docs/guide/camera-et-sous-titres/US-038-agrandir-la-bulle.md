# US-038 – Agrandir la bulle caméra – mouzz-windows

> Généré automatiquement à partir de `aidd_docs/tasks/camera-et-sous-titres/PLAN-SPEC-US-038-agrandir-la-bulle.md`. Retour au sommaire : [index.md](../index.md).
> Groupe : camera-et-sous-titres · Priorité : Essentiel

### T94 – Agrandir la bulle jusqu'à 800 px, entière à l'écran

Statut : ✅ terminée · US-038

> à la molette, la bulle grandit jusqu'à 800 px ; près d'un bord ou sur un petit écran, elle reste entière (décalée, ou ramenée à la plus grande taille qui tient).

- ⚠️ Action de votre part : Tests : « La taille reste entre 120 et 800 px », « Bulle près du bord droit agrandie au maximum », « Rectangle trop large pour l'écran » (@manuel) ; tests Rust de la borne 800, de la taille ramenée à une zone et du décalage vers l'intérieur
- [x] 🔵 Réaliser
  ```
  /pulse:implement US-038 T94
  ```
- [x] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T94
  ```
- [x] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-038 T94`

🧪 Ce que vous vérifierez : US-038 critère 1 – molette jusqu'à 800 px, la vidéo montre la même taille · critère 2 – bulle près du bord droit agrandie au maximum : entière ; rectangle sur un écran 1280 px : taille ramenée
📄 Fichiers concernés : à modifier : `src-tauri/src/features/camera/domain/bubble_placement.rs`, `src-tauri/src/features/camera/infrastructure/bubble_frame.rs`, `src-tauri/src/features/camera/infrastructure/bubble_window.rs`, `src-tauri/src/features/camera/infrastructure/bubble_commands.rs` (commentaire de borne) ; écart : `src/shared/lib/camera-api.ts` (commentaire de borne)

### T95 – Régler la taille par une jauge

Statut : ✅ terminée · US-038

> dans la rubrique « Bulle caméra », une jauge « Taille » (120 à 800 px, pas de 10 px, valeur à droite) redimensionne la bulle autour de son centre ; un cran de molette fait bouger la jauge.

- ⚠️ Action de votre part : Tests : « Jauge réglée sur 600 px pendant un enregistrement », « La molette fait bouger la jauge », « Wouzz relancé avec une bulle de 600 px collée au bord » (taille) (@manuel)
- [x] 🔵 Réaliser
  ```
  /pulse:implement US-038 T95
  ```
- [x] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T95
  ```
- [x] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-038 T95`

🧪 Ce que vous vérifierez : US-038 critère 1 – jauge sur 600 px pendant un enregistrement : la bulle mesure 600 px à l'écran et dans la vidéo ; deux crans de molette : la jauge suit
📄 Fichiers concernés : à modifier : `src-tauri/src/features/camera/infrastructure/bubble_commands.rs`, `src-tauri/src/features/camera/infrastructure/bubble_window.rs`, `src/features/settings/ui/sections/camera-section.tsx`, `src/features/settings/ui/containers/camera-pane.tsx` ; écarts : `src/shared/lib/settings-api.ts` à la place de `camera-api.ts` (porte des Réglages, écritures dans l'ordre), `src/features/settings/ui/sections/camera-frame-fields.tsx` (champ « Taille »), `src-tauri/src/features/camera/mod.rs` et `src-tauri/src/lib.rs` (commandes), `src-tauri/src/features/camera/domain/bubble_placement.rs` (test de la borne)

### T96 – Coller la bulle au bord

Statut : ✅ terminée · US-038

> la case « Coller au bord » fait placer la bulle par les raccourcis de coin contre les bords, sans marge (au-dessus de la barre des tâches, ombre coupée côté bord) ; la cocher ou la décocher recolle ou décolle aussitôt une bulle posée dans un coin ; « Tutoriel » la décoche.

- ⚠️ Action de votre part : Objectif : la case « Coller au bord » fait placer la bulle par les raccourcis de coin contre les bords, sans marge (au-dessus de la barre des tâches, ombre coupée côté bord) ; la cocher ou la décocher recolle ou décolle aussitôt une bulle posée dans un coin ; « Tutoriel » la décoche.
- ⚠️ Action de votre part : Tests : « Raccourci de coin avec Coller au bord coché », « Collée en bas, la bulle reste au-dessus de la barre des tâches », « Cocher l'option recolle aussitôt une bulle posée dans un coin », « Cocher l'option ne déplace pas une bulle posée ailleurs », « Bulle ombrée collée au bord », « Rétablir décoche l'option sans changer la taille » (@manuel) ; tests Rust du coin sans marge, de la reconnaissance d'une bulle de coin et de la lecture d'un fichier sans le champ
- [x] 🔵 Réaliser
  ```
  /pulse:implement US-038 T96
  ```
- [x] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T96
  ```
- [x] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-038 T96`

🧪 Ce que vous vérifierez : US-038 critère 3 – option cochée, Ctrl + Alt + pavé 9 : la bulle touche les bords du haut et de droite ; pavé 3 : au-dessus de la barre des tâches ; cocher l'option sur une bulle en coin : elle se recolle ; sur une bulle au milieu : rien ; « Rétablir » décoche, taille inchangée
📄 Fichiers concernés : à modifier : `src-tauri/src/features/camera/domain/bubble_corner.rs`, `src-tauri/src/features/camera/infrastructure/bubble_shortcuts.rs`, `src-tauri/src/features/settings/domain/camera_appearance.rs`, `src-tauri/src/features/settings/domain/setting.rs`, `src/shared/lib/settings-api.ts`, `src/features/settings/ui/sections/camera-section.tsx`, `src/features/settings/ui/containers/camera-pane.tsx` ; écarts : `bubble_placement.rs` (`keep_margin`), `bubble_frame.rs`, `bubble_window.rs` et `bubble_look.rs` (marge 0 et recollage), `appearance_commands.rs` (prévenir la bulle), `use-appearance.ts` (réglage), `settings.test.tsx` (mock de T95 réparé)

## Fin de US-038

- 🔵 Mettre la nouvelle version en ligne (une fois la première version en ligne) : `/pulse:deploy`
- ⚪ Contrôle de sécurité rapide : `/pulse:security rapide` (ou l'audit complet : `/pulse:security`)
- ⚪ Erreurs rouges dans le code : `/pulse:auto-fix`
- ⚪ Lancer les tests automatiques (s'il y en a) : `/pulse:test`
- ⚪ Vérifier que la mémoire du projet est à jour : `/pulse:memory actualiser`
