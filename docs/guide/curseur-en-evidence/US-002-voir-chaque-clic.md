# US-002 – Voir chaque clic – mouzz-windows

> Généré automatiquement à partir de `aidd_docs/tasks/curseur-en-evidence/PLAN-SPEC-US-002-voir-chaque-clic.md`. Retour au sommaire : [index.md](../index.md).
> Groupe : curseur-en-evidence · Priorité : Indispensable

### T4 – Voir une onde violette à chaque clic gauche

Statut : ✅ terminée · US-002

> chaque clic gauche fait apparaître une onde violette à l'endroit exact du clic, qui s'efface en moins d'une seconde ; aucune onde quand les effets sont coupés

- ⚠️ Action de votre part : Tests : aucun (rythme rapide : « Clic gauche sur une cellule… », « Clic sur le second écran… », « Effets coupés… » sont `@manuel`)
- [x] 🔵 Réaliser
  ```
  /pulse:implement US-002 T4
  ```
- [x] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T4
  ```
- [x] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-002 T4`

🧪 Ce que vous vérifierez : US-002 critère 1 – cliquer sur la cellule C7 d'Excel : une onde violette apparaît sur C7 et disparaît en moins d'une seconde ; couper les effets : plus d'onde
📄 Fichiers concernés : à créer : `src-tauri/src/features/input/mod.rs`, `src-tauri/src/features/input/infrastructure/mouse_hook.rs`, `src-tauri/src/features/overlay/domain/click_wave.rs`, `src-tauri/src/features/overlay/infrastructure/wave_layer.rs`, `src-tauri/src/features/overlay/infrastructure/wave_canvas.rs`, `src-tauri/src/features/overlay/infrastructure/pixel_surface.rs` · à modifier : `src-tauri/src/features/overlay/infrastructure/overlay_window.rs`, `src-tauri/src/features/overlay/infrastructure/layered_window.rs`, `src-tauri/src/features/overlay/infrastructure/ring_bitmap.rs`, `src-tauri/src/features/overlay/mod.rs`, `src-tauri/src/lib.rs`

### T5 – Distinguer le clic droit, et garder double-clic et glisser intacts

Statut : ✅ terminée · US-002

> le clic droit fait une onde ambre à double cercle ; un double-clic donne deux ondes et ouvre le fichier ; un glisser-déposer n'a qu'une onde, à l'appui ; la molette n'a aucun effet

- ⚠️ Action de votre part : Tests : aucun (rythme rapide : « Clic droit sur une cellule… », « Double-clic sur un fichier… », « Glisser-déposer d'un fichier… », « Clic de la molette… » sont `@manuel`)
- [x] 🔵 Réaliser
  ```
  /pulse:implement US-002 T5
  ```
- [x] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T5
  ```
- [x] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-002 T5`

🧪 Ce que vous vérifierez : US-002 critère 2 – clic droit sur C7 : onde ambre à double cercle et menu d'Excel ouvert ; US-002 critère 3 – double-clic sur « Budget.xlsx » : deux ondes, le classeur s'ouvre ; glisser le fichier vers « Archives » : une seule onde ; clic de molette sur un lien : aucune onde
📄 Fichiers concernés : à modifier : `src-tauri/src/features/overlay/domain/click_wave.rs`, `src-tauri/src/features/input/infrastructure/mouse_hook.rs`, `src-tauri/src/features/overlay/infrastructure/overlay_window.rs`, `src-tauri/src/features/input/mod.rs`, `src-tauri/src/features/overlay/infrastructure/wave_canvas.rs`, `src-tauri/src/features/overlay/infrastructure/wave_layer.rs`

## Fin de US-002

- 🔵 Mettre la nouvelle version en ligne (une fois la première version en ligne) : `/pulse:deploy`
- ⚪ Contrôle de sécurité rapide : `/pulse:security rapide` (ou l'audit complet : `/pulse:security`)
- ⚪ Erreurs rouges dans le code : `/pulse:auto-fix`
- ⚪ Lancer les tests automatiques (s'il y en a) : `/pulse:test`
- ⚪ Vérifier que la mémoire du projet est à jour : `/pulse:memory actualiser`
