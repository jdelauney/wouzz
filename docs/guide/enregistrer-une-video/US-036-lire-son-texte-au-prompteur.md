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

### T87 – Lire exactement comme dans le projet « prompter »

Statut : ✅ terminée · US-036

> la vue « Lire » reprend tout le rendu et le moteur de `E:/IA-PULSE/projets/prompter` : Markdown, poids et pauses, ligne par calques, mot par mot, karaoké, surligneur, fondu, estompage, ligne de repère, miroir, compte à rebours, molette, touches, sections, temps, reprise, plein écran.

- [x] 🔵 Réaliser
  ```
  /pulse:implement US-036 T87
  ```
- [x] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T87
  ```
- [x] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-036 T87`

🧪 Ce que vous vérifierez : US-036 critères 1, 5 et 6
📄 Fichiers concernés : à créer : `src/features/prompter/domain/`, `src/features/prompter/ui/composites/`, `src/features/prompter/ui/containers/` · à modifier : `src/features/prompter/ui/containers/prompter.tsx`, `package.json` (`marked` 18.0.9, accord du créateur)

### T88 – Régler le prompteur dans les Réglages

Statut : ✅ terminée · US-036

> une rubrique « Prompteur » dans les Réglages porte toutes les préférences d'apparence et de lecture ; le prompteur ouvert les suit aussitôt ; elles sont gardées, comme la place de la fenêtre et la position de lecture.

- [x] 🔵 Réaliser
  ```
  /pulse:implement US-036 T88
  ```
- [x] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T88
  ```
- [x] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-036 T88`

🧪 Ce que vous vérifierez : US-036 critère 7
📄 Fichiers concernés : à créer : `src-tauri/src/features/prompter/domain/prompter_preferences.rs`, `src-tauri/src/features/prompter/infrastructure/prompter_preferences_store.rs`, `src/shared/lib/prompter-preferences-api.ts`, `src/features/settings/ui/containers/prompter-pane.tsx` · à modifier : `src-tauri/src/features/prompter/infrastructure/prompter_window.rs`, `src-tauri/src/lib.rs`, `src/features/settings/ui/containers/settings.tsx`, `src-tauri/tests/prompter.rs`

### T89 – Cacher les commandes derrière une icône

Statut : ✅ terminée · US-036

> en lecture, seule une petite icône « Commandes » est visible ; un clic ouvre ou ferme une barre de petits boutons (Lecture, Début, vitesse, taille, section, temps, Écrire).

- [x] 🔵 Réaliser
  ```
  /pulse:implement US-036 T89
  ```
- [x] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T89
  ```
- [x] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-036 T89`

🧪 Ce que vous vérifierez : US-036 critère 8
📄 Fichiers concernés : à modifier : `src/features/prompter/ui/composites/prompter-controls.tsx`, `src/features/prompter/ui/composites/prompter-reader.tsx`

### T90 – Barre tout en bas, opacités du fond et du texte

Statut : ✅ terminée · US-036

> la barre de commandes s'ouvre au bas de la fenêtre avec un bouton « Fermer » ; l'opacité du fond et celle du texte se règlent dans Réglages > Prompteur.

- [x] 🔵 Réaliser
  ```
  /pulse:implement US-036 T90
  ```
- [x] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T90
  ```
- [x] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-036 T90`

🧪 Ce que vous vérifierez : US-036 critères 7 et 8
📄 Fichiers concernés : à modifier : `src/features/prompter/ui/composites/prompter-controls.tsx`, `src/features/prompter/ui/composites/teleprompter.tsx`, `src/features/prompter/ui/composites/vertical-stage.tsx`, `src/features/settings/ui/sections/prompter-window-section.tsx`, `src-tauri/src/features/prompter/domain/prompter_appearance.rs`, `src-tauri/tests/prompter.rs`

## Fin de US-036

- 🔵 Mettre la nouvelle version en ligne (une fois la première version en ligne) : `/pulse:deploy`
- ⚪ Contrôle de sécurité rapide : `/pulse:security rapide` (ou l'audit complet : `/pulse:security`)
- ⚪ Erreurs rouges dans le code : `/pulse:auto-fix`
- ⚪ Lancer les tests automatiques (s'il y en a) : `/pulse:test`
- ⚪ Vérifier que la mémoire du projet est à jour : `/pulse:memory actualiser`
