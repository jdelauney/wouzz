# Plan – Wouzz – US-011 Montrer sa caméra dans une bulle

> Produit par `/pulse:plan` le 2026-12-07 à partir de `SPEC-US-011-montrer-sa-camera-dans-une-bulle.md` (même dossier, verrouillée) et de `docs/technical.md`.
> La spec dit **ce que** l'utilisateur obtient ; ce plan décide **comment** le construire (« Conception technique »), puis le découpe en tâches.
> Un plan par spec, donc par user story. Numéros de tâche uniques dans tout le projet : ce plan reprend après le plus grand `Tn` des autres plans de `aidd_docs/tasks/`.
> La tâche « Mettre en ligne la première version » figure uniquement dans le plan de la **dernière US Indispensable du parcours** (`docs/user-stories.md`).
> Statuts : `[ ]` à faire · `[~]` en cours · `[x]` terminé : c'est le tableau de suivi des tâches.
> Une tâche qui attend une décision de la personne porte la sous-ligne facultative `En pause : Q<n> (votre décision)`.
> Chaque tâche est petite (une seule chose visible à tester) et livre de la valeur (découpage vertical).

## Vue d'ensemble

- **US** : US-011 – Montrer sa caméra dans une bulle · **Groupe** : Caméra et sous-titres · **Priorité** : Essentiel
- **Tâches** : 3 (T34 à T36)
- **S'appuie sur** : US-004 (capture de l'écran du curseur, fenêtres de contrôle protégées), US-005 (avertissement du micro et ouverture des paramètres de confidentialité), US-007 (fichier de réglages `settings.json`)
- **Statut** : validé le 2026-12-07
- **Envoi** : local
- **En parallèle avec** : aucune

## Ordre des tâches

```mermaid
flowchart LR
    T34[T34 – Bulle ronde en miroir dans la vidéo] --> T35[T35 – Déplacer, molette, place gardée]
    T35 --> T36[T36 – Messages d'erreur, effets coupés]
```

## Avant de commencer

