# US-010 – Annoter l'écran – mouzz-windows

> Généré automatiquement à partir de `aidd_docs/tasks/montrer-en-direct/PLAN-SPEC-US-010-annoter-l-ecran.md`. Retour au sommaire : [index.md](../index.md).
> Groupe : montrer-en-direct · Priorité : Essentiel

### T28 – Dessiner en maintenant Ctrl + Maj + D, cliquer normalement une fois relâché

Statut : ✅ terminée · US-010

> Ctrl + Maj + D maintenu, le curseur devient un crayon et la souris trace en rouge corail sans cliquer ; relâché, la souris clique normalement et les traits restent visibles, à l'écran et dans la vidéo

- ⚠️ Action de votre part : Tests : aucun (rythme rapide : comportement visible, scénarios `@manuel`)
- [x] 🔵 Réaliser
  ```
  /pulse:implement US-010 T28
  ```
- [x] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T28
  ```
- [x] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-010 T28`

🧪 Ce que vous vérifierez : US-010 critère 1 – maintenir Ctrl + Maj + D et entourer F12 : cercle rouge, F12 non sélectionnée ; pendant un enregistrement : la vidéo montre le cercle ; US-010 critère 3 – relâché, clic sur B3 : B3 sélectionnée, rien n'est dessiné, le cercle reste
📄 Fichiers concernés : à créer : `src-tauri/src/features/overlay/domain/annotation.rs`, `src-tauri/src/features/overlay/infrastructure/annotation_layer.rs` · à modifier : `src-tauri/src/features/overlay/infrastructure/overlay_window.rs`, `src-tauri/src/features/overlay/mod.rs`, `src-tauri/src/startup.rs` · écarts : `annotation_canvas.rs`, `annotation_window.rs`, `annotation_cursor.rs`, `physical_input.rs`, `frame_pacing.rs` créés (fichiers sous 300 lignes), `hotkey.rs` (Ctrl + Maj + D), `layered_window.rs` (bascule clic-à-travers)

### T29 – Tout effacer par Échap, dessiner sur chaque écran, suivre l'état des effets

Statut : ✅ terminée · US-010

> Échap efface tous les traits, et n'est retenu que s'il y en a ; un trait reste sur l'écran où il a commencé ; couper les effets efface les traits et rend Ctrl + Maj + D sans effet ; notification si le raccourci est pris

- ⚠️ Action de votre part : Tests : aucun (rythme rapide : comportement visible, scénarios `@manuel`) ; les tests d'intégration existants `password_masking` restent verts
- [x] 🔵 Réaliser
  ```
  /pulse:implement US-010 T29
  ```
- [x] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T29
  ```
- [x] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-010 T29`

🧪 Ce que vous vérifierez : US-010 critère 2 – deux traits puis Échap : tout disparaît ; sans trait, Échap ferme « Format de cellule » ; second écran : le trait y reste ; effets coupés : traits effacés, raccourci sans effet
📄 Fichiers concernés : à modifier : `src-tauri/src/features/input/infrastructure/keyboard_hook.rs`, `src-tauri/src/features/overlay/infrastructure/annotation_layer.rs`, `src-tauri/src/features/recording/domain/notice.rs`, `src-tauri/src/startup.rs` · écarts : `overlay/mod.rs` (demande d'effacement), `screen_annotations.rs` créé (sous 300 lignes), `overlay_window.rs` (commentaire)

## Fin de US-010

- 🔵 Mettre la nouvelle version en ligne (une fois la première version en ligne) : `/pulse:deploy`
- ⚪ Contrôle de sécurité rapide : `/pulse:security rapide` (ou l'audit complet : `/pulse:security`)
- ⚪ Erreurs rouges dans le code : `/pulse:auto-fix`
- ⚪ Lancer les tests automatiques (s'il y en a) : `/pulse:test`
- ⚪ Vérifier que la mémoire du projet est à jour : `/pulse:memory actualiser`
