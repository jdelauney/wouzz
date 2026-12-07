# US-012 – Générer les sous-titres en français – mouzz-windows

> Généré automatiquement à partir de `aidd_docs/tasks/camera-et-sous-titres/PLAN-SPEC-US-012-generer-les-sous-titres.md`. Retour au sommaire : [index.md](../index.md).
> Groupe : camera-et-sous-titres · Priorité : Essentiel

### T37 – Cocher « Sous-titres » et trouver le .srt de sa voix à côté de la vidéo

Statut : ⬜ à faire · US-012

> la case « Sous-titres » du menu de l'icône, gardée d'un lancement à l'autre ; cochée, l'arrêt de l'enregistrement produit `<nom de la vidéo>.srt` en français, de la voix seule, répliques de deux lignes de 42 caractères au plus, de 1 à 7 s, calées sur la vidéo (modèle posé à la main pour cette tâche)

- [ ] 🔵 Réaliser
  ```
  /pulse:implement US-012 T37
  ```
- [ ] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T37
  ```
- [ ] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-012 T37`

🧪 Ce que vous vérifierez : US-012 critère 1 – tutoriel fictif de 8 min : `TCD – épisode 1.srt` à côté de la vidéo, « tableau croisé dynamique » bien écrit, réplique de 1 min 12 calée à une demi-seconde ; son du PC coché avec une vidéo qui parle : seules les paroles du créateur ; case décochée : aucun `.srt` ; relance : case gardée
📄 Fichiers concernés : à créer : `src-tauri/src/features/captions/mod.rs`, `src-tauri/src/features/captions/domain/caption_cues.rs`, `src-tauri/src/features/captions/infrastructure/whisper_transcriber.rs`, `src-tauri/src/features/captions/infrastructure/voice_copy.rs`, `src-tauri/tests/caption_cues.rs` · à modifier : `src-tauri/Cargo.toml`, `src-tauri/src/features/recording/voice_feed.rs`, `src-tauri/src/features/recording/finish.rs`, `src-tauri/src/features/settings/mod.rs`, `src-tauri/src/features/tray/menu_items.rs`, `src-tauri/src/features/tray/mod.rs`, `src-tauri/src/lib.rs`

### T38 – Suivre « Transcription… 45 % » dans la fenêtre de fin, et pouvoir l'annuler

Statut : ⬜ à faire · US-012

> la fenêtre de fin affiche sous le nom de la vidéo l'avancement de la transcription, puis « Sous-titres créés » ; « Annuler » l'arrête, aucun `.srt`, vidéo intacte ; une transcription en cours n'empêche pas un nouvel enregistrement ; Wouzz quitté : rien de partiel

- ⚠️ Avant : terminer et enregistrer T37 – Cocher « Sous-titres » et trouver le .srt de sa voix à côté de la vidéo.
- ⚠️ Action de votre part : Tests : les tests vitest de la fenêtre de fin restent verts ; un test vitest de l'affichage de l'avancement et du résultat ; scénario `@manuel` « Transcription annulée à 30 %… »
- [ ] 🔵 Réaliser
  ```
  /pulse:implement US-012 T38
  ```
- [ ] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T38
  ```
- [ ] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-012 T38`

🧪 Ce que vous vérifierez : US-012 critère 1 – arrêt : « Transcription… n % » qui avance, puis « Sous-titres créés » ; « Annuler » à 30 % : aucun `.srt`, vidéo lisible ; nouvel enregistrement pendant la transcription : il démarre
📄 Fichiers concernés : à modifier : `src-tauri/src/features/captions/mod.rs`, `src-tauri/src/features/recording/infrastructure/finish_commands.rs`, `src/features/recording/ui/composites/finish-status.tsx`, `src/shared/lib/finish-api.ts`

### T39 – À la première coche, télécharger le modèle une fois, annoncé avec sa taille

Statut : ⬜ à faire · US-012

> modèle absent, cocher « Sous-titres » ouvre une petite fenêtre de Wouzz qui annonce le téléchargement et sa taille ; « Télécharger » le lance avec son avancement, empreinte vérifiée ; « Annuler », hors ligne, coupure ou empreinte fausse : message, rien de gardé, case décochée ; ensuite la transcription marche en mode Avion

- ⚠️ Avant : terminer et enregistrer T38 – Suivre « Transcription… 45 % » dans la fenêtre de fin, et pouvoir l'annuler.
- ⚠️ Action de votre part : Tests : intégration (doublure de `ModelSource`) : « téléchargement interrompu », « empreinte fausse refusée », « modèle présent : aucun téléchargement » ; scénarios `@manuel` « Première coche… »
- [ ] 🔵 Réaliser
  ```
  /pulse:implement US-012 T39
  ```
- [ ] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T39
  ```
- [ ] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-012 T39`

🧪 Ce que vous vérifierez : US-012 critère 2 – modèle effacé, première coche : fenêtre avec la taille, rien avant « Télécharger » ; mode Avion à la première coche : message, case décochée ; une fois téléchargé, mode Avion : la transcription aboutit
📄 Fichiers concernés : à créer : `src-tauri/src/features/captions/infrastructure/model_download.rs`, `src-tauri/src/features/captions/infrastructure/model_window.rs`, `src/app/caption-model/caption-model.tsx` · à modifier : `src-tauri/src/features/captions/mod.rs`, `src-tauri/src/features/tray/mod.rs`, `src-tauri/Cargo.toml`, `src-tauri/capabilities/default.json`, `src/main.tsx`

### T40 – « Aucune parole détectée », .srt renommé avec la vidéo, et messages d'erreur

Statut : ⬜ à faire · US-012

> sans voix ou sans parole, la fenêtre de fin dit « Aucune parole détectée » et aucun fichier n'est créé (inventions de whisper sur un silence écartées) ; renommer la vidéo renomme son `.srt` ; disque plein ou transcription impossible : message clair, vidéo intacte

- ⚠️ Avant : terminer et enregistrer T39 – À la première coche, télécharger le modèle une fois, annoncé avec sa taille.
- ⚠️ Action de votre part : Tests : unitaire : « segments vides ou de silence écartés », « aucune réplique : aucun fichier », « nom du .srt qui suit la vidéo » ; `video_rename` reste vert ; scénarios `@manuel` « Vidéo enregistrée sans voix… », « Une minute de silence… »
- [ ] 🔵 Réaliser
  ```
  /pulse:implement US-012 T40
  ```
- [ ] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T40
  ```
- [ ] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-012 T40`

🧪 Ce que vous vérifierez : US-012 critère 3 – « Enregistrer sans voix » et une minute de silence : « Aucune parole détectée », aucun `.srt` ; US-012 critère 1 – renommée « TCD – épisode 2 » : `TCD – épisode 2.srt`
📄 Fichiers concernés : à modifier : `src-tauri/src/features/captions/domain/caption_cues.rs`, `src-tauri/src/features/recording/domain/video_rename.rs`, `src-tauri/src/features/recording/infrastructure/finish_commands.rs`, `src/features/recording/ui/composites/finish-status.tsx`

## Fin de US-012

- 🔵 Mettre la nouvelle version en ligne (une fois la première version en ligne) : `/pulse:deploy`
- ⚪ Contrôle de sécurité rapide : `/pulse:security rapide` (ou l'audit complet : `/pulse:security`)
- ⚪ Erreurs rouges dans le code : `/pulse:auto-fix`
- ⚪ Lancer les tests automatiques (s'il y en a) : `/pulse:test`
- ⚪ Vérifier que la mémoire du projet est à jour : `/pulse:memory actualiser`