- rien (une webcam branchée pour le test ; une réunion Teams ou l'application Caméra pour « caméra occupée »)

## Conception technique

> D'après « Pile retenue », « Organisation des fichiers », « Données et contrôle d'accès » et « Secrets et variables d'environnement » de `docs/technical.md` : y renvoyer plutôt que les recopier.

### Pile et services

| Élément | Choix | Pourquoi (en une phrase) |
|---|---|---|
| Pile | La bulle est une fenêtre WebView de Wouzz (Tauri), ronde (région elliptique `SetWindowRgn`, comme le projecteur de US-008), toujours au premier plan, **non protégée** de la capture ; la page lit la webcam par `navigator.mediaDevices.getUserMedia` et l'affiche dans un `<video>` en miroir (`scaleX(-1)`) | Aucune bibliothèque de plus : la capture d'écran existante (US-004) enregistre la bulle telle qu'elle est affichée, donc au même endroit, à la même taille, en miroir. |
| Autorisation WebView2 | La fenêtre de la bulle a son propre dossier de données WebView2 et l'argument `--use-fake-ui-for-media-stream` (en plus des arguments par défaut de Tauri), qui accepte d'office la demande « utiliser la caméra » de WebView2 | Sans cela, WebView2 afficherait sa propre demande dans une bulle de 200 px, et dans la vidéo ; l'accès réel reste soumis aux paramètres de confidentialité de Windows. |
| Données | place et taille dans `%APPDATA%\Wouzz\settings.json` ; aucune image gardée | — |
| Services externes | aucun | 100 % local. |

### Écrans

| Écran de la spec | Adresse | Public ou réservé | Référencement (écran public) |
|---|---|---|---|
| La bulle caméra | fenêtre `camera-bubble` (présentation : sans objet) | réservé (PC du créateur ; visible dans les vidéos) | sans objet |
| L'activation | case « Bulle caméra » du menu de l'icône (présentation : sans objet) | réservé | sans objet |
| Le message d'erreur | fenêtre de contrôle `camera-warning`, protégée de la capture, sur le modèle de `mic-warning` (présentation : sans objet) | réservé | sans objet |

Maquette : aucune · Design : `docs/design.md` (boîte de dialogue de l'avertissement du micro ; liseré sombre)

Motifs : fenêtre modale (le message d'erreur).

### Données

#### Bulle caméra

**Stockée** : place et taille dans `%APPDATA%\Wouzz\settings.json` (champ facultatif `camera_bubble`) ; l'état « active » en mémoire, faux à chaque lancement

| Champ | Type | Obligatoire | Contrainte |
|---|---|---|---|
| `x`, `y` | entiers, pixels physiques du bureau | non (absent : en bas à droite de l'écran du curseur, à 24 px des bords) | le centre de la bulle doit tomber sur un écran branché, sinon place par défaut |
| `diameter` | entier, pixels | non (absent : 200) | borné à 120–400 ; une valeur hors bornes est ramenée dans les bornes |

Un ancien `settings.json` sans `camera_bubble` reste valide (champ facultatif, `SETTINGS_VERSION` inchangée).

**Contrôle d'accès vérifié** : sans objet (données sur le PC du créateur seulement)

### Où chaque règle est vérifiée

| Règle de la spec | Où (base / serveur ; navigateur en plus) |
|---|---|
| Taille entre 120 et 400 px | cœur Rust (domaine `BubblePlacement`) ; la page envoie seulement le sens de la molette |
| Place et taille gardées, d'un lancement à l'autre | cœur Rust (`SettingsService`, écrit à la fin d'un déplacement ou d'un redimensionnement) |
| Bulle désactivée au lancement | cœur Rust (état en mémoire, case décochée à la création du menu) |
| Effets coupés : bulle masquée, webcam éteinte | cœur Rust (la fenêtre est détruite : WebView2 relâche la webcam) |
| Message selon l'erreur (aucune, occupée, refusée) | page de la bulle (`getUserMedia` : `NotFoundError`, `NotReadableError`, `NotAllowedError`) → commande du cœur qui valide le type reçu (liste fermée) |

### Sécurité

- **Secrets** : aucun
- **Formulaires** : aucun ; la commande d'erreur et la commande de la molette n'acceptent qu'une valeur d'une liste fermée, et seulement de la fenêtre qui porte le bon nom (comme `mic-warning`)
- **Checklist** : S8 (aucune nouvelle bibliothèque) ; S9 (webcam allumée seulement bulle active, aucune image gardée hors de la vidéo, aucun envoi réseau ; la CSP `connect-src` reste fermée) ; S11 (messages sans code d'erreur ni nom de périphérique brut) ; S12 (CSP inchangée : `getUserMedia` n'en dépend pas)

### Arbitrages

- **Ce que ce changement peut casser** : le menu de l'icône (une entrée de plus, entre « Couper les effets » et « Afficher aussi la frappe ») ; la lecture de `settings.json` (un champ de plus, facultatif) ; les tests existants des réglages restent verts et un test prouve qu'un ancien fichier est encore lu.
- **Autre façon envisagée** : capter la webcam dans le cœur Rust (Media Foundation) et la dessiner dans le calque Direct2D ; écartée : bien plus de code (décodage, conversion des formats de webcam, rendu) pour le même résultat, alors que la WebView le fait déjà.

### Fichiers

Organisation générale : voir « Organisation des fichiers » dans `docs/technical.md`.

| Fichier | À créer / à modifier | Rôle |
|---|---|---|
| `src-tauri/src/features/camera/mod.rs` | à créer | état de la bulle (active, effets coupés), commandes `camera_bubble_wheel`, `camera_failed` |
| `src-tauri/src/features/camera/domain/bubble_placement.rs` | à créer | place par défaut, taille bornée, pas de la molette, place hors écran ramenée |
| `src-tauri/src/features/camera/infrastructure/bubble_window.rs` | à créer | fenêtre ronde non protégée, dossier WebView2 à part, déplacements et tailles retenus |
| `src-tauri/src/features/camera/infrastructure/camera_warning_window.rs` | à créer | fenêtre protégée du message, « Ouvrir les paramètres de la caméra » (`ms-settings:privacy-webcam`) |
| `src/app/camera-bubble/camera-bubble.tsx` | à créer | `<video>` en miroir, glisser, molette, erreurs de `getUserMedia` |
| `src/app/camera-warning/camera-warning.tsx` | à créer | le message et ses boutons |
| `src/shared/lib/camera-api.ts` | à créer | appels des commandes de la bulle ; type d'erreur tiré du nom de l'erreur |
| `src-tauri/src/features/settings/mod.rs` | à modifier | champ facultatif `camera_bubble`, lecture et écriture |
| `src-tauri/src/features/tray/menu_items.rs` | à modifier | case « Bulle caméra », décochée au lancement |
| `src-tauri/src/features/tray/mod.rs` | à modifier | case cochée ou décochée ; effets coupés ou rétablis |
| `src-tauri/src/lib.rs` | à modifier | module `camera`, commandes enregistrées |
| `src-tauri/capabilities/default.json` | à modifier | `camera-bubble` (déplacer la fenêtre) et `camera-warning` (aucune permission) |
| `src/main.tsx` | à modifier | écrans `camera-bubble` et `camera-warning` |

Classes et patrons de conception : `BubblePlacement` (domaine, valeurs pures) · `CameraBubble` (service : état et transitions) · `BubbleWindow`, `CameraWarningWindow` (adaptateurs Tauri, comme `MicWarningWindow`)

### Cas limites et états à couvrir

| Cas | Ce que vit la personne | Tâche | Preuve |
|---|---|---|---|
| La webcam met un instant à s'allumer | bulle au fond sombre, puis l'image | T34 | @manuel |
| Écran débranché depuis le dernier lancement (place gardée hors écran) | la bulle revient en bas à droite de l'écran du curseur | T35 | test unitaire « place hors écran ramenée » |
| `settings.json` d'avant US-011, ou taille modifiée à la main (999) | Wouzz démarre ; taille ramenée à 400 | T35 | test unitaire des réglages |
| Molette tournée vite, au-delà des bornes | la bulle s'arrête à 120 ou 400 px | T35 | test unitaire « taille bornée » |
| Webcam débranchée pendant que la bulle est active | la bulle se ferme, message « Aucune caméra trouvée » | T36 | @manuel |
| Bulle cochée puis effets coupés, puis rétablis | la bulle disparaît (voyant éteint), puis revient à sa place | T36 | @manuel |
| Case cochée pendant que les effets sont coupés | la case reste cochée, la bulle apparaît au retour des effets | T36 | @manuel |

## Tâches

> US terminée quand : « Bulle caméra » cochée, le visage du créateur apparaît en miroir dans un médaillon rond qu'il déplace et redimensionne, et que la vidéo montre au même endroit, à la même taille ; sans webcam utilisable, un message dit quoi faire.

- [x] **T34 – Cocher « Bulle caméra » et voir son visage, en miroir, dans un médaillon rond, aussi dans la vidéo** · US-011
  - Objectif : la case « Bulle caméra » du menu de l'icône, décochée au lancement ; cochée, un médaillon rond de 200 px, liseré sombre, en bas à droite de l'écran du curseur (24 px des bords), montre la webcam en miroir ; décochée, il disparaît et le voyant de la webcam s'éteint ; la vidéo montre la bulle
  - Dépend de : — (US-004, US-005 et US-007 terminées)
  - Fichiers : à créer : `src-tauri/src/features/camera/mod.rs`, `src-tauri/src/features/camera/infrastructure/bubble_window.rs`, `src/app/camera-bubble/camera-bubble.tsx` · à modifier : `src-tauri/src/features/tray/menu_items.rs`, `src-tauri/src/features/tray/mod.rs`, `src-tauri/src/lib.rs`, `src-tauri/capabilities/default.json`, `src/main.tsx`
  - Vérification : US-011 critère 1 – case cochée : visage en médaillon rond en bas à droite, main droite levée du côté droit ; enregistrement d'une minute : la vidéo montre la bulle au même endroit ; relance de Wouzz : case décochée, voyant éteint
  - Tests : aucun (rythme rapide : comportement visible, scénarios `@manuel` « Bulle activée… », « Claire lève la main droite… », « Wouzz relancé : la bulle est désactivée… ») ; les tests existants du menu restent verts
  - Attention : prouver d'abord que WebView2 ne montre aucune demande « utiliser la caméra » avec le dossier à part et `--use-fake-ui-for-media-stream` ; si ce n'est pas le cas, la tâche s'arrête et la question revient à la personne (bibliothèque `webview2-com` pour répondre à la demande, avec son accord). La bulle n'est jamais protégée de la capture.

- [x] **T35 – Déplacer la bulle, la redimensionner à la molette, et la retrouver à sa place au lancement suivant** · US-011
  - Objectif : la bulle se déplace en la faisant glisser ; la molette, curseur posé dessus, la grandit ou la rétrécit entre 120 et 400 px, autour de son centre ; place et taille sont gardées dans `settings.json` et reprises à la prochaine activation, même après une relance
  - Dépend de : T34
  - Fichiers : à créer : `src-tauri/src/features/camera/domain/bubble_placement.rs` · à modifier : `src-tauri/src/features/settings/mod.rs`, `src-tauri/src/features/camera/infrastructure/bubble_window.rs`, `src/app/camera-bubble/camera-bubble.tsx`
  - Vérification : US-011 critère 1 – bulle glissée en bas à gauche, une minute enregistrée : la vidéo la montre en bas à gauche, à la même taille ; US-011 critère 2 – molette jusqu'à environ 300 px : elle y reste ; à 400 px puis 120 px, elle ne va pas plus loin ; Wouzz relancé, case cochée : en bas à gauche, à 300 px
  - Tests : unitaire : « La taille de la bulle reste entre 120 et 400 px » (plan du scénario), place par défaut en bas à droite, place hors écran ramenée ; réglages : un ancien `settings.json` sans bulle reste lu, une taille hors bornes est ramenée
  - Attention : écrire `settings.json` à la fin d'un déplacement ou d'une série de crans de molette, jamais à chaque pixel (disque lent)

- [x] **T36 – Un message clair sans webcam, webcam occupée ou accès refusé ; la bulle suit les effets** · US-011
  - Objectif : sans webcam, webcam utilisée par une autre application ou accès refusé par Windows, la bulle se ferme, la case se décoche et une petite fenêtre de Wouzz le dit (« Aucune caméra trouvée », « La caméra est utilisée par une autre application », l'accès refusé et comment l'autoriser, avec « Ouvrir les paramètres de la caméra ») ; « Couper les effets » masque la bulle et éteint la webcam, « Activer les effets » la rend si la case est cochée
  - Dépend de : T35
  - Fichiers : à créer : `src-tauri/src/features/camera/infrastructure/camera_warning_window.rs`, `src/app/camera-warning/camera-warning.tsx`, `src/shared/lib/camera-api.ts` · à modifier : `src-tauri/src/features/camera/mod.rs`, `src-tauri/src/features/tray/mod.rs`, `src/app/camera-bubble/camera-bubble.tsx`, `src-tauri/capabilities/default.json`, `src/main.tsx`
  - Vérification : US-011 critère 3 – webcam débranchée : « Aucune caméra trouvée », aucune bulle ; webcam prise par l'application Caméra : message « utilisée par une autre application » ; accès coupé dans Confidentialité > Caméra : explication et bouton qui ouvre cette page ; aucun message dans la vidéo ; effets coupés : bulle disparue, voyant éteint ; rétablis : bulle revenue à sa place
  - Tests : unitaire (vitest) : le nom d'erreur de `getUserMedia` donne le bon message (`NotFoundError`, `NotReadableError`, `NotAllowedError`, autre) ; scénarios `@manuel` « Aucune webcam… », « Webcam utilisée par Teams… », « Accès à la caméra refusé… », « Effets coupés… »
  - Attention : l'erreur d'accès refusé par Windows doit être vérifiée sur le PC (`NotAllowedError` attendu) ; une erreur inconnue donne le message « caméra utilisée ou indisponible », jamais un code brut

- [x] **T73 – Ouvrir la bulle dans le moteur WebView2 commun, et revenir à la caméra par défaut** · US-011 (correction du test groupé, décidée par la personne le 2026-12-09)
  - Objectif : la bulle n'a plus de moteur WebView2 à part (dossier `camera-bubble-webview`, arguments de navigateur) : sur le PC de la personne, il ne démarre pas (`failed to create webview`, 0x8000FFFF). Elle utilise le moteur commun et répond seule « oui » à la demande de caméra (événement `PermissionRequested` de WebView2, par `webview2-com` 0.39.1, dépendance directe ajoutée avec l'accord de la personne, déjà compilée via Tauri) ; les autres fenêtres de contrôle refusent toujours. Si la caméra choisie est introuvable ou occupée, la bulle revient à la caméra par défaut au lieu de se fermer, et la notification le dit
  - Dépend de : T36
  - Fichiers : à modifier : `src-tauri/Cargo.toml`, `src-tauri/src/features/camera/infrastructure/bubble_builder.rs`, `src/features/camera/ui/containers/camera-bubble.tsx`, `src/shared/lib/camera-api.ts`, `docs/technical.md`
  - Vérification : depuis l'installeur, la bulle s'ouvre et montre la webcam, sans demande d'accès à l'écran ; NVIDIA Broadcast choisi dans Réglages > Bulle caméra : son image ; caméra choisie occupée : caméra par défaut et notification
  - Tests : vitest : repli sur la caméra par défaut ; unitaire : seule la demande de caméra est acceptée

- [x] **T77 – Garder la bulle à sa taille et à sa place pendant le zoom en direct** · US-011 (ajout du test groupé, décidé par la personne le 2026-12-09)
  - Objectif : la loupe plein écran de Windows grossit tout, bulle comprise. Pendant le zoom, Wouzz réduit la fenêtre de la bulle du facteur du zoom et la place pour qu'une fois grossie elle retombe à sa taille et à sa place normales ; il suit chaque changement du zoom (niveau, déplacement) ; à la sortie du zoom, la bulle reprend sa vraie taille et sa place. La place et la taille gardées dans les réglages ne changent jamais. Compromis accepté : image un peu plus floue pendant le zoom
  - Dépend de : T73
  - Fichiers : à modifier : `src-tauri/src/features/zoom/domain/live_zoom.rs`, `src-tauri/src/features/zoom/mod.rs`, `src-tauri/src/features/camera/infrastructure/bubble_frame.rs`, `src-tauri/src/features/camera/mod.rs` · à créer : règle pure de compensation
  - Vérification : bulle en bas à droite, zoom ×2 qui suit la souris : la bulle reste en bas à droite, à sa taille ; sortie du zoom : rien ne bouge
  - Tests : unitaire : « vue zoomée → rectangle compensé de la bulle » ; « zoom ×1 : rectangle inchangé »

## Choix faits par Pulse

- T34 · autorisation WebView2 acceptée d'office par `--use-fake-ui-for-media-stream`, dans un dossier de données WebView2 réservé à la bulle · Autre possibilité : répondre à la demande de WebView2 par la bibliothèque `webview2-com` (une dépendance de plus) · Raison : aucune bibliothèque ; l'accès reste contrôlé par Windows.

## Points d'attention

| Risque | Tâche | Ce qu'on prévoit |
|---|---|---|
| WebView2 affiche sa propre demande d'accès à la caméra | T34 | prouvé en premier ; sinon arrêt et question à la personne |
| Un second dossier WebView2 coûte de la mémoire (un processus WebView2 de plus) | T34 | créé seulement bulle active, détruit à la désactivation ; noté au journal |
| La bulle prend le focus et vole les touches du créateur | T34 | fenêtre sans focus au clic (elle ne garde le focus que le temps d'un glisser) ; à vérifier au test |
| Écritures répétées de `settings.json` pendant un glisser | T35 | écriture une seule fois, à la fin du geste |

## Journal

> Une ligne par événement (règles de réalisation) : tâche enregistrée, plan validé ou modifié, correction, annulation, test groupé. La remarque est obligatoire pour un mode autonome, un test reporté ou non concluant, une relecture absente ou un constat laissé sans correction.

| Date | Tâche | Commit | Remarque (écart, limite connue, idée pour plus tard) |
|---|---|---|---|
| 2026-12-07 | — | — | plan validé ; avertissements gardés : T34 (8 fichiers), T35 (4 fichiers), T36 (8 fichiers) |
| 2026-12-07 | T34 | feat(T34): montre la bulle caméra en miroir | mode autonome · test reporté · rythme rapide · relecture de l'US à la fin ; écarts : `bubble_placement.rs` créé dès T34 (place par défaut) ; choix à confirmer : arguments WebView2 `--use-fake-ui-for-media-stream` et `--auto-accept-camera-and-microphone-capture` (Microsoft les déconseille en production et ne garantit pas leur durée : repli `webview2-com` avec votre accord si une demande s'affiche ou s'ils disparaissent), taille en pixels physiques (plus petite à 150 %), dossier WebView2 de la bulle dans `%LOCALAPPDATA%\ch.wouzz.app\camera-bubble-webview` ; limite : absence de demande caméra et de vol de focus non vue (première chose à vérifier au test) ; 2 tests unitaires, suite verte (lib 158, vitest 46) |
| 2026-12-07 | T35 | feat(T35): déplace et redimensionne la bulle, gardée d'un lancement à l'autre | mode autonome · test reporté · rythme rapide · relecture de l'US à la fin ; écarts : `bubble_commands.rs`, `debounced_save.rs` créés, `camera-api.ts` créé dès T35 (T36 le modifiera), `lib.rs` modifié ; choix à confirmer : fin du geste par `Moved` + 600 ms de calme, cran de molette 20 px (molette vers le haut : grandir), taille gardée quand l'écran est débranché ; limite : glisser et molette sur une fenêtre sans focus non vus ; 7 tests unitaires, 4 d'intégration, 3 vitest, suites vertes (lib 164, vitest 49) |
| 2026-12-07 | T36 | feat(T36): dit pourquoi la caméra manque et suit les effets | mode autonome · test reporté · rythme rapide · relecture de l'US à la fin ; écarts : `camera_problem.rs` créé (règle `is_bubble_shown`), `mic_warning_window.rs` (`open_settings_page` extrait), `control_windows.rs` (visibilité `pub(crate)`), `lib.rs` modifiés ; choix à confirmer : message impossible à ouvrir → rien d'affiché (journal), case décochée ; limite : `NotAllowedError` pour l'accès refusé et focus du message à vérifier sur le PC ; 2 tests Rust, 4 vitest, suites vertes (lib 166, vitest 53) |
| 2026-12-07 | US-011 | fix(US-011): range l'interface de la bulle et la garde ronde | correction : 1 Haute, 2 Moyenne, 4 Basse de la relecture de l'US ; constat 7 (dépendances croisées) écarté ; conteneurs et composite dans `src/features/camera/ui/`, `--graphite-900`, forme refaite au changement d'échelle, bulle fermée (place écrite) à « Quitter », message « indisponible » si la bulle ne s'ouvre pas, `bubble_rules.rs` ; `bubble_window.rs` à 300 lignes (limite atteinte) ; suites vertes (lib 166, vitest 53) |
| 2026-12-07 | US-011 | docs(US-011): relecture de contrôle | relecture de contrôle ✅ ; 2 Basse écartés (import de `recording.css`, deux commentaires d'emplacement) ; US prête au test groupé |
| 2026-12-09 | US-011 | e435355 | test groupé conforme sur l'installeur du 2026-12-09 (12:41), après corrections : bulle dans le moteur WebView2 commun (T73, l'environnement à part échouait en 0x8000FFFF), Ctrl + Maj + C (T74), vidéo découpée à la forme, caméras DirectShow (NVIDIA Broadcast) dans la liste, repli sur la caméra par défaut, bulle compensée pendant le zoom (T77) |
