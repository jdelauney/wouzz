# US-027 – Ouvrir le panneau de l'icône – mouzz-windows

> Généré automatiquement à partir de `aidd_docs/tasks/piloter-depuis-l-icone/PLAN-SPEC-US-027-ouvrir-le-panneau-de-l-icone.md`. Retour au sommaire : [index.md](../index.md).
> Groupe : piloter-depuis-l-icone · Priorité : Essentiel

### T45 – Ouvrir le panneau d'un clic gauche, au-dessus de l'icône, et le fermer

Statut : ⬜ à faire · US-027

> clic gauche sur l'icône : le panneau s'ouvre au-dessus d'elle, entièrement visible, « Tutoriel » en tête, « Quitter » en bas ; il se ferme d'un clic ailleurs, par Échap ou d'un second clic sur l'icône ; il n'apparaît jamais dans la vidéo ; clic droit : menu de secours « Enregistrer » ou « Arrêter », « Quitter »

- [ ] 🔵 Réaliser
  ```
  /pulse:implement US-027 T45
  ```
- [ ] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T45
  ```
- [ ] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-027 T45`

🧪 Ce que vous vérifierez : US-027 critère 1 – clic gauche : panneau au-dessus de l'icône, « Tutoriel » en tête ; US-027 critère 3 – clic sur le bureau, Échap, second clic : il se ferme ; clic droit : menu de secours ; US-027 critère 2 – enregistrement d'une minute panneau ouvert : la vidéo ne le montre pas
📄 Fichiers concernés : à créer : `src-tauri/src/features/tray/panel_window.rs`, `src/app/panel/panel.tsx`, `src/features/panel/ui/containers/panel.tsx` · à modifier : `src-tauri/src/features/tray/mod.rs`, `src-tauri/src/features/tray/menu_items.rs`, `src-tauri/src/lib.rs`, `src-tauri/capabilities/default.json`, `src/main.tsx`

### T46 – Couper les effets, enregistrer ou arrêter, mettre en pause et afficher la frappe depuis le panneau, en direct

Statut : ⬜ à faire · US-027

> l'interrupteur des effets, « Enregistrer » / « Arrêter » (écran du curseur à l'ouverture ; le panneau se ferme aussitôt), « Pause » pendant un enregistrement, « Afficher la frappe » et son avertissement ; tout changement, d'où qu'il vienne (raccourci, barre, panneau), se voit aussitôt dans le panneau

- ⚠️ Avant : terminer et enregistrer T45 – Ouvrir le panneau d'un clic gauche, au-dessus de l'icône, et le fermer.
- [ ] 🔵 Réaliser
  ```
  /pulse:implement US-027 T46
  ```
- [ ] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T46
  ```
- [ ] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-027 T46`

🧪 Ce que vous vérifierez : US-027 critère 1 – « Enregistrer » puis, panneau rouvert, « Arrêter » : la fenêtre de fin s'ouvre ; US-027 critère 2 – enregistrement en cours, effets coupés dans le panneau : ils disparaissent aussitôt de la vidéo, le bouton dit « Arrêter » ; US-027 critère 4 – deux écrans, curseur sur le secondaire à l'ouverture : l'écran secondaire est enregistré
📄 Fichiers concernés : à créer : `src-tauri/src/features/tray/panel_state.rs`, `src/shared/lib/panel-api.ts`, `src/shared/ui/switch.tsx`, `src/features/panel/ui/composites/panel-row.tsx` · à modifier : `src/features/panel/ui/containers/panel.tsx`, `src-tauri/src/features/tray/mod.rs`, `src-tauri/src/features/tray/recording_actions.rs`

### T47 – Retrouver « Son du PC », « Sous-titres » et « Bulle caméra » dans le panneau, et le piloter au clavier

Statut : ⬜ à faire · US-027

> les cases « Son du PC », « Sous-titres » et « Bulle caméra » quittent le menu pour le panneau, avec leurs règles (« au prochain enregistrement », téléchargement du modèle, messages de la caméra) ; tout le panneau se pilote au clavier (Tab, Espace, Entrée), focus visible

- ⚠️ Avant : terminer et enregistrer T46 – Couper les effets, enregistrer ou arrêter, mettre en pause et afficher la frappe depuis le panneau, en direct.
- ⚠️ Action de votre part : Tests : vitest : les cases présentes et cochées selon l'instantané, ordre du focus au clavier ; scénarios `@manuel` du clavier et des cases
- [ ] 🔵 Réaliser
  ```
  /pulse:implement US-027 T47
  ```
- [ ] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T47
  ```
- [ ] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-027 T47`

🧪 Ce que vous vérifierez : US-027 critère 1 – panneau ouvert hors enregistrement : « Son du PC », « Sous-titres », « Bulle caméra », pas de « Pause » ; Tab jusqu'à « Enregistrer », Entrée : focus visible à chaque pas, l'enregistrement démarre et le panneau se ferme
📄 Fichiers concernés : à modifier : `src-tauri/src/features/tray/panel_state.rs`, `src-tauri/src/features/tray/mod.rs`, `src/features/panel/ui/containers/panel.tsx` · à créer : `src/features/panel/ui/containers/panel.test.tsx`

## Fin de US-027

- 🔵 Mettre la nouvelle version en ligne (une fois la première version en ligne) : `/pulse:deploy`
- ⚪ Contrôle de sécurité rapide : `/pulse:security rapide` (ou l'audit complet : `/pulse:security`)
- ⚪ Erreurs rouges dans le code : `/pulse:auto-fix`
- ⚪ Lancer les tests automatiques (s'il y en a) : `/pulse:test`
- ⚪ Vérifier que la mémoire du projet est à jour : `/pulse:memory actualiser`
