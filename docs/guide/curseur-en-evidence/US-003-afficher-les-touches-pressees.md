# US-003 – Afficher les touches pressées – mouzz-windows

> Généré automatiquement à partir de `aidd_docs/tasks/curseur-en-evidence/PLAN-SPEC-US-003-afficher-les-touches-pressees.md`. Retour au sommaire : [index.md](../index.md).
> Groupe : curseur-en-evidence · Priorité : Indispensable

### T6 – Voir ses raccourcis dans un bandeau en bas de l'écran

Statut : ✅ terminée · US-003

> Ctrl + T (et tout raccourci avec Ctrl, Alt, Maj ou Win), Entrée, Échap, Tab, Retour arrière, Suppr et F1 à F12 s'affichent en bas de l'écran du curseur environ deux secondes ; la frappe ordinaire, Maj + lettre, AltGr + touche et les flèches ne s'affichent pas ; rien quand les effets sont coupés

- ⚠️ Action de votre part : Tests : aucun (rythme rapide : « Ctrl + T dans Excel… », « Phrase tapée… », « Majuscule tapée avec Maj… », « Touche Entrée seule… », « Flèche seule… », « "@" tapé avec AltGr… », « Effets coupés… » sont `@manuel`)
- [x] 🔵 Réaliser
  ```
  /pulse:implement US-003 T6
  ```
- [x] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T6
  ```
- [x] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-003 T6`

🧪 Ce que vous vérifierez : US-003 critère 1 – Ctrl + T dans Excel : « Ctrl + T » s'affiche puis s'efface ; US-003 critère 3 – taper « Total du trimestre », « Ventes » avec Maj et « claire@exemple.test » avec AltGr : rien ne s'affiche ; Entrée : « Entrée » s'affiche ; flèches : rien
📄 Fichiers concernés : à créer : `src-tauri/src/features/input/domain/key_display_rules.rs`, `src-tauri/src/features/input/infrastructure/keyboard_hook.rs`, `src-tauri/src/features/overlay/domain/keys_banner.rs`, `src-tauri/src/features/input/infrastructure/hook_thread.rs`, `src-tauri/src/features/overlay/infrastructure/banner_canvas.rs`, `src-tauri/src/features/overlay/infrastructure/keys_banner_layer.rs`, `src-tauri/src/features/overlay/infrastructure/screen.rs` · à modifier : `src-tauri/src/features/overlay/infrastructure/overlay_window.rs`, `src-tauri/src/features/input/mod.rs`, `src-tauri/src/lib.rs`, `src-tauri/Cargo.toml`, `src-tauri/src/features/input/infrastructure/mouse_hook.rs`, `src-tauri/src/features/overlay/infrastructure/layered_window.rs`, `src-tauri/src/features/overlay/infrastructure/pixel_surface.rs`, `src-tauri/src/features/overlay/infrastructure/wave_canvas.rs`, `src-tauri/src/features/overlay/mod.rs`, `src-tauri/src/features/tray/mod.rs`

### T7 – Ne jamais rien afficher dans un champ de mot de passe

Statut : ✅ terminée · US-003

> tant que le curseur de saisie est dans un champ de mot de passe (ou dans un champ dont le type ne se lit pas), aucune touche ne s'affiche, raccourcis et Entrée compris ; à la sortie du champ, les raccourcis s'affichent de nouveau

- [x] 🔵 Réaliser
  ```
  /pulse:implement US-003 T7
  ```
- [x] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T7
  ```
- [x] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-003 T7`

🧪 Ce que vous vérifierez : US-003 critère 2 – dans le champ « Mot de passe » d'une page de connexion de démonstration, taper « Soleil-2026 », presser Ctrl + V puis Entrée : rien ne s'affiche ; passer au champ « Recherche » et presser Ctrl + A : « Ctrl + A » s'affiche
📄 Fichiers concernés : à créer : `src-tauri/src/features/input/infrastructure/focus_watcher.rs`, `src-tauri/tests/password_masking.rs`, `src-tauri/src/features/input/domain/field_state.rs` · à modifier : `src-tauri/src/features/input/domain/key_display_rules.rs`, `src-tauri/Cargo.toml`, `src-tauri/src/features/input/infrastructure/keyboard_hook.rs`, `src-tauri/src/features/input/mod.rs`, `src-tauri/src/lib.rs`

