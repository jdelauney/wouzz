# US-011 – Montrer sa caméra dans une bulle – mouzz-windows

> Généré automatiquement à partir de `aidd_docs/tasks/camera-et-sous-titres/PLAN-SPEC-US-011-montrer-sa-camera-dans-une-bulle.md`. Retour au sommaire : [index.md](../index.md).
> Groupe : camera-et-sous-titres · Priorité : Essentiel

### T34 – Cocher « Bulle caméra » et voir son visage, en miroir, dans un médaillon rond, aussi dans la vidéo

Statut : ✅ terminée · US-011

> la case « Bulle caméra » du menu de l'icône, décochée au lancement ; cochée, un médaillon rond de 200 px, liseré sombre, en bas à droite de l'écran du curseur (24 px des bords), montre la webcam en miroir ; décochée, il disparaît et le voyant de la webcam s'éteint ; la vidéo montre la bulle

- ⚠️ Action de votre part : Tests : aucun (rythme rapide : comportement visible, scénarios `@manuel` « Bulle activée… », « Claire lève la main droite… », « Wouzz relancé : la bulle est désactivée… ») ; les tests existants du menu restent verts
- [x] 🔵 Réaliser
  ```
  /pulse:implement US-011 T34
  ```
- [x] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T34
  ```
- [x] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-011 T34`

🧪 Ce que vous vérifierez : US-011 critère 1 – case cochée : visage en médaillon rond en bas à droite, main droite levée du côté droit ; enregistrement d'une minute : la vidéo montre la bulle au même endroit ; relance de Wouzz : case décochée, voyant éteint
📄 Fichiers concernés : à créer : `src-tauri/src/features/camera/mod.rs`, `src-tauri/src/features/camera/infrastructure/bubble_window.rs`, `src/app/camera-bubble/camera-bubble.tsx` · à modifier : `src-tauri/src/features/tray/menu_items.rs`, `src-tauri/src/features/tray/mod.rs`, `src-tauri/src/lib.rs`, `src-tauri/capabilities/default.json`, `src/main.tsx`

### T35 – Déplacer la bulle, la redimensionner à la molette, et la retrouver à sa place au lancement suivant

Statut : ✅ terminée · US-011

> la bulle se déplace en la faisant glisser ; la molette, curseur posé dessus, la grandit ou la rétrécit entre 120 et 400 px, autour de son centre ; place et taille sont gardées dans `settings.json` et reprises à la prochaine activation, même après une relance

- [x] 🔵 Réaliser
  ```
  /pulse:implement US-011 T35
  ```
- [x] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T35
  ```
- [x] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-011 T35`

🧪 Ce que vous vérifierez : US-011 critère 1 – bulle glissée en bas à gauche, une minute enregistrée : la vidéo la montre en bas à gauche, à la même taille ; US-011 critère 2 – molette jusqu'à environ 300 px : elle y reste ; à 400 px puis 120 px, elle ne va pas plus loin ; Wouzz relancé, case cochée : en bas à gauche, à 300 px
📄 Fichiers concernés : à créer : `src-tauri/src/features/camera/domain/bubble_placement.rs` · à modifier : `src-tauri/src/features/settings/mod.rs`, `src-tauri/src/features/camera/infrastructure/bubble_window.rs`, `src/app/camera-bubble/camera-bubble.tsx`

### T36 – Un message clair sans webcam, webcam occupée ou accès refusé ; la bulle suit les effets

Statut : ✅ terminée · US-011

> sans webcam, webcam utilisée par une autre application ou accès refusé par Windows, la bulle se ferme, la case se décoche et une petite fenêtre de Wouzz le dit (« Aucune caméra trouvée », « La caméra est utilisée par une autre application », l'accès refusé et comment l'autoriser, avec « Ouvrir les paramètres de la caméra ») ; « Couper les effets » masque la bulle et éteint la webcam, « Activer les effets » la rend si la case est cochée

- ⚠️ Action de votre part : Tests : unitaire (vitest) : le nom d'erreur de `getUserMedia` donne le bon message (`NotFoundError`, `NotReadableError`, `NotAllowedError`, autre) ; scénarios `@manuel` « Aucune webcam… », « Webcam utilisée par Teams… », « Accès à la caméra refusé… », « Effets coupés… »
- [x] 🔵 Réaliser
  ```
  /pulse:implement US-011 T36
  ```
- [x] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T36
  ```
- [x] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-011 T36`

