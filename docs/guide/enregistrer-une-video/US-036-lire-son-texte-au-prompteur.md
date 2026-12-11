# US-036 – Lire son texte au prompteur – mouzz-windows

> Généré automatiquement à partir de `aidd_docs/tasks/enregistrer-une-video/PLAN-SPEC-US-036-lire-son-texte-au-prompteur.md`. Retour au sommaire : [index.md](../index.md).
> Groupe : enregistrer-une-video · Priorité : Essentiel

### T83 – Ouvrir le prompteur et y écrire son texte

Statut : ✅ terminée · US-036

> depuis le panneau, « Prompteur » ouvre une fenêtre toujours au premier plan, exclue de la capture, où le créateur écrit ou colle son texte (compteur, 20 000 au plus), retrouvé au lancement suivant.

- [x] 🔵 Réaliser
  ```
  /pulse:implement US-036 T83
  ```
- [x] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T83
  ```
- [x] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-036 T83`

🧪 Ce que vous vérifierez : US-036 critère 3, critère 4 ; le prompteur absent d'une capture (critère 1, partie « jamais dans la vidéo »)
📄 Fichiers concernés : à créer : `src-tauri/src/features/prompter/mod.rs`, `src-tauri/src/features/prompter/domain/prompter_document.rs`, `src-tauri/src/features/prompter/infrastructure/prompter_store.rs`, `src-tauri/src/features/prompter/infrastructure/prompter_window.rs`, `src/app/prompter/prompter.tsx`, `src/features/prompter/ui/containers/prompter.tsx`, `src/shared/lib/prompter-api.ts`, `src-tauri/tests/prompter.rs` · à modifier : `src-tauri/src/lib.rs`, `src-tauri/capabilities/default.json`, `src/app/app.tsx`, `src/features/panel/ui/containers/panel.tsx` · réel : routage dans `src/main.tsx` (et non `app.tsx`, écran provisoire) ; écart : `src/features/prompter/ui/containers/use-prompter-document.ts`, `src/features/prompter/ui/composites/prompter-writer.tsx`, `src/features/prompter/ui/composites/prompter-title-bar.tsx` (fichiers courts), `src-tauri/src/features/recording/domain/notice.rs` (notification « Prompteur indisponible »), `src-tauri/src/features/tray/mod.rs` (réexport), `src/shared/lib/panel-api.ts`, `src/features/panel/ui/containers/panel.test.tsx`

### T84 – Faire défiler le texte à la vitesse choisie

Statut : ✅ terminée · US-036

> dans la vue « Lire », le texte défile en continu vers la ligne de lecture ; Lecture/Pause, Recommencer, vitesse (60 à 300 mots/min) et taille du texte (24 à 72) se règlent et sont gardés.

- ⚠️ Action de votre part : Tests : aucun (défilement d'interface, @manuel ; la règle de bornes est testée en T83)
- [x] 🔵 Réaliser
  ```
  /pulse:implement US-036 T84
  ```
- [x] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T84
  ```
- [x] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-036 T84`

🧪 Ce que vous vérifierez : US-036 critère 1
📄 Fichiers concernés : à créer : `src/features/prompter/ui/composites/prompter-reader.tsx` · à modifier : `src/features/prompter/ui/containers/prompter.tsx`, `src/shared/lib/prompter-api.ts` · écart : `src/features/prompter/ui/containers/use-scroll-playback.ts` (boucle de défilement), `src/features/prompter/ui/containers/use-prompter-document.ts` (vitesse et taille gardées)

### T85 – Lire ou mettre en pause d'un raccourci

Statut : ✅ terminée · US-036

> Ctrl + Alt + Pavé 5 (personnalisable dans Réglages > Raccourcis) lance ou met en pause le défilement depuis n'importe quelle application.

- [x] 🔵 Réaliser
  ```
  /pulse:implement US-036 T85
  ```
- [x] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T85
  ```
- [x] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-036 T85`

🧪 Ce que vous vérifierez : US-036 critère 2
📄 Fichiers concernés : à modifier : `src-tauri/src/features/input/domain/shortcut_action.rs`, `src-tauri/src/startup.rs`, `src/features/prompter/ui/containers/prompter.tsx` · tests : `src-tauri/tests/prompter.rs` · écart : `src-tauri/src/features/prompter/infrastructure/prompter_window.rs` (événement `prompter-toggle`), `src-tauri/src/features/recording/domain/notice.rs` (raccourci déjà pris), `src/shared/lib/prompter-api.ts`, `src/shared/lib/shortcuts-api.ts`, `src-tauri/tests/shortcuts.rs`, `src-tauri/tests/bubble_fullscreen.rs` (rang de la dernière action)

## Fin de US-036

- 🔵 Mettre la nouvelle version en ligne (une fois la première version en ligne) : `/pulse:deploy`
- ⚪ Contrôle de sécurité rapide : `/pulse:security rapide` (ou l'audit complet : `/pulse:security`)
- ⚪ Erreurs rouges dans le code : `/pulse:auto-fix`
- ⚪ Lancer les tests automatiques (s'il y en a) : `/pulse:test`
- ⚪ Vérifier que la mémoire du projet est à jour : `/pulse:memory actualiser`
