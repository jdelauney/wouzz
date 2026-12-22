# US-041 – Savoir qu'une nouvelle version existe – mouzz-windows

> Généré automatiquement à partir de `aidd_docs/tasks/regler-et-memoriser/PLAN-SPEC-US-041-savoir-qu-une-nouvelle-version-existe.md`. Retour au sommaire : [index.md](../index.md).
> Groupe : regler-et-memoriser · Priorité : Essentiel

### T104 – Annoncer la nouvelle version dans le panneau

Statut : ✅ terminée · US-041

> au lancement, Wouzz vérifie sans rien retarder ; si une version plus récente existe, le panneau montre « Version 0.3.0 disponible » et ouvre sa page de téléchargement.

- [x] 🔵 Réaliser
  ```
  /pulse:implement US-041 T104
  ```
- [x] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T104
  ```
- [x] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-041 T104`

🧪 Ce que vous vérifierez : US-041 critères 1 et 3 – `WOUZZ_DEV_INSTALLED_VERSION=0.1.0` puis lancement : le panneau annonce la version publiée (0.2.0) et le clic ouvre sa page ; sans connexion : aucun message.
📄 Fichiers concernés : à créer : `src-tauri/src/features/updates/mod.rs`, `src-tauri/src/features/updates/domain/app_version.rs`, `src-tauri/src/features/updates/domain/update_status.rs`, `src-tauri/src/features/updates/infrastructure/github_release.rs`, `src-tauri/src/features/updates/infrastructure/update_commands.rs`, `src-tauri/tests/update_check.rs`, `src/shared/lib/updates-api.ts`, `src/features/panel/ui/containers/update-notice.tsx` · à modifier : `src-tauri/src/lib.rs`, `src/features/panel/ui/containers/panel.tsx`, `src/features/panel/ui/containers/panel.test.tsx` · écart justifié : plus de 3 fichiers, car c'est la première tranche visible d'un module neuf ; `panel.test.tsx` reçoit le faux cœur des mises à jour

### T105 – Vérifier à la demande dans « À propos »

Statut : ✅ terminée · US-041

> une rubrique « À propos » montre la version installée, vérifie à la demande et répond toujours clairement, avec le lien si une version existe.

- ⚠️ Action de votre part : Tests : treize rubriques (`settings.test.tsx`) ; hauteur 728 (`settings_window.rs`) ; une seule vérification à la fois (service) ; le reste est `@manuel`.
- [x] 🔵 Réaliser
  ```
  /pulse:implement US-041 T105
  ```
- [x] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T105
  ```
- [x] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-041 T105`

🧪 Ce que vous vérifierez : US-041 critères 1, 2 et 3 – « Vérifier les mises à jour » donne « Wouzz est à jour », la version disponible avec son lien, ou « Impossible de vérifier les mises à jour. Vérifiez votre connexion, puis réessayez. » ; les treize rubriques se voient sans défilement.
📄 Fichiers concernés : à créer : `src/features/settings/ui/containers/about-pane.tsx`, `src/features/settings/ui/sections/about-section.tsx` (présentation séparée, comme les autres rubriques) · à modifier : `src-tauri/tests/update_check.rs`, `src/features/settings/ui/categories.ts`, `src/features/settings/ui/containers/settings.tsx`, `src/features/settings/ui/containers/settings.test.tsx`, `src-tauri/src/features/settings/infrastructure/settings_window.rs`, `src-tauri/src/features/updates/mod.rs`, `src-tauri/src/features/updates/infrastructure/update_commands.rs`, `src-tauri/src/lib.rs`, `src/shared/lib/updates-api.ts`

### T106 – Désactiver la vérification au lancement

Statut : ✅ terminée · US-041

> un interrupteur « Vérifier les mises à jour au lancement », actif au départ et gardé d'un lancement à l'autre, avec sa phrase sur l'accès à Internet ; les documents du projet disent la même chose.

- [x] 🔵 Réaliser
  ```
  /pulse:implement US-041 T106
  ```
- [x] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T106
  ```
- [x] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-041 T106`

🧪 Ce que vous vérifierez : US-041 critère 4 – interrupteur coupé, Wouzz relancé avec une ancienne version simulée : le panneau n'annonce rien ; « Vérifier les mises à jour » marche toujours.
📄 Fichiers concernés : à créer : `src/features/settings/ui/containers/use-startup-check.ts` · à modifier : `src-tauri/tests/settings_store.rs`, `src-tauri/src/features/settings/infrastructure/appearance_commands.rs` (contrôle de la fenêtre partagé), `src/features/settings/ui/composites/switch-field.tsx` (phrase sous l'interrupteur), `src/features/settings/ui/sections/about-section.tsx`, `src/features/settings/ui/containers/settings.test.tsx`, `src-tauri/src/features/settings/domain/settings.rs`, `src-tauri/src/features/settings/mod.rs`, `src-tauri/src/features/updates/infrastructure/update_commands.rs`, `src-tauri/src/lib.rs`, `src/shared/lib/updates-api.ts`, `src/features/settings/ui/containers/about-pane.tsx`, `README.md`, `docs/technical.md`, `docs/prd.md`, `aidd_docs/memory/project.md`

## Fin de US-041

- 🔵 Mettre la nouvelle version en ligne (une fois la première version en ligne) : `/pulse:deploy`
- ⚪ Contrôle de sécurité rapide : `/pulse:security rapide` (ou l'audit complet : `/pulse:security`)
- ⚪ Erreurs rouges dans le code : `/pulse:auto-fix`
- ⚪ Lancer les tests automatiques (s'il y en a) : `/pulse:test`
- ⚪ Vérifier que la mémoire du projet est à jour : `/pulse:memory actualiser`