### T8 – Enchaîner les raccourcis dans l'ordre, et regrouper les répétitions

Statut : ✅ terminée · US-003

> Ctrl + C puis Ctrl + V s'affichent dans l'ordre sans se chevaucher ; Ctrl + Z pressé trois fois s'affiche « Ctrl + Z ×3 »

- ⚠️ Action de votre part : Tests : aucun (rythme rapide : « Ctrl + C puis Ctrl + V… », « Ctrl + Z pressé trois fois… » sont `@manuel`)
- [x] 🔵 Réaliser
  ```
  /pulse:implement US-003 T8
  ```
- [x] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T8
  ```
- [x] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-003 T8`

🧪 Ce que vous vérifierez : US-003 critère 4 – Ctrl + C puis Ctrl + V en moins d'une seconde : les deux dans l'ordre ; US-003 critère 1 – Ctrl + Z trois fois : « Ctrl + Z ×3 »
📄 Fichiers concernés : à modifier : `src-tauri/src/features/overlay/domain/keys_banner.rs`, `src-tauri/src/features/overlay/infrastructure/keys_banner_layer.rs`

### T9 – Afficher aussi la frappe, sur option, jamais dans un mot de passe

Statut : ✅ terminée · US-003

> la case « Afficher aussi la frappe » du menu de l'icône (décochée au lancement) fait apparaître le texte tapé au fil de la frappe, effacé environ deux secondes après la dernière touche ; rien dans un champ de mot de passe

- ⚠️ Action de votre part : Tests : « Option "Afficher aussi la frappe" cochée et champ de mot de passe : rien ne s'affiche » (intégration, `@securite`) ; « Option cochée : la phrase tapée s'affiche » est `@manuel`
- [x] 🔵 Réaliser
  ```
  /pulse:implement US-003 T9
  ```
- [x] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T9
  ```
- [x] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-003 T9`

🧪 Ce que vous vérifierez : US-003 critère 3 (option) – cocher la case, taper « Total du trimestre » : la phrase s'affiche puis s'efface ; US-003 critère 2 – dans le champ « Mot de passe », taper « Soleil-2026 » avec la case cochée : rien
📄 Fichiers concernés : à créer : `src-tauri/src/features/input/domain/typing_option.rs`, `src-tauri/src/features/input/infrastructure/keyboard_layout.rs`, `src-tauri/src/features/overlay/domain/typed_line.rs` · à modifier : `src-tauri/src/features/tray/mod.rs`, `src-tauri/src/features/input/domain/key_display_rules.rs`, `src-tauri/src/features/overlay/domain/keys_banner.rs`, `src-tauri/tests/password_masking.rs`, `src-tauri/src/features/input/domain/field_state.rs`, `src-tauri/src/features/input/infrastructure/focus_watcher.rs`, `src-tauri/src/features/input/infrastructure/keyboard_hook.rs`, `src-tauri/src/features/input/mod.rs`, `src-tauri/src/features/overlay/infrastructure/keys_banner_layer.rs`, `src-tauri/src/features/overlay/infrastructure/overlay_window.rs`, `src-tauri/src/features/overlay/mod.rs`, `src-tauri/src/lib.rs`

## Fin de US-003

- 🔵 Mettre la nouvelle version en ligne (une fois la première version en ligne) : `/pulse:deploy`
- ⚪ Contrôle de sécurité rapide : `/pulse:security rapide` (ou l'audit complet : `/pulse:security`)
- ⚪ Erreurs rouges dans le code : `/pulse:auto-fix`
- ⚪ Lancer les tests automatiques (s'il y en a) : `/pulse:test`
- ⚪ Vérifier que la mémoire du projet est à jour : `/pulse:memory actualiser`
