# US-017 – Créer ses préréglages – mouzz-windows

> Généré automatiquement à partir de `aidd_docs/tasks/regler-et-memoriser/PLAN-SPEC-US-017-creer-ses-prereglages.md`. Retour au sommaire : [index.md](../index.md).
> Groupe : regler-et-memoriser · Priorité : Essentiel

### T57 – Enregistrer ses réglages sous un nom et le voir dans la liste et le panneau

Statut : ⬜ à faire · US-017

> rubrique « Préréglages » en tête des Réglages : la liste (« Tutoriel » d'abord), un champ « Nom » et « Enregistrer mes réglages » ; le nouveau préréglage apparaît dans la liste et dans la liste déroulante du panneau ; nom vide, pris (sans tenir compte des majuscules), trop long, ou 21e préréglage : message, rien d'écrasé

- [ ] 🔵 Réaliser
  ```
  /pulse:implement US-017 T57
  ```
- [ ] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T57
  ```
- [ ] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-017 T57`

🧪 Ce que vous vérifierez : US-017 critère 1 – projecteur et zoom réglés, enregistrés sous « Formation en salle » : dans la liste et le panneau ; US-017 critère 3 – nom vide, « Tutoriel », « formation en salle », 41 caractères : message, rien d'écrasé
📄 Fichiers concernés : à créer : `src-tauri/src/features/settings/domain/preset_book.rs`, `src-tauri/src/features/settings/infrastructure/presets_store.rs`, `src/features/settings/ui/sections/presets-section.tsx`, `src/features/panel/ui/composites/preset-select.tsx`, `src-tauri/tests/preset_book.rs` · à modifier : `src-tauri/src/features/settings/mod.rs`, `src-tauri/src/features/settings/domain/presets.rs`, `src-tauri/src/features/settings/infrastructure/settings_window.rs`, `src-tauri/src/features/tray/panel_state.rs`, `src/shared/lib/settings-api.ts`

### T58 – Choisir un préréglage dans le panneau, voir « (modifié) » et le mettre à jour

Statut : ⬜ à faire · US-017

> choisir un préréglage dans le panneau (ou la liste) applique aussitôt ses interrupteurs, son apparence, le son du PC et les sous-titres ; il reste actif à la relance ; un réglage changé ensuite affiche « (modifié) » ; « Mettre à jour » l'enregistre (sauf « Tutoriel ») ; « Rétablir » suit le préréglage actif

- ⚠️ Avant : terminer et enregistrer T57 – Enregistrer ses réglages sous un nom et le voir dans la liste et le panneau.
- [ ] 🔵 Réaliser
  ```
  /pulse:implement US-017 T58
  ```
- [ ] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T58
  ```
- [ ] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-017 T58`

🧪 Ce que vous vérifierez : US-017 critère 2 – « Tutoriel » choisi dans le panneau : effets du Tutoriel aussitôt ; relance : préréglage gardé ; couleur de l'anneau changée : « (modifié) » ; « Mettre à jour » : « (modifié) » disparaît, couleur gardée
📄 Fichiers concernés : à modifier : `src-tauri/src/features/settings/mod.rs`, `src-tauri/src/features/tray/panel_state.rs`, `src/features/panel/ui/containers/panel.tsx`, `src/features/settings/ui/sections/presets-section.tsx`, `src-tauri/tests/preset_book.rs`

### T59 – Renommer et supprimer un préréglage

Statut : ⬜ à faire · US-017

> renommer un préréglage dans la liste (mêmes règles de nom) ; le supprimer après la confirmation « Supprimer le préréglage <nom> ? » ; « Tutoriel » ni renommable ni supprimable ; supprimer l'actif rend « Tutoriel » actif

- ⚠️ Avant : terminer et enregistrer T58 – Choisir un préréglage dans le panneau, voir « (modifié) » et le mettre à jour.
- [ ] 🔵 Réaliser
  ```
  /pulse:implement US-017 T59
  ```
- [ ] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T59
  ```
- [ ] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-017 T59`

🧪 Ce que vous vérifierez : US-017 critère 1 – « Formation en salle » renommé « Formation » : la liste et le panneau suivent ; supprimé après confirmation : il disparaît ; US-017 critère 3 – « Tutoriel » : aucun bouton pour le renommer ni le supprimer
📄 Fichiers concernés : à modifier : `src-tauri/src/features/settings/domain/preset_book.rs`, `src-tauri/src/features/settings/infrastructure/settings_window.rs`, `src/features/settings/ui/sections/presets-section.tsx`

## Fin de US-017

- 🔵 Mettre la nouvelle version en ligne (une fois la première version en ligne) : `/pulse:deploy`
- ⚪ Contrôle de sécurité rapide : `/pulse:security rapide` (ou l'audit complet : `/pulse:security`)
- ⚪ Erreurs rouges dans le code : `/pulse:auto-fix`
- ⚪ Lancer les tests automatiques (s'il y en a) : `/pulse:test`
- ⚪ Vérifier que la mémoire du projet est à jour : `/pulse:memory actualiser`
