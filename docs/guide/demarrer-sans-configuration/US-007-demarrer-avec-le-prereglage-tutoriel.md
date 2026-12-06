# US-007 – Démarrer avec le préréglage « Tutoriel » – mouzz-windows

> Généré automatiquement à partir de `aidd_docs/tasks/demarrer-sans-configuration/PLAN-SPEC-US-007-demarrer-avec-le-prereglage-tutoriel.md`. Retour au sommaire : [index.md](../index.md).
> Groupe : demarrer-sans-configuration · Priorité : Indispensable

### T17 – Retrouver « Tutoriel » actif à chaque lancement, même avec des réglages abîmés

Statut : ✅ terminée · US-007

> les réglages sont gardés dans `%APPDATA%\Wouzz\settings.json` ; au lancement, le préréglage « Tutoriel » est appliqué (anneau, clics, touches, micro, 1080p) ; un fichier absent ou abîmé redonne les réglages par défaut sans planter

- [x] 🔵 Réaliser
  ```
  /pulse:implement US-007 T17
  ```
- [x] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T17
  ```
- [x] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-007 T17`

🧪 Ce que vous vérifierez : US-007 critère 2 – avec `onboarding_done` à vrai, relancer : pas d'accueil, anneau, clics et touches actifs ; remplacer le fichier par du texte quelconque : Wouzz démarre avec « Tutoriel »
📄 Fichiers concernés : à créer : `src-tauri/src/features/settings/mod.rs`, `src-tauri/src/features/settings/domain/presets.rs`, `src-tauri/src/features/settings/infrastructure/settings_store.rs`, `src-tauri/tests/settings_store.rs` · à modifier : `src-tauri/src/lib.rs`, `src-tauri/src/features/overlay/mod.rs`

### T18 – Être accueilli en 2 étapes au premier lancement

Statut : ✅ terminée · US-007

> au premier lancement, la fenêtre d'accueil montre l'étape 1 (carte « Tutoriel » déjà choisie, ce qu'elle active), « Suivant », puis l'étape 2 avec le rappel « Démarrez un enregistrement depuis l'icône près de l'horloge, ou avec Ctrl + Maj + R » et « Terminer » ; « Terminer » mémorise l'accueil et montre l'icône ; fermer l'accueil avant ferme Wouzz

- ⚠️ Action de votre part : Tests : « Accueil fermé avant « Terminer » : Wouzz se ferme, l'accueil revient au lancement suivant » (intégration) ; « Premier lancement, « Tutoriel » choisi : prêt à enregistrer » est `@manuel`
- [x] 🔵 Réaliser
  ```
  /pulse:implement US-007 T18
  ```
- [x] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T18
  ```
- [x] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-007 T18`

🧪 Ce que vous vérifierez : US-007 critère 1 – supprimer `settings.json`, lancer : accueil ; « Suivant », « Terminer » : icône près de l'horloge, anneau, clics et touches actifs ; fermer l'accueil à l'étape 2 puis relancer : l'accueil revient ; reproduit `docs/design/maquettes/US-007-demarrer-avec-le-prereglage-tutoriel/retenue/` : étapes 1 et 2, indicateur « 1 / 2 », « Précédent », focus de la carte, sur 1366 × 768 à 150 % et 1920 × 1080 à 150 %
📄 Fichiers concernés : à créer : `src/app/onboarding/onboarding.tsx`, `src/features/onboarding/ui/` (composites, containers, sections, elements, `onboarding.css`, `step-ids.ts`), `src/shared/lib/onboarding-api.ts`, `src-tauri/src/features/settings/domain/onboarding_session.rs`, `src-tauri/src/features/settings/infrastructure/onboarding_window.rs`, `src-tauri/tests/onboarding.rs` · à modifier : `src/main.tsx`, `src-tauri/src/lib.rs`, `src-tauri/src/features/settings/mod.rs`, `src-tauri/src/features/overlay/mod.rs`, `src-tauri/src/features/recording/infrastructure/control_windows.rs`, `src-tauri/capabilities/default.json`

### T19 – Vérifier son micro à l'étape 2, ou savoir comment l'autoriser

Statut : ✅ terminée · US-007

> à l'étape 2, le nom du micro par défaut et une jauge qui bouge quand le créateur parle ; pendant la vérification, une roue et « Terminer » inactif ; sans micro : « Aucun micro trouvé, vous pourrez enregistrer sans voix » ; accès refusé : l'explication et « Ouvrir les paramètres du micro » ; dans les deux cas, « Terminer » reste possible et Wouzz fonctionne sans voix

- ⚠️ Action de votre part : Tests : aucun (rythme rapide : « Étape 2 : la jauge bouge quand Claire parle, et le raccourci est rappelé », « Micro bloqué par Windows pendant l'accueil : on termine quand même » sont `@manuel`)
- [x] 🔵 Réaliser
  ```
  /pulse:implement US-007 T19
  ```
- [x] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T19
  ```
- [x] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-007 T19`

🧪 Ce que vous vérifierez : US-007 critère 1 – dire « Bonjour » à l'étape 2 : la jauge bouge ; US-007 critère 3 – micro bloqué dans les paramètres de confidentialité : explication, le bouton ouvre la page du micro, « Terminer » : icône près de l'horloge, enregistrement sans voix ; reproduit les quatre états du micro de la maquette retenue (normal, vide, chargement, erreur)
📄 Fichiers concernés : à créer : `src/features/onboarding/ui/` (`sections/mic-check.tsx`, composites `mic-*`, `containers/use-mic-check.ts`, `mic-check-state.ts` et son test, `elements/action-button.tsx`), `src-tauri/src/features/recording/infrastructure/mic_level.rs`, `src-tauri/src/features/recording/infrastructure/microphone_open_error.rs`, `src-tauri/src/features/settings/infrastructure/mic_check.rs` · à modifier : `src-tauri/src/features/recording/infrastructure/microphone.rs`, `src-tauri/src/lib.rs`, `src-tauri/src/features/recording/mod.rs`, `src-tauri/src/features/recording/infrastructure/mic_warning_window.rs`, `src-tauri/src/features/settings/mod.rs`, `src-tauri/src/features/settings/infrastructure/onboarding_window.rs`, `src/shared/lib/onboarding-api.ts`, `src/features/onboarding/ui/` (accueil, pied, pictogrammes, CSS, test)

## Fin de US-007

- 🔵 Mettre la nouvelle version en ligne (une fois la première version en ligne) : `/pulse:deploy`
- ⚪ Contrôle de sécurité rapide : `/pulse:security rapide` (ou l'audit complet : `/pulse:security`)
- ⚪ Erreurs rouges dans le code : `/pulse:auto-fix`
- ⚪ Lancer les tests automatiques (s'il y en a) : `/pulse:test`
- ⚪ Vérifier que la mémoire du projet est à jour : `/pulse:memory actualiser`
