# US-008 – Assombrir l'écran autour du curseur (projecteur) – mouzz-windows

> Généré automatiquement à partir de `aidd_docs/tasks/curseur-en-evidence/PLAN-SPEC-US-008-assombrir-l-ecran-autour-du-curseur.md`. Retour au sommaire : [index.md](../index.md).
> Groupe : curseur-en-evidence · Priorité : Essentiel

### T23 – Allumer le projecteur par Ctrl + Maj + S, le cercle suit le curseur

Statut : ✅ terminée · US-008

> sur l'écran du curseur, Ctrl + Maj + S assombrit tout sauf un cercle autour du curseur, qui le suit ; une seconde pression rend l'écran normal ; les clics atteignent l'application

- ⚠️ Action de votre part : Tests : aucun (rythme rapide : comportement visible, scénarios `@manuel`)
- [x] 🔵 Réaliser
  ```
  /pulse:implement US-008 T23
  ```
- [x] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T23
  ```
- [x] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-008 T23`

🧪 Ce que vous vérifierez : US-008 critère 1 – Ctrl + Maj + S : l'écran s'assombrit sauf un cercle qui suit la souris ; US-008 critère 2 – nouvel appui : écran normal ; US-008 critère 3 – clic sur l'onglet « Données » d'Excel dans la zone sombre : il s'ouvre ; Ctrl + Maj + R démarre toujours l'enregistrement
📄 Fichiers concernés : à créer : `src-tauri/src/features/overlay/domain/spotlight.rs`, `src-tauri/src/features/overlay/infrastructure/spotlight_layer.rs` · à modifier : `src-tauri/src/features/overlay/infrastructure/overlay_window.rs`, `src-tauri/src/features/overlay/mod.rs`, `src-tauri/src/features/input/infrastructure/hotkey.rs`, `src-tauri/src/startup.rs`, `src-tauri/src/features/overlay/infrastructure/screen.rs` (écart : bornes complètes de l'écran)

### T24 – Assombrir tous les écrans, en fondu, selon l'état des effets

Statut : ✅ terminée · US-008

> tous les écrans sont assombris ; le projecteur apparaît et disparaît en fondu (environ 0,2 s) ; couper les effets l'éteint et rend Ctrl + Maj + S sans effet ; éteint au lancement ; une notification si Ctrl + Maj + S est déjà pris

- ⚠️ Action de votre part : Tests : aucun (rythme rapide : comportement visible, scénarios `@manuel`)
- [x] 🔵 Réaliser
  ```
  /pulse:implement US-008 T24
  ```
- [x] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T24
  ```
- [x] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-008 T24`

🧪 Ce que vous vérifierez : US-008 critère 1 – deux écrans : les deux assombris ; enregistrement : la vidéo montre le projecteur et l'enregistrement continue ; US-008 critère 2 – effets coupés depuis l'icône : écran normal, Ctrl + Maj + S sans effet ; Wouzz relancé : éteint
📄 Fichiers concernés : à modifier : `src-tauri/src/features/overlay/infrastructure/spotlight_layer.rs`, `src-tauri/src/features/overlay/domain/spotlight.rs`, `src-tauri/src/features/recording/domain/notice.rs`, `src-tauri/src/startup.rs`, `src-tauri/src/features/overlay/infrastructure/screen.rs` (écart : liste des écrans), `src-tauri/src/features/overlay/infrastructure/overlay_window.rs` (écart : fondu à la coupure des effets)

## Fin de US-008

- 🔵 Mettre la nouvelle version en ligne (une fois la première version en ligne) : `/pulse:deploy`
- ⚪ Contrôle de sécurité rapide : `/pulse:security rapide` (ou l'audit complet : `/pulse:security`)
- ⚪ Erreurs rouges dans le code : `/pulse:auto-fix`
- ⚪ Lancer les tests automatiques (s'il y en a) : `/pulse:test`
- ⚪ Vérifier que la mémoire du projet est à jour : `/pulse:memory actualiser`
