# US-034 – Choisir le style des sous-titres – mouzz-windows

> Généré automatiquement à partir de `aidd_docs/tasks/camera-et-sous-titres/PLAN-SPEC-US-034-choisir-le-style-des-sous-titres.md`. Retour au sommaire : [index.md](../index.md).
> Groupe : camera-et-sous-titres · Priorité : Essentiel

### T79 – Régler le style des sous-titres dans les Réglages

Statut : ✅ terminée · US-034

> le créateur ouvre Réglages > Sous-titres, choisit police, taille, couleurs et opacité, voit l'aperçu suivre, et retrouve ses choix au redémarrage.

- [x] 🔵 Réaliser
  ```
  /pulse:implement US-034 T79
  ```
- [x] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T79
  ```
- [x] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-034 T79`

🧪 Ce que vous vérifierez : US-034 critère 1 (aperçu), critère 3, critère 4
📄 Fichiers concernés : à créer : `src-tauri/src/features/settings/domain/caption_style.rs`, `src/features/settings/ui/sections/captions-style-section.tsx`, `src-tauri/tests/caption_style.rs` · à modifier : `src-tauri/src/features/settings/domain/settings.rs`, `src-tauri/src/features/settings/infrastructure/appearance_commands.rs`, `src-tauri/src/lib.rs`, `src/shared/lib/settings-api.ts`, `src/features/settings/ui/categories.ts`, `src/features/settings/ui/containers/settings.tsx` · écart : `src-tauri/src/features/settings/mod.rs` (service : lire et garder le style), `src/features/settings/ui/containers/captions-pane.tsx` (conteneur de la rubrique, comme les autres rubriques), `src/features/settings/ui/containers/settings.test.tsx` (onze rubriques au lieu de dix)

### T80 – Incruster les sous-titres dans le style choisi

Statut : ✅ terminée · US-034

> la vidéo sous-titrée suivante montre la police, la taille, les couleurs et l'opacité choisies ; le style d'origine donne la même vidéo qu'avant.

- [x] 🔵 Réaliser
  ```
  /pulse:implement US-034 T80
  ```
- [x] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T80
  ```
- [x] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-034 T80`

🧪 Ce que vous vérifierez : US-034 critère 1 (vidéo), critère 2
📄 Fichiers concernés : à modifier : `src-tauri/src/features/captions/domain/burn_layout.rs`, `src-tauri/src/features/captions/infrastructure/caption_painter.rs`, `src-tauri/src/features/captions/infrastructure/subtitled_video.rs` et l'appelant qui lit les réglages : `src-tauri/src/features/recording/infrastructure/subtitled_commands.rs` · tests : `src-tauri/tests/caption_style.rs`

## Fin de US-034

- 🔵 Mettre la nouvelle version en ligne (une fois la première version en ligne) : `/pulse:deploy`
- ⚪ Contrôle de sécurité rapide : `/pulse:security rapide` (ou l'audit complet : `/pulse:security`)
- ⚪ Erreurs rouges dans le code : `/pulse:auto-fix`
- ⚪ Lancer les tests automatiques (s'il y en a) : `/pulse:test`
- ⚪ Vérifier que la mémoire du projet est à jour : `/pulse:memory actualiser`
