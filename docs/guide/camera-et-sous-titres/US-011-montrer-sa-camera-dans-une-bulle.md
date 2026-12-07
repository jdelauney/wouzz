# US-011 – Montrer sa caméra dans une bulle – mouzz-windows

> Généré automatiquement à partir de `aidd_docs/tasks/camera-et-sous-titres/PLAN-SPEC-US-011-montrer-sa-camera-dans-une-bulle.md`. Retour au sommaire : [index.md](../index.md).
> Groupe : camera-et-sous-titres · Priorité : Essentiel

### T34 – Cocher « Bulle caméra » et voir son visage, en miroir, dans un médaillon rond, aussi dans la vidéo

Statut : ⬜ à faire · US-011

> la case « Bulle caméra » du menu de l'icône, décochée au lancement ; cochée, un médaillon rond de 200 px, liseré sombre, en bas à droite de l'écran du curseur (24 px des bords), montre la webcam en miroir ; décochée, il disparaît et le voyant de la webcam s'éteint ; la vidéo montre la bulle

- ⚠️ Action de votre part : Tests : aucun (rythme rapide : comportement visible, scénarios `@manuel` « Bulle activée… », « Claire lève la main droite… », « Wouzz relancé : la bulle est désactivée… ») ; les tests existants du menu restent verts
- [ ] 🔵 Réaliser
  ```
  /pulse:implement US-011 T34
  ```
- [ ] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T34
  ```
- [ ] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-011 T34`

🧪 Ce que vous vérifierez : US-011 critère 1 – case cochée : visage en médaillon rond en bas à droite, main droite levée du côté droit ; enregistrement d'une minute : la vidéo montre la bulle au même endroit ; relance de Wouzz : case décochée, voyant éteint
📄 Fichiers concernés : à créer : `src-tauri/src/features/camera/mod.rs`, `src-tauri/src/features/camera/infrastructure/bubble_window.rs`, `src/app/camera-bubble/camera-bubble.tsx` · à modifier : `src-tauri/src/features/tray/menu_items.rs`, `src-tauri/src/features/tray/mod.rs`, `src-tauri/src/lib.rs`, `src-tauri/capabilities/default.json`, `src/main.tsx`

### T35 – Déplacer la bulle, la redimensionner à la molette, et la retrouver à sa place au lancement suivant

Statut : ⬜ à faire · US-011

> la bulle se déplace en la faisant glisser ; la molette, curseur posé dessus, la grandit ou la rétrécit entre 120 et 400 px, autour de son centre ; place et taille sont gardées dans `settings.json` et reprises à la prochaine activation, même après une relance

- ⚠️ Avant : terminer et enregistrer T34 – Cocher « Bulle caméra » et voir son visage, en miroir, dans un médaillon rond, aussi dans la vidéo.
- [ ] 🔵 Réaliser
  ```
  /pulse:implement US-011 T35
  ```
- [ ] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T35
  ```
- [ ] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-011 T35`

🧪 Ce que vous vérifierez : US-011 critère 1 – bulle glissée en bas à gauche, une minute enregistrée : la vidéo la montre en bas à gauche, à la même taille ; US-011 critère 2 – molette jusqu'à environ 300 px : elle y reste ; à 400 px puis 120 px, elle ne va pas plus loin ; Wouzz relancé, case cochée : en bas à gauche, à 300 px
📄 Fichiers concernés : à créer : `src-tauri/src/features/camera/domain/bubble_placement.rs` · à modifier : `src-tauri/src/features/settings/mod.rs`, `src-tauri/src/features/camera/infrastructure/bubble_window.rs`, `src/app/camera-bubble/camera-bubble.tsx`

### T36 – Un message clair sans webcam, webcam occupée ou accès refusé ; la bulle suit les effets

Statut : ⬜ à faire · US-011

> sans webcam, webcam utilisée par une autre application ou accès refusé par Windows, la bulle se ferme, la case se décoche et une petite fenêtre de Wouzz le dit (« Aucune caméra trouvée », « La caméra est utilisée par une autre application », l'accès refusé et comment l'autoriser, avec « Ouvrir les paramètres de la caméra ») ; « Couper les effets » masque la bulle et éteint la webcam, « Activer les effets » la rend si la case est cochée

- ⚠️ Avant : terminer et enregistrer T35 – Déplacer la bulle, la redimensionner à la molette, et la retrouver à sa place au lancement suivant.
- ⚠️ Action de votre part : Tests : unitaire (vitest) : le nom d'erreur de `getUserMedia` donne le bon message (`NotFoundError`, `NotReadableError`, `NotAllowedError`, autre) ; scénarios `@manuel` « Aucune webcam… », « Webcam utilisée par Teams… », « Accès à la caméra refusé… », « Effets coupés… »
- [ ] 🔵 Réaliser
  ```
  /pulse:implement US-011 T36
  ```
- [ ] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T36
  ```
- [ ] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-011 T36`

🧪 Ce que vous vérifierez : US-011 critère 3 – webcam débranchée : « Aucune caméra trouvée », aucune bulle ; webcam prise par l'application Caméra : message « utilisée par une autre application » ; accès coupé dans Confidentialité > Caméra : explication et bouton qui ouvre cette page ; aucun message dans la vidéo ; effets coupés : bulle disparue, voyant éteint ; rétablis : bulle revenue à sa place
📄 Fichiers concernés : à créer : `src-tauri/src/features/camera/infrastructure/camera_warning_window.rs`, `src/app/camera-warning/camera-warning.tsx`, `src/shared/lib/camera-api.ts` · à modifier : `src-tauri/src/features/camera/mod.rs`, `src-tauri/src/features/tray/mod.rs`, `src/app/camera-bubble/camera-bubble.tsx`, `src-tauri/capabilities/default.json`, `src/main.tsx`

## Fin de US-011

- 🔵 Mettre la nouvelle version en ligne (une fois la première version en ligne) : `/pulse:deploy`
- ⚪ Contrôle de sécurité rapide : `/pulse:security rapide` (ou l'audit complet : `/pulse:security`)
- ⚪ Erreurs rouges dans le code : `/pulse:auto-fix`
- ⚪ Lancer les tests automatiques (s'il y en a) : `/pulse:test`
- ⚪ Vérifier que la mémoire du projet est à jour : `/pulse:memory actualiser`
