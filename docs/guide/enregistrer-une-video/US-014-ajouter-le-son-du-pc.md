# US-014 – Ajouter le son du PC – mouzz-windows

> Généré automatiquement à partir de `aidd_docs/tasks/enregistrer-une-video/PLAN-SPEC-US-014-ajouter-le-son-du-pc.md`. Retour au sommaire : [index.md](../index.md).
> Groupe : enregistrer-une-video · Priorité : Essentiel

### T30 – Cocher « Son du PC » et l'entendre dans la vidéo, mélangé à la voix

Statut : ⬜ à faire · US-014

> la case « Son du PC » du menu de l'icône, décochée au lancement ; cochée au démarrage, la vidéo contient le son du PC mélangé à la voix, baissé quand elle parle, calé sur l'image ; décochée, rien du PC n'y entre

- [ ] 🔵 Réaliser
  ```
  /pulse:implement US-014 T30
  ```
- [ ] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T30
  ```
- [ ] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-014 T30`

🧪 Ce que vous vérifierez : US-014 critère 1 – case cochée, alerte Outlook en parlant : voix et sonnerie dans la vidéo, voix compréhensible ; US-014 critère 2 – décochée : voix seule ; relance : décochée ; US-014 critère 3 – case cochée, 2 min sans son : vidéo valide, voix intacte
📄 Fichiers concernés : à créer : `src-tauri/src/features/recording/domain/audio_mix.rs`, `src-tauri/src/features/recording/infrastructure/system_sound.rs`, `src-tauri/tests/audio_mix.rs` · à modifier : `src-tauri/src/features/recording/voice_feed.rs`, `src-tauri/src/features/recording/infrastructure/screen_recorder.rs`, `src-tauri/src/features/tray/menu_items.rs`, `src-tauri/src/features/tray/mod.rs`

### T31 – Voir le son du PC dans la barre, et l'enregistrer sans voix ou sans sortie son

Statut : ⬜ à faire · US-014

> icône de haut-parleur dans la barre d'enregistrement ; case changée pendant un enregistrement : « au prochain enregistrement » ; « Enregistrer sans voix » garde le son du PC ; sans sortie son : voix seule et notification

- ⚠️ Avant : terminer et enregistrer T30 – Cocher « Son du PC » et l'entendre dans la vidéo, mélangé à la voix.
- ⚠️ Action de votre part : Tests : aucun (rythme rapide : comportement visible, scénarios `@manuel`) ; les tests vitest de `recording-pill` restent verts
- [ ] 🔵 Réaliser
  ```
  /pulse:implement US-014 T31
  ```
- [ ] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T31
  ```
- [ ] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-014 T31`

🧪 Ce que vous vérifierez : US-014 critère 1 – barre d'enregistrement : icône de haut-parleur ; sans micro, « Enregistrer sans voix » : la sonnerie s'entend ; US-014 critère 2 – case cochée en cours : « au prochain enregistrement », vidéo en cours sans son du PC ; US-014 critère 3 – sans haut-parleur ni casque : notification, voix seule
📄 Fichiers concernés : à modifier : `src-tauri/src/features/recording/infrastructure/screen_recorder.rs`, `src-tauri/src/features/recording/domain/notice.rs`, `src-tauri/src/features/tray/menu_items.rs`, `src/features/recording/ui/composites/recording-pill.tsx`, `src/shared/lib/recording-api.ts`

## Fin de US-014

- 🔵 Mettre la nouvelle version en ligne (une fois la première version en ligne) : `/pulse:deploy`
- ⚪ Contrôle de sécurité rapide : `/pulse:security rapide` (ou l'audit complet : `/pulse:security`)
- ⚪ Erreurs rouges dans le code : `/pulse:auto-fix`
- ⚪ Lancer les tests automatiques (s'il y en a) : `/pulse:test`
- ⚪ Vérifier que la mémoire du projet est à jour : `/pulse:memory actualiser`