🧪 Ce que vous vérifierez : US-011 critère 3 – webcam débranchée : « Aucune caméra trouvée », aucune bulle ; webcam prise par l'application Caméra : message « utilisée par une autre application » ; accès coupé dans Confidentialité > Caméra : explication et bouton qui ouvre cette page ; aucun message dans la vidéo ; effets coupés : bulle disparue, voyant éteint ; rétablis : bulle revenue à sa place
📄 Fichiers concernés : à créer : `src-tauri/src/features/camera/infrastructure/camera_warning_window.rs`, `src/app/camera-warning/camera-warning.tsx`, `src/shared/lib/camera-api.ts` · à modifier : `src-tauri/src/features/camera/mod.rs`, `src-tauri/src/features/tray/mod.rs`, `src/app/camera-bubble/camera-bubble.tsx`, `src-tauri/capabilities/default.json`, `src/main.tsx`

### T73 – Ouvrir la bulle dans le moteur WebView2 commun, et revenir à la caméra par défaut

Statut : ✅ terminée · US-011 (correction du test groupé, décidée par la personne le 2026-12-09)

> la bulle n'a plus de moteur WebView2 à part (dossier `camera-bubble-webview`, arguments de navigateur) : sur le PC de la personne, il ne démarre pas (`failed to create webview`, 0x8000FFFF). Elle utilise le moteur commun et répond seule « oui » à la demande de caméra (événement `PermissionRequested` de WebView2, par `webview2-com` 0.39.1, dépendance directe ajoutée avec l'accord de la personne, déjà compilée via Tauri) ; les autres fenêtres de contrôle refusent toujours. Si la caméra choisie est introuvable ou occupée, la bulle revient à la caméra par défaut au lieu de se fermer, et la notification le dit

- [x] 🔵 Réaliser
  ```
  /pulse:implement US-011 T73
  ```
- [x] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T73
  ```
- [x] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-011 T73`

🧪 Ce que vous vérifierez : depuis l'installeur, la bulle s'ouvre et montre la webcam, sans demande d'accès à l'écran ; NVIDIA Broadcast choisi dans Réglages > Bulle caméra : son image ; caméra choisie occupée : caméra par défaut et notification
📄 Fichiers concernés : à modifier : `src-tauri/Cargo.toml`, `src-tauri/src/features/camera/infrastructure/bubble_builder.rs`, `src/features/camera/ui/containers/camera-bubble.tsx`, `src/shared/lib/camera-api.ts`, `docs/technical.md`

### T77 – Garder la bulle à sa taille et à sa place pendant le zoom en direct

Statut : ✅ terminée · US-011 (ajout du test groupé, décidé par la personne le 2026-12-09)

> la loupe plein écran de Windows grossit tout, bulle comprise. Pendant le zoom, Wouzz réduit la fenêtre de la bulle du facteur du zoom et la place pour qu'une fois grossie elle retombe à sa taille et à sa place normales ; il suit chaque changement du zoom (niveau, déplacement) ; à la sortie du zoom, la bulle reprend sa vraie taille et sa place. La place et la taille gardées dans les réglages ne changent jamais. Compromis accepté : image un peu plus floue pendant le zoom

- [x] 🔵 Réaliser
  ```
  /pulse:implement US-011 T77
  ```
- [x] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T77
  ```
- [x] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-011 T77`

🧪 Ce que vous vérifierez : bulle en bas à droite, zoom ×2 qui suit la souris : la bulle reste en bas à droite, à sa taille ; sortie du zoom : rien ne bouge
📄 Fichiers concernés : à modifier : `src-tauri/src/features/zoom/domain/live_zoom.rs`, `src-tauri/src/features/zoom/mod.rs`, `src-tauri/src/features/camera/infrastructure/bubble_frame.rs`, `src-tauri/src/features/camera/mod.rs` · à créer : règle pure de compensation

## Fin de US-011

- 🔵 Mettre la nouvelle version en ligne (une fois la première version en ligne) : `/pulse:deploy`
- ⚪ Contrôle de sécurité rapide : `/pulse:security rapide` (ou l'audit complet : `/pulse:security`)
- ⚪ Erreurs rouges dans le code : `/pulse:auto-fix`
- ⚪ Lancer les tests automatiques (s'il y en a) : `/pulse:test`
- ⚪ Vérifier que la mémoire du projet est à jour : `/pulse:memory actualiser`
