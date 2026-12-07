# US-028 – Couper un effet à la fois depuis le panneau – mouzz-windows

> Généré automatiquement à partir de `aidd_docs/tasks/piloter-depuis-l-icone/PLAN-SPEC-US-028-couper-un-effet-a-la-fois.md`. Retour au sommaire : [index.md](../index.md).
> Groupe : piloter-depuis-l-icone · Priorité : Essentiel

### T48 – Couper l'anneau, les effets de clic ou l'affichage des touches un à un dans le panneau

Statut : ⬜ à faire · US-028

> sous l'interrupteur général, « Anneau », « Effets de clic », « Affichage des touches » ; chacun coupe ou rétablit son effet aussitôt, vidéo comprise ; le général coupé les grise sans changer leur position, et rétabli rend les mêmes effets ; à la relance, le préréglage actif décide

- [ ] 🔵 Réaliser
  ```
  /pulse:implement US-028 T48
  ```
- [ ] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T48
  ```
- [ ] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-028 T48`

🧪 Ce que vous vérifierez : US-028 critère 1 – « Effets de clic » coupé : plus d'onde, anneau et touches visibles ; US-028 critère 2 – général coupé puis rétabli : effets de clic toujours coupés, lignes grisées entre-temps ; US-028 critère 3 – anneau coupé en enregistrant : absent de la vidéo dès cet instant ; US-028 critère 4 – relance : effets du « Tutoriel »
📄 Fichiers concernés : à modifier : `src-tauri/src/features/overlay/mod.rs`, `src-tauri/src/features/overlay/infrastructure/overlay_window.rs`, `src-tauri/src/startup.rs`, `src-tauri/src/features/tray/panel_state.rs`, `src/features/panel/ui/containers/panel.tsx`

### T49 – Allumer le projecteur et la bulle caméra depuis le panneau, d'accord avec leur raccourci

Statut : ⬜ à faire · US-028

> « Projecteur » et « Bulle caméra » dans le panneau, coupés au lancement ; Ctrl + Maj + S et l'interrupteur « Projecteur » montrent toujours le même état ; « Bulle caméra » remplace la case de US-027, avec les messages de US-011

- ⚠️ Avant : terminer et enregistrer T48 – Couper l'anneau, les effets de clic ou l'affichage des touches un à un dans le panneau.
- [ ] 🔵 Réaliser
  ```
  /pulse:implement US-028 T49
  ```
- [ ] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T49
  ```
- [ ] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-028 T49`

🧪 Ce que vous vérifierez : US-028 critère 1 – Ctrl + Maj + S puis panneau : « Projecteur » sur actif ; coupé dans le panneau : le projecteur disparaît ; « Bulle caméra » activée : visage dans la bulle ; US-028 critère 4 – relance : projecteur et bulle coupés
📄 Fichiers concernés : à modifier : `src-tauri/src/features/overlay/infrastructure/spotlight_layer.rs`, `src-tauri/src/features/input/infrastructure/hotkey.rs`, `src-tauri/src/features/camera/mod.rs`, `src-tauri/src/features/tray/panel_state.rs`, `src/features/panel/ui/containers/panel.tsx`

## Fin de US-028

- 🔵 Mettre la nouvelle version en ligne (une fois la première version en ligne) : `/pulse:deploy`
- ⚪ Contrôle de sécurité rapide : `/pulse:security rapide` (ou l'audit complet : `/pulse:security`)
- ⚪ Erreurs rouges dans le code : `/pulse:auto-fix`
- ⚪ Lancer les tests automatiques (s'il y en a) : `/pulse:test`
- ⚪ Vérifier que la mémoire du projet est à jour : `/pulse:memory actualiser`
