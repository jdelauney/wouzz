# Plan – Wouzz – US-004 Enregistrer l'écran avec les effets

> Produit par `/pulse:plan` le 2026-12-06 à partir de `SPEC-US-004-enregistrer-l-ecran-avec-les-effets.md` (même dossier, verrouillée) et de `docs/technical.md`.
> La spec dit **ce que** l'utilisateur obtient ; ce plan décide **comment** le construire (« Conception technique »), puis le découpe en tâches.
> Un plan par spec, donc par user story. Numéros de tâche uniques dans tout le projet : ce plan reprend après le plus grand `Tn` des autres plans de `aidd_docs/tasks/`.
> La tâche « Mettre en ligne la première version » figure uniquement dans le plan de la **dernière US Indispensable du parcours** (`docs/user-stories.md`).
> Statuts : `[ ]` à faire · `[~]` en cours · `[x]` terminé : c'est le tableau de suivi des tâches.
> Une tâche qui attend une décision de la personne porte la sous-ligne facultative `En pause : Q<n> (votre décision)`.
> Chaque tâche est petite (une seule chose visible à tester) et livre de la valeur (découpage vertical).

## Vue d'ensemble

- **US** : US-004 – Enregistrer l'écran avec les effets · **Groupe** : Enregistrer une vidéo · **Priorité** : Indispensable
- **Tâches** : 4 (T10 à T13)
- **S'appuie sur** : US-001 (T1 à T3), US-002 (T4, T5), US-003 (T6 à T9) : les effets doivent exister pour être enregistrés
- **Fichiers par tâche** : T10, T11 et T13 dépassent 3 fichiers, car un module Rust neuf se compose de petits fichiers (domaine, infrastructure, test) ; chaque tâche ne livre qu'une chose visible à tester
- **Statut** : validé
- **Envoi** : local
- **En parallèle avec** : aucune

## Ordre des tâches

```mermaid
flowchart LR
    T10[T10 – Premier MP4 depuis le menu] --> T11[T11 – Barre REC et compte à rebours]
    T10 --> T12[T12 – Raccourci, quitter, proportions]
    T10 --> T13[T13 – Disque plein]
```

## Avant de commencer

- rien

## Conception technique

> D'après « Pile retenue », « Organisation des fichiers », « Données et contrôle d'accès » et « Secrets et variables d'environnement » de `docs/technical.md` : y renvoyer plutôt que les recopier.

### Pile et services

