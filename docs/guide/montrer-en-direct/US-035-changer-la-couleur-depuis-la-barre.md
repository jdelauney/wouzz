# US-035 – Changer la couleur des annotations depuis la barre d'enregistrement – mouzz-windows

> Généré automatiquement à partir de `aidd_docs/tasks/montrer-en-direct/PLAN-SPEC-US-035-changer-la-couleur-depuis-la-barre.md`. Retour au sommaire : [index.md](../index.md).
> Groupe : montrer-en-direct · Priorité : Essentiel

### T81 – Voir la couleur des annotations dans la barre

Statut : ✅ terminée · US-035

> pendant un enregistrement, une pastille ronde de la barre montre la couleur courante des annotations, avec son nom en infobulle.

- [x] 🔵 Réaliser
  ```
  /pulse:implement US-035 T81
  ```
- [x] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T81
  ```
- [x] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-035 T81`

🧪 Ce que vous vérifierez : US-035 critère 1 (la pastille montre Rouge au départ)
📄 Fichiers concernés : à modifier : `src-tauri/src/features/settings/infrastructure/appearance_commands.rs`, `src-tauri/src/lib.rs`, `src/shared/lib/recording-api.ts`, `src/features/recording/ui/composites/recording-pill.tsx` · écart : `src/features/recording/ui/containers/recording-bar.tsx` (lit la couleur à l'ouverture), `src/features/recording/ui/containers/recording-bar.test.tsx` (mock de l'appel), `src-tauri/src/features/recording/infrastructure/control_windows.rs` (barre élargie de 320 à 360 px)

### T82 – Choisir la couleur des annotations dans la liste de la barre

Statut : ✅ terminée · US-035

> un clic sur la pastille ouvre les 11 couleurs ; un choix change la pastille, les annotations suivantes et Réglages > Annotations ; Échap ferme sans changer.

- [x] 🔵 Réaliser
  ```
  /pulse:implement US-035 T82
  ```
- [x] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T82
  ```
- [x] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-035 T82`

🧪 Ce que vous vérifierez : US-035 critères 1, 2, 3, 4
📄 Fichiers concernés : à créer : `src/features/recording/ui/composites/annotation-color-menu.tsx`, `src-tauri/tests/annotation_color_bar.rs` · à modifier : `src-tauri/src/features/settings/infrastructure/appearance_commands.rs`, `src/features/recording/ui/composites/recording-pill.tsx`, `src-tauri/src/features/recording/infrastructure/control_windows.rs` (si la liste ne tient pas) · réel : `control_windows.rs` intact (la liste tient dans 360 × 128) ; écart : `src-tauri/src/lib.rs`, `src/shared/lib/recording-api.ts`, `src/features/recording/ui/containers/recording-bar.tsx`, `src/features/recording/ui/composites/recording-pill.test.tsx`, `src/features/recording/ui/containers/recording-bar.test.tsx`

## Fin de US-035

- 🔵 Mettre la nouvelle version en ligne (une fois la première version en ligne) : `/pulse:deploy`
- ⚪ Contrôle de sécurité rapide : `/pulse:security rapide` (ou l'audit complet : `/pulse:security`)
- ⚪ Erreurs rouges dans le code : `/pulse:auto-fix`
- ⚪ Lancer les tests automatiques (s'il y en a) : `/pulse:test`
- ⚪ Vérifier que la mémoire du projet est à jour : `/pulse:memory actualiser`
