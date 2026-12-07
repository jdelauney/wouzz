# US-030 – Choisir la forme d'une annotation – mouzz-windows

> Généré automatiquement à partir de `aidd_docs/tasks/montrer-en-direct/PLAN-SPEC-US-030-choisir-la-forme-d-une-annotation.md`. Retour au sommaire : [index.md](../index.md).
> Groupe : montrer-en-direct · Priorité : Essentiel

### T63 – Dessiner les six formes, choisies par les touches 1 à 6

Statut : ⬜ à faire · US-030

> pendant le maintien du raccourci d'annotation, 1 à 6 choisissent la forme (sans parvenir à l'application) et le crayon en montre le signe ; la forme suit la souris pendant le glisser et reste au relâchement ; ellipse et rectangle inscrits dans la zone parcourue ; un clic sans glisser ne dessine rien

- [ ] 🔵 Réaliser
  ```
  /pulse:implement US-030 T63
  ```
- [ ] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T63
  ```
- [ ] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-030 T63`

🧪 Ce que vous vérifierez : US-030 critère 1 – touche 5, glisser autour d'un tableau : rectangle arrondi qui suit la souris, gardé ; vidéo : idem ; touche 3 dans Word : aucun « 3 » écrit, flèche vers F12 ; US-030 critère 2 – touche 6, glisser en diagonale : ellipse inscrite ; US-030 critère 3 – clic sans glisser : rien
📄 Fichiers concernés : à créer : `src-tauri/tests/annotation_shapes.rs` · à modifier : `src-tauri/src/features/overlay/domain/annotation.rs`, `src-tauri/src/features/overlay/infrastructure/annotation_layer.rs`, `src-tauri/src/features/input/infrastructure/keyboard_hook.rs`, `src-tauri/src/features/overlay/mod.rs`

### T64 – Choisir la forme dans les Réglages, et la retrouver à la relance

Statut : ⬜ à faire · US-030

> la rubrique « Annotations » propose les six formes ; la forme choisie (Réglages ou touches) est la même partout, gardée à la relance et portée par les préréglages

- ⚠️ Avant : terminer et enregistrer T63 – Dessiner les six formes, choisies par les touches 1 à 6.
- [ ] 🔵 Réaliser
  ```
  /pulse:implement US-030 T64
  ```
- [ ] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T64
  ```
- [ ] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-030 T64`

🧪 Ce que vous vérifierez : US-030 critère 1 – « Flèche » choisie dans les Réglages : le glisser dessine une flèche ; touche 4 pendant le maintien : les Réglages montrent « Rectangle » ; relance : « Rectangle » gardé
📄 Fichiers concernés : à modifier : `src-tauri/src/features/settings/domain/appearance.rs`, `src/features/settings/ui/sections/annotations-section.tsx`, `src-tauri/src/features/overlay/mod.rs`, `src-tauri/tests/annotation_shapes.rs`

## Fin de US-030

- 🔵 Mettre la nouvelle version en ligne (une fois la première version en ligne) : `/pulse:deploy`
- ⚪ Contrôle de sécurité rapide : `/pulse:security rapide` (ou l'audit complet : `/pulse:security`)
- ⚪ Erreurs rouges dans le code : `/pulse:auto-fix`
- ⚪ Lancer les tests automatiques (s'il y en a) : `/pulse:test`
- ⚪ Vérifier que la mémoire du projet est à jour : `/pulse:memory actualiser`
