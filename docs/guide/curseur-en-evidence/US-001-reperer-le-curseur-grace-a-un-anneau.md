# US-001 – Repérer le curseur grâce à un anneau – mouzz-windows

> Généré automatiquement à partir de `aidd_docs/tasks/curseur-en-evidence/PLAN-SPEC-US-001-reperer-le-curseur-grace-a-un-anneau.md`. Retour au sommaire : [index.md](../index.md).
> Groupe : curseur-en-evidence · Priorité : Indispensable

### T1 – Voir un anneau autour du curseur, qui laisse passer les clics

Statut : ⬜ à faire · US-001

> au lancement de Wouzz, un anneau violet bordé d'un liseré sombre entoure le curseur sur l'écran principal, le suit sans retard visible, et laisse passer clics et saisie

- ⚠️ Action de votre part : Tests : aucun (rythme rapide : « Claire déplace la souris… », « Clic sur un bouton sous l'anneau… », « Saisie dans une cellule sous l'anneau… », « Lancement de Wouzz… » sont `@manuel`)
- [ ] 🔵 Réaliser
  ```
  /pulse:implement US-001 T1
  ```
- [ ] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T1
  ```
- [ ] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-001 T1`

🧪 Ce que vous vérifierez : US-001 critère 1 – lancer `npm run tauri dev`, déplacer la souris sur Excel (fond blanc) puis VS Code (fond sombre) : l'anneau suit, lisible sur les deux ; US-001 critère 2 – cliquer sur un bouton et taper dans une cellule sous l'anneau : tout fonctionne comme sans lui
📄 Fichiers concernés : à créer : `src-tauri/src/features/overlay/mod.rs`, `src-tauri/src/features/overlay/domain/ring.rs`, `src-tauri/src/features/overlay/infrastructure/overlay_window.rs` · à modifier : `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json`, `src-tauri/src/lib.rs`

### T2 – Couper, réactiver les effets et quitter depuis l'icône près de l'horloge

Statut : ⬜ à faire · US-001

> l'icône de Wouzz apparaît près de l'horloge ; son menu propose « Couper les effets » ou « Activer les effets » selon l'état, et « Quitter Wouzz »

- ⚠️ Avant : terminer et enregistrer T1 – Voir un anneau autour du curseur, qui laisse passer les clics.
- ⚠️ Action de votre part : Tests : aucun (rythme rapide : « Couper les effets… », « Réactiver les effets… », « Quitter Wouzz… » sont `@manuel`)
- [ ] 🔵 Réaliser
  ```
  /pulse:implement US-001 T2
  ```
- [ ] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T2
  ```
- [ ] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-001 T2`

🧪 Ce que vous vérifierez : US-001 critère 4 – « Couper les effets » : l'anneau disparaît et le menu propose « Activer les effets » ; « Activer les effets » : il revient ; « Quitter Wouzz » : l'icône et l'anneau disparaissent ; relancer Wouzz deux fois : une seule icône, un seul anneau
📄 Fichiers concernés : à créer : `src-tauri/src/features/tray/mod.rs` · à modifier : `src-tauri/src/lib.rs`, `src-tauri/Cargo.toml`

### T3 – Garder l'anneau sur tous les écrans, au-dessus de tout, masqué avec le curseur

Statut : ⬜ à faire · US-001

> l'anneau suit le curseur d'un écran à l'autre (même taille apparente quelle que soit l'échelle de l'écran), reste visible par-dessus le menu Démarrer et la barre des tâches, et disparaît quand Windows masque le curseur

- ⚠️ Avant : terminer et enregistrer T2 – Couper, réactiver les effets et quitter depuis l'icône près de l'horloge.
- ⚠️ Action de votre part : Tests : aucun (rythme rapide : « Deux écrans… », « Menu Démarrer ouvert… », « Curseur masqué par Windows… » sont `@manuel`)
- [ ] 🔵 Réaliser
  ```
  /pulse:implement US-001 T3
  ```
- [ ] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T3
  ```
- [ ] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-001 T3`

🧪 Ce que vous vérifierez : US-001 critère 3 – glisser le curseur vers le second écran : l'anneau suit ; US-001 critère 1 – ouvrir le menu Démarrer : l'anneau reste visible ; lire une vidéo en plein écran et attendre que le curseur se masque : l'anneau disparaît puis revient au premier mouvement
📄 Fichiers concernés : à modifier : `src-tauri/src/features/overlay/infrastructure/overlay_window.rs`, `src-tauri/src/features/overlay/domain/ring.rs`

## Fin de US-001

- 🔵 Mettre la nouvelle version en ligne (une fois la première version en ligne) : `/pulse:deploy`
- ⚪ Contrôle de sécurité rapide : `/pulse:security rapide` (ou l'audit complet : `/pulse:security`)
- ⚪ Erreurs rouges dans le code : `/pulse:auto-fix`
- ⚪ Lancer les tests automatiques (s'il y en a) : `/pulse:test`
- ⚪ Vérifier que la mémoire du projet est à jour : `/pulse:memory actualiser`
