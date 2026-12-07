# US-018 – Personnaliser les raccourcis – mouzz-windows

> Généré automatiquement à partir de `aidd_docs/tasks/regler-et-memoriser/PLAN-SPEC-US-018-personnaliser-les-raccourcis.md`. Retour au sommaire : [index.md](../index.md).
> Groupe : regler-et-memoriser · Priorité : Essentiel

### T60 – Attribuer un raccourci à une action en le pressant

Statut : ⬜ à faire · US-018

> rubrique « Raccourcis » des Réglages : une ligne par action avec sa capsule ; clic sur la capsule : « Pressez votre raccourci… », les raccourcis de Wouzz suspendus ; le raccourci pressé est attribué, marche dans toute application et reste à la relance ; Échap annule ; une combinaison non acceptée (lettre seule) : message, ancien gardé ; les libellés de Wouzz suivent

- [ ] 🔵 Réaliser
  ```
  /pulse:implement US-018 T60
  ```
- [ ] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T60
  ```
- [ ] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-018 T60`

🧪 Ce que vous vérifierez : US-018 critère 1 – Ctrl + Alt + Z attribué au zoom : le zoom répond dans le Bloc-notes, Ctrl + Maj + G ne fait plus rien ; relance : toujours Ctrl + Alt + Z ; Z seul : message, ancien gardé ; Échap : rien ne change ; Ctrl + Maj + R pendant la capture : aucun enregistrement
📄 Fichiers concernés : à créer : `src-tauri/src/features/input/domain/shortcut.rs`, `src/features/settings/ui/sections/shortcuts-section.tsx`, `src-tauri/tests/shortcuts.rs` · à modifier : `src-tauri/src/features/input/infrastructure/hotkey.rs`, `src-tauri/src/features/settings/mod.rs`, `src-tauri/src/features/settings/infrastructure/settings_window.rs`, `src-tauri/src/features/overlay/infrastructure/overlay_window.rs`, `src-tauri/src/startup.rs`, `src/shared/lib/settings-api.ts`, `src/features/recording/ui/composites/recording-pill.tsx`

### T61 – Refuser un raccourci déjà pris et rétablir celui d'origine

Statut : ⬜ à faire · US-018

> un raccourci déjà pris par une autre action de Wouzz (en le nommant), réservé par Windows ou pris par une autre application est refusé avec un message, l'ancien reste actif ; « Rétablir » ramène le raccourci d'origine

- ⚠️ Avant : terminer et enregistrer T60 – Attribuer un raccourci à une action en le pressant.
- [ ] 🔵 Réaliser
  ```
  /pulse:implement US-018 T61
  ```
- [ ] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T61
  ```
- [ ] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-018 T61`

🧪 Ce que vous vérifierez : US-018 critère 2 – Ctrl + Maj + S pour le zoom : « déjà pris par Projecteur » ; Win + L : « réservé par Windows » ; zoom inchangé ; US-018 critère 3 – « Rétablir » : Ctrl + Maj + G revient
📄 Fichiers concernés : à modifier : `src-tauri/src/features/input/domain/shortcut.rs`, `src-tauri/src/features/input/infrastructure/hotkey.rs`, `src-tauri/src/features/settings/infrastructure/settings_window.rs`, `src/features/settings/ui/sections/shortcuts-section.tsx`, `src-tauri/tests/shortcuts.rs`

### T62 – Mettre en place l'icône de Wouzz

Statut : ⬜ à faire · demande du 2026-12-07

> l'icône fournie (`src-tauri/icons/wouzz-source.png`, W dans un anneau avec un curseur) remplace l'icône actuelle près de l'horloge, dans l'installeur, la barre des tâches et les fenêtres ; les coins hors du carré arrondi sont transparents

- ⚠️ Avant : terminer et enregistrer T61 – Refuser un raccourci déjà pris et rétablir celui d'origine.
- [ ] 🔵 Réaliser
  ```
  /pulse:implement US-018 T62
  ```
- [ ] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T62
  ```
- [ ] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-018 T62`

🧪 Ce que vous vérifierez : demande du 2026-12-07 – icône près de l'horloge, fenêtre Réglages, installeur : la nouvelle icône, sans coins noirs ; lisible en 16 px
📄 Fichiers concernés : à modifier : `src-tauri/icons/*`, `src-tauri/tauri.conf.json` (si besoin)

## Fin de US-018

- 🔵 Mettre la nouvelle version en ligne (une fois la première version en ligne) : `/pulse:deploy`
- ⚪ Contrôle de sécurité rapide : `/pulse:security rapide` (ou l'audit complet : `/pulse:security`)
- ⚪ Erreurs rouges dans le code : `/pulse:auto-fix`
- ⚪ Lancer les tests automatiques (s'il y en a) : `/pulse:test`
- ⚪ Vérifier que la mémoire du projet est à jour : `/pulse:memory actualiser`
