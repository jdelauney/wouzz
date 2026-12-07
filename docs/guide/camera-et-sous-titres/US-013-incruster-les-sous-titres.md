# US-013 – Incruster les sous-titres dans la vidéo – mouzz-windows

> Généré automatiquement à partir de `aidd_docs/tasks/camera-et-sous-titres/PLAN-SPEC-US-013-incruster-les-sous-titres.md`. Retour au sommaire : [index.md](../index.md).
> Groupe : camera-et-sous-titres · Priorité : Essentiel

### T41 – « Créer une version sous-titrée » et lire les sous-titres dans l'image

Statut : ⬜ à faire · US-013

> le bouton « Créer une version sous-titrée » de la fenêtre de fin crée `<nom> (sous-titres).mp4` à côté de l'original : chaque réplique du `.srt` (tel qu'il est sur le disque) écrite en blanc sur un bandeau sombre, en bas et centrée, hauteur ≈ 1/20 de l'image ; même définition, fluidité et son ; original intact ; « Ouvrir » lit la version

- [ ] 🔵 Réaliser
  ```
  /pulse:implement US-013 T41
  ```
- [ ] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T41
  ```
- [ ] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-013 T41`

🧪 Ce que vous vérifierez : US-013 critère 1 – tutoriel fictif avec `.srt` : la version apparaît, réplique de 1 min 12 lisible à 1 min 12 sur fond blanc de tableur ; mot corrigé au Bloc-notes repris ; original sans sous-titres ; propriétés du fichier : même définition et images par seconde
📄 Fichiers concernés : à créer : `src-tauri/src/features/captions/domain/srt_reader.rs`, `src-tauri/src/features/captions/domain/burn_layout.rs`, `src-tauri/src/features/captions/infrastructure/subtitled_video.rs`, `src-tauri/tests/burn_layout.rs` · à modifier : `src-tauri/src/features/captions/mod.rs`, `src-tauri/src/features/recording/infrastructure/finish_commands.rs`, `src-tauri/Cargo.toml`, `src/features/recording/ui/composites/finish-actions.tsx`, `src/shared/lib/finish-api.ts`

### T42 – Suivre la création, l'annuler, et un message clair en cas d'échec

Statut : ⬜ à faire · US-013

> « Version sous-titrée… 45 % » et « Annuler » dans la fenêtre de fin ; annulée, fermée ou en échec (disque plein, `.srt` illisible) : message clair, aucun fichier à moitié écrit, original intact

- ⚠️ Avant : terminer et enregistrer T41 – « Créer une version sous-titrée » et lire les sous-titres dans l'image.
- [ ] 🔵 Réaliser
  ```
  /pulse:implement US-013 T42
  ```
- [ ] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T42
  ```
- [ ] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-013 T42`

🧪 Ce que vous vérifierez : US-013 critère 1 – l'avancement monte ; « Annuler » à 30 % : aucun « (sous-titres) », original lisible ; `.srt` vidé à la main : message, aucun fichier
📄 Fichiers concernés : à modifier : `src-tauri/src/features/captions/infrastructure/subtitled_video.rs`, `src-tauri/src/features/captions/mod.rs`, `src/features/recording/ui/composites/finish-status.tsx`, `src/shared/lib/finish-api.ts`

### T43 – Des sous-titres jamais cachés par la bulle caméra

Statut : ⬜ à faire · US-013

> la place et la taille de la bulle sont notées pendant l'enregistrement ; dans la version sous-titrée, une réplique qui croiserait la bulle passe juste au-dessus d'elle, centrée ; bulle absente ou sur un autre écran : en bas

- ⚠️ Avant : terminer et enregistrer T42 – Suivre la création, l'annuler, et un message clair en cas d'échec.
- [ ] 🔵 Réaliser
  ```
  /pulse:implement US-013 T43
  ```
- [ ] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T43
  ```
- [ ] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-013 T43`

🧪 Ce que vous vérifierez : US-013 critère 2 – bulle en bas à droite, puis déplacée en bas à gauche pendant l'enregistrement : chaque réplique entièrement visible, au-dessus de la bulle
📄 Fichiers concernés : à modifier : `src-tauri/src/features/camera/mod.rs`, `src-tauri/src/features/recording/finish.rs`, `src-tauri/src/features/captions/domain/burn_layout.rs`, `src-tauri/tests/burn_layout.rs`

### T44 – Sans .srt, proposer de générer d'abord les sous-titres

Statut : ⬜ à faire · US-013

> sans `.srt`, le bouton ouvre une petite fenêtre « Cette vidéo n'a pas encore de sous-titres. Les générer d'abord ? », qui prévient si le son du PC a été enregistré ; « Générer les sous-titres » transcrit la piste son de la vidéo (US-012 : avancement, aucune parole), puis crée la version sous-titrée ; « Annuler » : rien n'est créé

- ⚠️ Avant : terminer et enregistrer T43 – Des sous-titres jamais cachés par la bulle caméra.
- ⚠️ Action de votre part : Tests : scénarios `@manuel` « Vidéo sans .srt… », « Vidéo avec le son du PC… », « Générer les sous-titres… », « Proposition refusée… » ; la conversion de la piste son en 16 kHz mono reprend la fonction testée en T37
- [ ] 🔵 Réaliser
  ```
  /pulse:implement US-013 T44
  ```
- [ ] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T44
  ```
- [ ] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-013 T44`

🧪 Ce que vous vérifierez : US-013 critère 3 – vidéo enregistrée « Sous-titres » décoché : la proposition s'ouvre ; avec le son du PC : elle prévient ; « Générer » : `.srt` puis version sous-titrée ; « Annuler » : aucun fichier
📄 Fichiers concernés : à créer : `src-tauri/src/features/captions/infrastructure/video_sound.rs`, `src-tauri/src/features/captions/infrastructure/captions_prompt_window.rs`, `src/app/captions-prompt/captions-prompt.tsx` · à modifier : `src-tauri/src/features/captions/mod.rs`, `src/main.tsx`, `src-tauri/capabilities/default.json`

## Fin de US-013

- 🔵 Mettre la nouvelle version en ligne (une fois la première version en ligne) : `/pulse:deploy`
- ⚪ Contrôle de sécurité rapide : `/pulse:security rapide` (ou l'audit complet : `/pulse:security`)
- ⚪ Erreurs rouges dans le code : `/pulse:auto-fix`
- ⚪ Lancer les tests automatiques (s'il y en a) : `/pulse:test`
- ⚪ Vérifier que la mémoire du projet est à jour : `/pulse:memory actualiser`