| Élément | Choix | Pourquoi (en une phrase) |
|---|---|---|
| Capture et encodage | `windows-capture` 2.0.1 (« Pile retenue ») : capture de l'écran entier (calque d'effets et curseur compris) et encodeur MP4 H.264 matériel de Media Foundation | L'écran se capture tel que le créateur le voit, et l'encodage par la carte graphique évite les images perdues (risque du PRD § 8). |
| Fenêtres de contrôle | Barre d'enregistrement et compte à rebours en React (fenêtres Tauri transparentes, toujours au-dessus, sans barre des tâches), exclues de la capture par `set_content_protected` | Décision technique du 2026-12-06 ; maquette retenue. |
| Raccourci Ctrl + Maj + R | `RegisterHotKey` de Win32 via `windows` 0.101 | Déjà dans la pile : aucune bibliothèque en plus. |
| Notification Windows | `tauri-plugin-notification` 2.8.1, plugin officiel de Tauri (**nouvelle bibliothèque, à approuver** : voir « Ajouts proposés par Pulse ») | Une notification Windows propre exige l'identité de l'app (AppUserModelID), que le plugin gère en développement comme une fois installé. |
| Données | Vidéos dans `Vidéos\Wouzz\` (« Données et contrôle d'accès ») ; état de l'enregistrement en mémoire | — |
| Services externes | aucun | 100 % local. |

### Écrans

| Écran de la spec | Adresse | Public ou réservé | Référencement (écran public) |
|---|---|---|---|
| Le menu de l'icône | menu natif de la zone de notification (sans objet) | réservé | sans objet |
| Le compte à rebours | fenêtre Tauri `countdown`, centrée sur l'écran à enregistrer (sans objet) | réservé | sans objet |
| La barre d'enregistrement | fenêtre Tauri `recording-bar` (`src/app/recording-bar/`), en haut au centre, déplaçable (sans objet) | réservé | sans objet |
| Le message « disque plein » | notification Windows (sans objet) | réservé | sans objet |

Maquette : `docs/design/maquettes/US-004-enregistrer-l-ecran-avec-les-effets/retenue/` (v1 « Pilule compacte » + icône du micro de US-005) · Design : `docs/design.md`

Motifs (`ui/motifs.md`) : notification (§ 1, message d'erreur qui reste jusqu'à fermeture) ; infobulle du bouton Arrêter.

### Données

#### Vidéo

**Stockée** : fichier MP4 dans `Vidéos\Wouzz\` (dossier Vidéos de la session Windows, créé au besoin)

| Champ | Type | Obligatoire | Contrainte |
|---|---|---|---|
| nom | texte | oui | `AAAA-MM-JJ HH-MM.mp4` ; si pris : `AAAA-MM-JJ HH-MM (2).mp4`, `(3)`… ; jamais d'écrasement |
| image | H.264 | oui | hauteur 1080, largeur proportionnelle à l'écran, arrondie au nombre pair ; 30 images/s |

#### État de l'enregistrement

**Stockée** : en mémoire, dans le cœur Rust

| Champ | Type | Obligatoire | Contrainte |
|---|---|---|---|
| état | prêt / compte à rebours / en cours / arrêt | oui | transitions : prêt → compte à rebours → en cours → arrêt → prêt |
| début | horodatage | en cours | fin du compte à rebours |

**Contrôle d'accès vérifié** : sans objet (fichiers de la session Windows du créateur)

### Où chaque règle est vérifiée

| Règle de la spec | Où (base / serveur ; navigateur en plus) |
|---|---|
| Fenêtres de contrôle jamais dans la vidéo | cœur Rust : chaque fenêtre de contrôle et le menu de l'icône sont protégés de la capture à leur création |
| Écran du curseur au démarrage | cœur Rust (écran sous le curseur au moment de « Démarrer ») |
| 1080p, 30 i/s, proportions gardées | cœur Rust, domaine `video_format` |
| 🔒 Disque plein : arrêt, vidéo lisible | cœur Rust : contrôle de l'espace libre avant le démarrage et chaque seconde ; arrêt propre de l'encodeur (fichier finalisé) sous le seuil |
| Nom par date et heure, jamais d'écrasement | cœur Rust, domaine `video_naming` |
| Ctrl + Maj + R, arrêter depuis le menu, quitter = arrêter et garder | cœur Rust (raccourci global, menu, fermeture) |

### Sécurité

- **Secrets** : aucun
- **Formulaires** : aucun
- **Checklist** : S1 ; S8 (`windows-capture` 2.0.1 et `tauri-plugin-notification` 2.8.1 fixés, `Cargo.lock` versionné, `cargo audit`) ; S9 (seul l'écran du curseur est capturé, rien n'est envoyé) ; S11 (la notification ne montre que le dossier `Vidéos\Wouzz`, pas de chemin système ni d'erreur brute) ; règle propre au projet : les fenêtres de contrôle n'apparaissent jamais dans les vidéos

### Arbitrages

- **Ce que ce changement peut casser** : le menu de l'icône de US-001 (nouvelles entrées) ; la fluidité du calque pendant l'encodage (vérifiée dans la fiche de test : anneau fluide pendant un enregistrement de 4 minutes).
- **Autre façon envisagée** : dessiner les effets dans chaque image de la vidéo après capture, sans calque capturé ; écartée : deux rendus à maintenir, et risque d'effets en double (PRD § 8).

### Fichiers

Organisation générale : voir « Organisation des fichiers » dans `docs/technical.md`.

| Fichier | À créer / à modifier | Rôle |
|---|---|---|
| `src-tauri/Cargo.toml` | à modifier | ajoute `windows-capture` 2.0.1, puis `tauri-plugin-notification` 2.8.1 (T13) |
| `src-tauri/src/features/recording/mod.rs` | à créer | module d'enregistrement |
| `src-tauri/src/features/recording/domain/video_naming.rs` | à créer | nom par date et heure, suffixe « (n) » si pris |
| `src-tauri/src/features/recording/domain/video_format.rs` | à créer | taille de sortie (1080 px de haut, proportions, largeur paire), 30 i/s |
| `src-tauri/src/features/recording/domain/recording_state.rs` | à créer | états et transitions, seuil d'espace disque |
| `src-tauri/src/features/recording/infrastructure/screen_recorder.rs` | à créer | capture de l'écran choisi et encodage MP4 (`windows-capture`) |
| `src-tauri/src/features/recording/infrastructure/disk_space.rs` | à créer | espace libre du disque de `Vidéos\Wouzz` |
| `src-tauri/src/features/input/infrastructure/hotkey.rs` | à créer | Ctrl + Maj + R |
| `src-tauri/src/features/tray/mod.rs` | à modifier | « Démarrer / Arrêter l'enregistrement » ; menu protégé de la capture ; « Quitter » arrête d'abord |
| `src-tauri/src/lib.rs` | à modifier | commandes Tauri d'enregistrement, fenêtres de contrôle |
| `src-tauri/capabilities/default.json` | à modifier | droits des nouvelles fenêtres (événements, déplacement, notification) |
| `src/app/recording-bar/recording-bar.tsx` | à créer | la pilule : poignée, voyant, REC, chrono, micro, Arrêter |
| `src/app/recording-bar/countdown.tsx` | à créer | le compte à rebours 3, 2, 1 |
| `src/main.tsx` | à modifier | choisit l'écran React selon la fenêtre Tauri |
| `src-tauri/tests/video_naming.rs`, `src-tauri/tests/disk_full.rs` | à créer | tests d'intégration |

Classes et patrons de conception : `VideoNaming` (domaine : date + noms existants → nom libre) · `VideoFormat` (domaine : taille d'écran → taille de sortie) · `RecordingSession` (machine à états) · `ScreenRecorder` (adaptateur `windows-capture`, derrière un trait `Recorder` pour les tests) · `DiskSpace` (trait, doublé dans les tests) · `Notifier` (trait, adaptateur `tauri-plugin-notification`).

### Cas limites et états à couvrir

| Cas | Ce que vit la personne | Tâche | Preuve |
|---|---|---|---|
| Deux enregistrements dans la même minute | le second s'appelle « … (2).mp4 », le premier est intact | T10 | test d'intégration « US-004-1 – Deux enregistrements dans la même minute : le premier n'est pas écrasé » |
| Dossier `Vidéos\Wouzz` absent | il est créé au premier enregistrement | T10 | test d'intégration |
| « Démarrer » pressé deux fois (menu puis raccourci) | un seul enregistrement | T12 | @manuel |
| Écran 1920 × 1200 ou ultra-large | proportions gardées, 1080 px de haut | T12 | @manuel |
| Écran à l'échelle 150 % | la vidéo couvre tout l'écran, sans recadrage | T10 | @manuel |
| Disque plein en cours | arrêt, vidéo finalisée et lisible, notification | T13 | test d'intégration « US-004-3 – Disque plein après 3 minutes… » |
| Disque déjà plein | rien ne démarre, notification | T13 | test d'intégration « US-004-3 – Disque déjà plein au démarrage… » |
| « Quitter Wouzz » en cours | vidéo arrêtée, finalisée, gardée | T12 | @manuel |
| Écran débranché pendant l'enregistrement | arrêt propre, vidéo gardée | T13 | @manuel |

## Tâches

> US terminée quand : le créateur démarre un enregistrement d'un clic ou de Ctrl + Maj + R, voit la pilule compter, l'arrête, et trouve dans `Vidéos\Wouzz` un MP4 1080p de son écran avec ses effets, sans aucune fenêtre de contrôle ; un disque plein ne lui fait rien perdre.

- [x] **T10 – Enregistrer l'écran du curseur en MP4 depuis le menu de l'icône** · US-004
  - Objectif : « Démarrer l'enregistrement » puis « Arrêter l'enregistrement » dans le menu de l'icône produisent `Vidéos\Wouzz\AAAA-MM-JJ HH-MM.mp4`, en 1080p à 30 i/s, de l'écran où était le curseur, avec l'anneau, les clics et les touches ; jamais d'écrasement
  - Dépend de : T3, T5, T8
  - Fichiers : à créer : `src-tauri/src/features/recording/mod.rs`, `src-tauri/src/features/recording/session.rs`, `src-tauri/src/features/recording/domain/video_naming.rs`, `src-tauri/src/features/recording/domain/video_format.rs`, `src-tauri/src/features/recording/domain/recording_state.rs`, `src-tauri/src/features/recording/infrastructure/screen_recorder.rs`, `src-tauri/src/features/recording/infrastructure/frame_scaler.rs`, `src-tauri/src/features/recording/infrastructure/system_context.rs`, `src-tauri/src/features/recording/infrastructure/video_folder.rs`, `src-tauri/src/features/tray/menu_protection.rs`, `src-tauri/tests/video_naming.rs` · à modifier : `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock`, `src-tauri/src/features/tray/mod.rs`, `src-tauri/src/lib.rs`
  - Vérification : US-004 critère 1 – enregistrer 1 minute avec clics et Ctrl + T, ouvrir le MP4 : 1920 × 1080, anneau, ondes et « Ctrl + T » visibles ; US-004 critère 4 – curseur sur le second écran au démarrage : c'est lui qui est enregistré
  - Tests : US-004-1, « Démarrage le 6 décembre 2026 à 14 h 32 : vidéo « 2026-12-06 14-32.mp4 » », « Deux enregistrements dans la même minute : le premier n'est pas écrasé » (intégration)
  - Attention : protéger dès maintenant le menu natif de l'icône de la capture (`SetWindowDisplayAffinity` sur la fenêtre du menu, qui appartient au processus de Wouzz) ; si Windows le refuse, question en attente (remplacer le menu natif par une fenêtre de contrôle)

- [x] **T11 – Voir le compte à rebours et la barre d'enregistrement, jamais dans la vidéo** · US-004
  - Objectif : après « Démarrer », 3-2-1 au centre de l'écran, puis la pilule (poignée, voyant violet qui pulse, REC, chrono, micro, Arrêter) en haut au centre, déplaçable ; « Arrêter » arrête ; ni le compte à rebours, ni la pilule, ni le menu ne sont dans la vidéo
  - Dépend de : T10
  - Fichiers : à créer : `src/app/recording-bar/recording-bar.tsx`, `src/app/recording-bar/countdown.tsx`, `src/app/recording-bar/recording-bar.css`, `src-tauri/src/features/recording/infrastructure/control_windows.rs` · à modifier : `src/main.tsx`, `src-tauri/src/lib.rs`, `src-tauri/capabilities/default.json`, `src-tauri/src/features/recording/mod.rs`, `src-tauri/src/features/recording/session.rs`, `src-tauri/src/features/tray/mod.rs`, `src-tauri/tests/video_naming.rs`
  - Vérification : US-004 critère 2 – enregistrer en ouvrant le menu et en déplaçant la pilule : la vidéo ne montre ni la pilule ni le menu, mais l'anneau et les clics ; reproduit `docs/design/maquettes/US-004-enregistrer-l-ecran-avec-les-effets/retenue/` : zones pilule, compte à rebours, infobulle et focus d'Arrêter, sur fond clair et sombre
  - Tests : aucun (rythme rapide : « Barre d'enregistrement et menu de l'icône ouverts pendant l'enregistrement : absents de la vidéo », « Compte à rebours : il n'apparaît pas dans la vidéo » sont `@manuel`)
  - Attention : chaque fenêtre de contrôle est protégée (`set_content_protected(true)`) **avant** d'être montrée ; le calque d'effets, lui, ne l'est jamais

- [x] **T12 – Démarrer et arrêter par Ctrl + Maj + R, quitter sans rien perdre, garder les proportions** · US-004
  - Objectif : Ctrl + Maj + R démarre ou arrête ; « Quitter Wouzz » pendant un enregistrement l'arrête et garde la vidéo ; un écran qui n'est pas en 16:9 garde ses proportions à 1080 px de haut
  - Dépend de : T10
  - Fichiers : à créer : `src-tauri/src/features/input/infrastructure/hotkey.rs` · à modifier : `src-tauri/src/features/tray/mod.rs`, `src-tauri/src/features/recording/domain/video_format.rs`, `src-tauri/src/features/input/mod.rs`, `src-tauri/src/lib.rs`, `src-tauri/src/features/recording/mod.rs`, `src-tauri/src/features/recording/session.rs`, `src-tauri/src/features/recording/infrastructure/system_context.rs`, `src-tauri/src/features/recording/infrastructure/screen_recorder.rs`, `src-tauri/src/features/recording/infrastructure/control_windows.rs`, `src-tauri/tests/video_naming.rs`
  - Vérification : US-004 critère 1 – Ctrl + Maj + R, 10 s, Ctrl + Maj + R : vidéo de 10 s ; « Quitter Wouzz » après 1 minute : vidéo lisible jusqu'au bout ; sur un écran 1920 × 1200 : vidéo 1728 × 1080
  - Tests : aucun (rythme rapide : « Ctrl + Maj + R : démarre, puis arrête l'enregistrement », « Arrêt depuis le menu de l'icône », « Quitter Wouzz pendant un enregistrement : la vidéo est gardée », « Écran de 1920 × 1200 : la vidéo garde ses proportions », « Enregistrement de 4 minutes : une vidéo MP4 en 1080p avec l'anneau, les clics et les touches », « Deux écrans, curseur sur le second : c'est le second écran qui est enregistré » sont `@manuel`)
  - Attention : si Ctrl + Maj + R est déjà pris par une autre application, Wouzz le dit une fois par une notification et le menu reste utilisable

- [x] **T13 – Arrêter proprement quand le disque est plein, et prévenir** · US-004
  - Objectif : sous le seuil d'espace libre, l'enregistrement ne démarre pas, ou s'arrête en gardant une vidéo lisible ; une notification Windows l'explique
  - Dépend de : T10
  - Fichiers : à créer : `src-tauri/src/features/recording/infrastructure/disk_space.rs`, `src-tauri/tests/disk_full.rs`, `src-tauri/src/features/recording/domain/notice.rs`, `src-tauri/src/features/recording/disk_guard.rs`, `src-tauri/src/features/recording/infrastructure/toast_notifier.rs` · à modifier : `src-tauri/src/features/recording/domain/recording_state.rs`, `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock`, `src-tauri/src/lib.rs`, `src-tauri/src/features/recording/mod.rs`, `src-tauri/src/features/recording/session.rs`, `src-tauri/src/features/recording/infrastructure/video_folder.rs`, `src-tauri/src/features/tray/mod.rs`, `docs/technical.md`
  - Vérification : US-004 critère 3 – avec un seuil abaissé pour le test (variable de développement documentée), l'enregistrement s'arrête, la vidéo se lit jusqu'au bout, la notification s'affiche ; seuil au-dessus de l'espace libre : rien ne démarre
  - Tests : « Disque plein après 3 minutes : arrêt, vidéo de 3 minutes lisible, message », « Disque déjà plein au démarrage : l'enregistrement ne démarre pas » (intégration, `DiskSpace` et `Recorder` doublés)

- [x] **T75 – Prévenir quand un enregistrement ne démarre pas** · US-004 (correction du test groupé, 2026-12-09)
  - Objectif : un échec au démarrage (dossier, écran, encodeur, capture) ne laisse plus seulement une infobulle : une notification Windows « L'enregistrement n'a pas pu démarrer » le dit, avec la cause en mots simples
  - Dépend de : T13
  - Fichiers : à modifier : `src-tauri/src/features/tray/recording_actions.rs`, `src-tauri/src/features/recording/domain/notice.rs`, `src-tauri/src/features/recording/recording_service.rs`, `src-tauri/src/features/recording/mod.rs` · à créer : `src-tauri/src/features/recording/domain/start_failure.rs`, `src-tauri/src/features/recording/start_failure.rs`
  - Vérification : dossier Vidéos inaccessible : notification
  - Tests : intégration : notification au démarrage manqué

## Ajouts proposés par Pulse

| Détail | Proposition | Pourquoi ça compte | Tâche | Décision |
|---|---|---|---|---|
| Notifications | Ajouter la bibliothèque `tauri-plugin-notification` 2.8.1 (plugin officiel de Tauri) pour les notifications Windows | La spec demande des notifications Windows (disque plein ; micro débranché dans US-005) ; le plugin gère l'identité de l'app que Windows exige | T13 | accepté |
| Écran enregistré depuis le menu (Q1) | Retenir l'écran où était le curseur juste avant d'ouvrir le menu de l'icône, et enregistrer celui-là | Le critère 4 (« l'écran où se trouve le curseur ») était tenu seulement avec Ctrl + Maj + R | T12 | accepté (2026-12-07) |
| Notification « disque plein » persistante (Q3) | Ajouter `notify-rust` pour garder la notification jusqu'à fermeture | Le motif demande une notification qui reste | T13 | refusé (2026-12-07) : comportement standard de Windows gardé |

## Choix faits par Pulse

- T13 · seuil d'espace libre : 500 Mo (arrêt en cours) et 1 Go (refus au démarrage) · Autre possibilité : un seuil unique · Raison : laisser à l'encodeur la place de finaliser le fichier, et ne pas démarrer pour quelques secondes.

## Points d'attention

| Risque | Tâche | Ce qu'on prévoit |
|---|---|---|
| Le menu natif de l'icône apparaît dans la vidéo | T10 | protection du menu à son ouverture ; sinon question en attente (menu en fenêtre de contrôle) |
| Images perdues, vidéo saccadée (PRD § 8) | T10 | encodeur matériel ; mesure sur 4 minutes dans la fiche de test |
| Effets en double ou absents dans la vidéo (PRD § 8) | T10 | le calque est capturé avec l'écran, jamais redessiné après coup |
| Une notification Windows pendant un enregistrement (micro débranché, US-005) est une fenêtre du système, donc capturée | US-005 | à signaler dans le plan de US-005 |

## Journal

> Une ligne par événement (règles de réalisation) : tâche enregistrée, plan validé ou modifié, correction, annulation, test groupé. La remarque est obligatoire pour un mode autonome, un test reporté ou non concluant, une relecture absente ou un constat laissé sans correction.

| Date | Tâche | Commit | Remarque (écart, limite connue, idée pour plus tard) |
|---|---|---|---|
| 2026-12-06 | — | — | plan validé (bibliothèque `tauri-plugin-notification` 2.8.1 acceptée) |
| 2026-12-06 | T10 | (ce commit) | mode autonome · test reporté au test groupé · rythme rapide · relecture de l'US à la fin ; 3 tests `video_naming` verts ; écarts de fichiers : session, réduction d'image (`frame_scaler`), dossier Vidéos et heure locale (`system_context`), réservation exclusive du fichier (`video_folder`), protection du menu (`menu_protection`) ; `windows-capture` 2.0.1 tire `windows` 0.62.2 en dépendance indirecte ; piège : l'encodeur de `windows-capture` rogne au lieu de réduire, d'où une réduction par le processeur quand l'écran n'est pas en 1080 px de haut (à mesurer en 4K et à 150 %, image à l'endroit à vérifier) ; menu protégé à son ouverture par `EVENT_SYSTEM_MENUPOPUPSTART` (une image ou deux possibles avant, à constater) ; « Quitter » pendant un enregistrement : T12 |
| 2026-12-06 | T11 | (ce commit) | mode autonome · test reporté au test groupé · rythme rapide · relecture de l'US à la fin ; écarts de fichiers : fenêtres de contrôle dans `control_windows.rs`, animations dans `recording-bar.css`, branchement session/tray, doublure dans `tests/video_naming.rs` ; fenêtres créées cachées, protégées puis montrées (détruites si la protection échoue) ; `prevent_exit` sur `ExitRequested` sans code, pour que la fermeture de la dernière fenêtre ne quitte pas Wouzz ; capabilities réduites aux deux fenêtres et à trois permissions ; écarts à la maquette : bouton Arrêter natif stylé et infobulle CSS (comme la maquette), compte à rebours joué une fois ; contrôle de fidélité par captures réelles et focus de la fenêtre filmée à constater au test groupé ; à revoir à l'examen : écran du compte à rebours et écran enregistré choisis séparément ; libellés anticipant T12 (Ctrl + Maj + R) et US-005 (« Micro actif ») |
| 2026-12-06 | T12 | (ce commit) | mode autonome · test reporté au test groupé · rythme rapide · relecture de l'US à la fin ; écarts de fichiers : écran choisi une seule fois au démarrage (`ScreenTarget`) et transmis au compte à rebours, à la barre et à la capture (correction d'un point de T11) ; enregistrement finalisé sur « Quitter » et sur `RunEvent::Exit` ; test unitaire 1920 × 1200 → 1728 × 1080 ; question en attente Q1 : depuis le menu de l'icône, le curseur est sur la zone de notification, donc c'est l'écran principal qui est enregistré (le critère 4 n'est tenu qu'avec Ctrl + Maj + R) ; limites : « Quitter » pendant le compte à rebours laisse une vidéo très courte ; fermeture de session Windows à constater |
| 2026-12-06 | T13 | (ce commit) | mode autonome · test reporté au test groupé · rythme rapide · relecture de l'US à la fin ; 2 tests `disk_full` verts ; écarts de fichiers : messages (`notice.rs`), surveillance (`disk_guard.rs`), adaptateur du plugin (`toast_notifier.rs`), branchement session/tray ; variable de développement `WOUZZ_DISK_THRESHOLD_MB` documentée dans `docs/technical.md` ; notification aussi pour Ctrl + Maj + R déjà pris ; `cargo audit` : 0 vulnérabilité, 4 avertissements « unmaintained » dans l'arbre de Tauri et du plugin ; question en attente Q3 : la notification disparaît après le délai standard de Windows (le plugin 2.8.1 n'a pas d'urgence), la rendre persistante demanderait `notify-rust` ; en développement la notification porte le nom de PowerShell ; `session.rs` à 298 lignes, à découper au prochain ajout |
| 2026-12-06 | — | (ce commit) | examen de l'US : constats 2, 3, 4, 6 à 10 corrigés (service `RecordingService`, capture arrêtée seule détectée et signalée, arrêt pour disque plein qui attend le verrou, sortie sans interblocage (finalisation bornée à 10 s), composants rangés en `features/recording/ui` et appels au cœur dans `shared/lib`, compte à rebours sous « Réduire les animations ») ; constats 1 et 5 en questions (Q1, Q3) ; 11 et 12 écartés ; tests Rust et front verts |
| 2026-12-07 | — | (ce commit) | correction de Q1 (réponse de la personne : retenir l'écran d'avant le menu) : un relevé toutes les 50 ms retient l'écran où le curseur est resté au moins 400 ms, hors barre des tâches, menu de l'icône et débordement de la zone de notification ; l'entrée « Démarrer l'enregistrement » du menu enregistre cet écran, Ctrl + Maj + R garde l'écran du curseur ; repli sur l'écran du curseur si rien n'est retenu ou si l'écran est débranché ; 6 tests `screen_memory` verts ; limites : noms de classe du débordement non confirmés à l'écran, avertissement du micro toujours sur l'écran du curseur (non capturé) ; à vérifier au test groupé avec deux écrans |
| 2026-12-07 | — | (ce commit) | test groupé concluant (fiche SMOKE-TEST de l'US, app en développement) |
