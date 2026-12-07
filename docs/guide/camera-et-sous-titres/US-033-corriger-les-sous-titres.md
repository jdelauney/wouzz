# US-033 – Corriger les sous-titres avant de les incruster – mouzz-windows

> Généré automatiquement à partir de `aidd_docs/tasks/camera-et-sous-titres/PLAN-SPEC-US-033-corriger-les-sous-titres.md`. Retour au sommaire : [index.md](../index.md).
> Groupe : camera-et-sous-titres · Priorité : Essentiel

### T69 – Corriger le texte des phrases et l'enregistrer dans le .srt

Statut : ⬜ à faire · US-033

> « Corriger les sous-titres » dans la fenêtre de fin (si un `.srt` existe) ouvre la fenêtre de l'éditeur : une ligne par phrase, heure et texte ; « Enregistrer » écrit le `.srt` (deux lignes au plus, phrase vidée retirée, heures inchangées, échec sans dommage) ; « Fermer » avec des corrections non enregistrées : « Enregistrer », « Ne pas enregistrer », « Annuler »

- [ ] 🔵 Réaliser
  ```
  /pulse:implement US-033 T69
  ```
- [ ] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T69
  ```
- [ ] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-033 T69`

🧪 Ce que vous vérifierez : US-033 critère 1 – « dinamique » corrigé, enregistré : `.srt` corrigé, version sous-titrée qui le montre ; US-033 critère 2 – « euh voilà » vidé : phrase absente ; US-033 critère 3 – fermeture sans enregistrer : avertissement ; `.srt` ouvert dans un autre logiciel : message, corrections gardées
📄 Fichiers concernés : à créer : `src-tauri/src/features/captions/domain/caption_edit.rs`, `src-tauri/src/features/captions/infrastructure/captions_editor_window.rs`, `src/app/captions-editor/captions-editor.tsx`, `src/shared/lib/captions-api.ts`, `src-tauri/tests/caption_edit.rs` · à modifier : `src/features/recording/ui/containers/finish.tsx`, `src-tauri/capabilities/default.json`, `src/main.tsx`

### T70 – Réécouter une phrase dans le lecteur de l'éditeur

Statut : ⬜ à faire · US-033

> un lecteur de la vidéo en haut de l'éditeur ; cliquer une phrase y saute et lit la vidéo ; la vidéo est servie par le protocole `asset`, pour ce seul fichier

- ⚠️ Avant : terminer et enregistrer T69 – Corriger le texte des phrases et l'enregistrer dans le .srt.
- [ ] 🔵 Réaliser
  ```
  /pulse:implement US-033 T70
  ```
- [ ] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T70
  ```
- [ ] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-033 T70`

🧪 Ce que vous vérifierez : US-033 critère 1 – clic sur la phrase de 01:24 : la vidéo s'y lit ; installeur : la lecture marche avec la CSP ; une autre vidéo du dossier n'est pas lisible par l'éditeur
📄 Fichiers concernés : à modifier : `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json`, `src-tauri/src/features/captions/infrastructure/captions_editor_window.rs`, `src/app/captions-editor/captions-editor.tsx`

### T71 – Remplacer un mot partout et revenir au texte d'origine

Statut : ⬜ à faire · US-033

> « Remplacer » un mot ou une expression dans toutes les phrases (phrase trop longue signalée et laissée) ; la transcription de départ gardée au premier enregistrement ; « Revenir au texte d'origine » la remet dans l'éditeur après confirmation ; l'origine suit le renommage de la vidéo

- ⚠️ Avant : terminer et enregistrer T70 – Réécouter une phrase dans le lecteur de l'éditeur.
- [ ] 🔵 Réaliser
  ```
  /pulse:implement US-033 T71
  ```
- [ ] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T71
  ```
- [ ] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-033 T71`

🧪 Ce que vous vérifierez : US-033 critère 1 – « dinamique » dans trois phrases, remplacé : trois phrases corrigées ; corrections enregistrées, « Revenir au texte d'origine », confirmé : transcription de départ ; vidéo renommée : retour à l'origine toujours possible
📄 Fichiers concernés : à créer : `src-tauri/src/features/captions/infrastructure/caption_origin_store.rs` · à modifier : `src-tauri/src/features/captions/domain/caption_edit.rs`, `src/app/captions-editor/captions-editor.tsx`, `src-tauri/tests/caption_edit.rs`

## Fin de US-033

- 🔵 Mettre la nouvelle version en ligne (une fois la première version en ligne) : `/pulse:deploy`
- ⚪ Contrôle de sécurité rapide : `/pulse:security rapide` (ou l'audit complet : `/pulse:security`)
- ⚪ Erreurs rouges dans le code : `/pulse:auto-fix`
- ⚪ Lancer les tests automatiques (s'il y en a) : `/pulse:test`
- ⚪ Vérifier que la mémoire du projet est à jour : `/pulse:memory actualiser`
