# US-029 – Choisir son micro depuis le panneau – mouzz-windows

> Généré automatiquement à partir de `aidd_docs/tasks/piloter-depuis-l-icone/PLAN-SPEC-US-029-choisir-son-micro-depuis-le-panneau.md`. Retour au sommaire : [index.md](../index.md).
> Groupe : piloter-depuis-l-icone · Priorité : Essentiel

### T50 – Choisir son micro dans le panneau et l'entendre dans la vidéo suivante

Statut : ⬜ à faire · US-029

> la ligne « Micro » du panneau ouvre une liste déroulante, « Micro par défaut de Windows » en tête (choix de départ), puis les micros branchés ; le micro choisi enregistre la voix de l'enregistrement suivant ; choisi pendant un enregistrement : « au prochain enregistrement » ; gardé à la relance

- [ ] 🔵 Réaliser
  ```
  /pulse:implement US-029 T50
  ```
- [ ] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T50
  ```
- [ ] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-029 T50`

🧪 Ce que vous vérifierez : US-029 critère 1 – deux micros, « Rode NT-USB » (ou un casque) choisi : la vidéo a la voix de ce micro ; relance : toujours choisi ; US-029 critère 2 – choisi en cours d'enregistrement : « au prochain enregistrement », voix en cours inchangée
📄 Fichiers concernés : à créer : `src-tauri/src/features/recording/infrastructure/microphone_list.rs`, `src/features/panel/ui/composites/mic-select.tsx`, `src/shared/ui/select.tsx` · à modifier : `src-tauri/src/features/recording/infrastructure/microphone.rs`, `src-tauri/src/features/settings/mod.rs`, `src-tauri/src/features/tray/panel_state.rs`, `src/features/panel/ui/containers/panel.tsx`

### T51 – Voir la jauge du micro, une liste à jour, et être prévenu quand le micro manque

Statut : ⬜ à faire · US-029

> panneau ouvert, une petite jauge montre le niveau du micro choisi et la liste suit les micros branchés ou débranchés ; micro choisi absent au démarrage : voix sur le micro par défaut et notification ; aucun micro : « Aucun micro trouvé », l'enregistrement sans voix passe par l'avertissement de US-005

- ⚠️ Avant : terminer et enregistrer T50 – Choisir son micro dans le panneau et l'entendre dans la vidéo suivante.
- [ ] 🔵 Réaliser
  ```
  /pulse:implement US-029 T51
  ```
- [ ] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T51
  ```
- [ ] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-029 T51`

🧪 Ce que vous vérifierez : US-029 critère 3 – « Rode NT-USB » choisi puis débranché, enregistrement : voix sur le micro par défaut, notification ; US-029 critère 4 – aucun micro : « Aucun micro trouvé », « Enregistrer » mène à l'avertissement « Enregistrer sans voix » ; jauge qui bouge en parlant ; micro branché panneau ouvert : il apparaît
📄 Fichiers concernés : à modifier : `src-tauri/src/features/recording/infrastructure/mic_level.rs`, `src-tauri/src/features/tray/panel_window.rs`, `src-tauri/src/features/recording/infrastructure/microphone.rs`, `src-tauri/src/features/recording/domain/notice.rs`, `src/features/panel/ui/composites/mic-select.tsx`

## Fin de US-029

- 🔵 Mettre la nouvelle version en ligne (une fois la première version en ligne) : `/pulse:deploy`
- ⚪ Contrôle de sécurité rapide : `/pulse:security rapide` (ou l'audit complet : `/pulse:security`)
- ⚪ Erreurs rouges dans le code : `/pulse:auto-fix`
- ⚪ Lancer les tests automatiques (s'il y en a) : `/pulse:test`
- ⚪ Vérifier que la mémoire du projet est à jour : `/pulse:memory actualiser`
