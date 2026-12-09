# US-030 – Choisir la forme d'une annotation – mouzz-windows

> Généré automatiquement à partir de `aidd_docs/tasks/montrer-en-direct/PLAN-SPEC-US-030-choisir-la-forme-d-une-annotation.md`. Retour au sommaire : [index.md](../index.md).
> Groupe : montrer-en-direct · Priorité : Essentiel

### T63 – Dessiner les six formes, choisies par les touches 1 à 6 (remplacées par la molette en T76)

Statut : ✅ terminée · US-030

> pendant le maintien du raccourci d'annotation, 1 à 6 choisissent la forme (sans parvenir à l'application) et le crayon en montre le signe ; la forme suit la souris pendant le glisser et reste au relâchement ; ellipse et rectangle inscrits dans la zone parcourue ; un clic sans glisser ne dessine rien

- [x] 🔵 Réaliser
  ```
  /pulse:implement US-030 T63
  ```
- [x] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T63
  ```
- [x] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-030 T63`

🧪 Ce que vous vérifierez : US-030 critère 1 – touche 5, glisser autour d'un tableau : rectangle arrondi qui suit la souris, gardé ; vidéo : idem ; touche 3 dans Word : aucun « 3 » écrit, flèche vers F12 ; US-030 critère 2 – touche 6, glisser en diagonale : ellipse inscrite ; US-030 critère 3 – clic sans glisser : rien
📄 Fichiers concernés : à créer : `src-tauri/tests/annotation_shapes.rs` · à modifier : `src-tauri/src/features/overlay/domain/annotation.rs`, `src-tauri/src/features/overlay/infrastructure/annotation_layer.rs`, `src-tauri/src/features/input/infrastructure/keyboard_hook.rs`, `src-tauri/src/features/overlay/mod.rs`

### T64 – Choisir la forme dans les Réglages, et la retrouver à la relance

Statut : ✅ terminée · US-030

> la rubrique « Annotations » propose les six formes ; la forme choisie (Réglages ou touches) est la même partout, gardée à la relance et portée par les préréglages

- [x] 🔵 Réaliser
  ```
  /pulse:implement US-030 T64
  ```
- [x] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T64
  ```
- [x] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-030 T64`

🧪 Ce que vous vérifierez : US-030 critère 1 – « Flèche » choisie dans les Réglages : le glisser dessine une flèche ; touche 4 pendant le maintien : les Réglages montrent « Rectangle » ; relance : « Rectangle » gardé
📄 Fichiers concernés : à modifier : `src-tauri/src/features/settings/domain/appearance.rs`, `src/features/settings/ui/sections/annotations-section.tsx`, `src-tauri/src/features/overlay/mod.rs`, `src-tauri/tests/annotation_shapes.rs`

### T72 – Effacer les annotations après un délai réglable

Statut : ✅ terminée · US-030 (ajout du test groupé, décidé par la personne le 2026-12-09)

> nouveau réglage « Effacer après » dans la rubrique « Annotations » (Jamais, ou 2 à 10 s) ; chaque trait s'efface par un fondu bref une fois ce délai passé après son tracé ; Échap efface toujours tout ; « Jamais » garde le comportement actuel ; le réglage fait partie de l'apparence, donc des préréglages

- [x] 🔵 Réaliser
  ```
  /pulse:implement US-030 T72
  ```
- [x] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T72
  ```
- [x] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-030 T72`

🧪 Ce que vous vérifierez : délai 3 s : un trait disparaît en fondu 3 s après son tracé, un trait plus récent reste ; « Jamais » : les traits restent jusqu'à Échap ; relance : délai gardé
📄 Fichiers concernés : à modifier : `src-tauri/src/features/settings/domain/tools_appearance.rs`, `src-tauri/src/features/settings/domain/setting.rs`, `src-tauri/src/features/overlay/domain/annotation.rs`, `src-tauri/src/features/overlay/infrastructure/annotation_layer.rs`, `src/features/settings/ui/sections/annotations-section.tsx` · à créer : `src-tauri/src/features/overlay/domain/annotation_fade.rs`, `src-tauri/tests/annotation_fade.rs`

### T76 – Choisir la forme à la molette pendant le maintien, à la place des chiffres

Statut : ✅ terminée · US-030 (décidé par la personne le 2026-12-09 : sur son clavier, Ctrl + Maj + D + 5 ou 6 n'arrive jamais à Windows)

> pendant le maintien d'Annoter, un cran de molette vers l'avant passe à la forme suivante, vers l'arrière à la précédente, en boucle ; la molette ne fait pas défiler la page dessous ; le signe de la forme et les Réglages suivent. Les chiffres 1 à 6 (rangée du haut et pavé) ne choisissent plus la forme et ne sont plus retenus. Zoom en direct allumé : la molette choisit la forme tant que D est tenu, sinon elle règle le zoom

- [x] 🔵 Réaliser
  ```
  /pulse:implement US-030 T76
  ```
- [x] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T76
  ```
- [x] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-030 T76`

🧪 Ce que vous vérifierez : Ctrl + Maj + D tenus, molette vers l'avant : Libre → Ligne → … → Cercle → Libre ; la page ne défile pas ; Ctrl + Maj + D + 5 tape normalement ; Réglages > Raccourcis dit « molette pendant Annoter »
📄 Fichiers concernés : à modifier : `src-tauri/src/features/input/infrastructure/mouse_hook.rs`, `src-tauri/src/features/input/infrastructure/keyboard_hook.rs`, `src-tauri/src/features/overlay/domain/shape_keys.rs`, `src-tauri/src/features/overlay/domain/annotation_shape.rs`, `src-tauri/src/features/overlay/mod.rs`, `src/features/settings/ui/sections/shortcuts-section.tsx`, tests

## Fin de US-030

- 🔵 Mettre la nouvelle version en ligne (une fois la première version en ligne) : `/pulse:deploy`
- ⚪ Contrôle de sécurité rapide : `/pulse:security rapide` (ou l'audit complet : `/pulse:security`)
- ⚪ Erreurs rouges dans le code : `/pulse:auto-fix`
- ⚪ Lancer les tests automatiques (s'il y en a) : `/pulse:test`
- ⚪ Vérifier que la mémoire du projet est à jour : `/pulse:memory actualiser`
