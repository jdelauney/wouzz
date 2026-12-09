# Plan – Wouzz – US-016 Régler chaque effet

> Produit par `/pulse:plan` le 2026-12-07 à partir de `SPEC-US-016-regler-chaque-effet.md` (même dossier, verrouillée) et de `docs/technical.md`.
> La spec dit **ce que** l'utilisateur obtient ; ce plan décide **comment** le construire (« Conception technique »), puis le découpe en tâches.
> Un plan par spec, donc par user story. Numéros de tâche uniques dans tout le projet : ce plan reprend après le plus grand `Tn` des autres plans de `aidd_docs/tasks/`.
> La tâche « Mettre en ligne la première version » figure uniquement dans le plan de la **dernière US Indispensable du parcours** (`docs/user-stories.md`).
> Statuts : `[ ]` à faire · `[~]` en cours · `[x]` terminé : c'est le tableau de suivi des tâches.
> Une tâche qui attend une décision de la personne porte la sous-ligne facultative `En pause : Q<n> (votre décision)`.
> Chaque tâche est petite (une seule chose visible à tester) et livre de la valeur (découpage vertical).

## Vue d'ensemble

- **US** : US-016 – Régler chaque effet · **Groupe** : Régler et mémoriser · **Priorité** : Essentiel
- **Tâches** : 5 (T52 à T56)
- **S'appuie sur** : US-007 (`settings.json`, préréglage « Tutoriel »), US-027 (panneau et menu de secours), les US des effets (US-001 à US-003, US-008 à US-011), US-004 (dossier des vidéos)
- **Statut** : validé le 2026-12-07
- **Envoi** : local
- **En parallèle avec** : aucune

## Ordre des tâches

```mermaid
flowchart LR
    T52[T52 – Fenêtre Réglages] --> T53[T53 – Anneau en direct, gardé, Rétablir]
    T53 --> T54[T54 – Clics, touches, fichier abîmé]
    T54 --> T55[T55 – Projecteur, zoom, annotations]
    T55 --> T56[T56 – Bulle caméra, dossier des vidéos]
```

## Avant de commencer

- rien

## Conception technique

> D'après « Pile retenue », « Organisation des fichiers », « Données et contrôle d'accès » et « Secrets et variables d'environnement » de `docs/technical.md` : y renvoyer plutôt que les recopier.

### Pile et services

| Élément | Choix | Pourquoi (en une phrase) |
|---|---|---|
| Pile | Fenêtre de contrôle `settings` (React + shadcn/ui : `slider`, `select`, sur `radix-ui` déjà installé), protégée de la capture ; le cœur Rust garde les réglages en cours dans un état partagé (`AppearanceState`) que chaque couche du calque relit quand son numéro de version change ; la page envoie « tel réglage = telle valeur », le cœur borne, applique, puis écrit `settings.json` | Le cœur reste seule source ; le calque ne relit rien à chaque image tant que rien ne change. |
| Valeurs par défaut | portées par le préréglage (`Preset::tutorial().appearance()`), dans le code | « Rétablir » et un fichier abîmé reviennent au même endroit. |
| Choix du dossier | boîte de dialogue « Choisir un dossier » de Windows (`IFileOpenDialog` avec `FOS_PICKFOLDERS`, crate `windows` déjà présent) ; essai d'écriture avant d'accepter | Aucune bibliothèque de plus (`tauri-plugin-dialog` évité). |
| Liste des caméras | Media Foundation (`MFEnumDeviceSources`, fonctionnalité ajoutée par US-013) : nom et identifiant ; la bulle retrouve la caméra choisie par son nom parmi celles que voit la WebView | La fenêtre Réglages n'a pas accès à la caméra ; le nom est commun aux deux. |
| Données | `settings.json`, champ facultatif `appearance` | — |
| Services externes | aucun | 100 % local. |

### Écrans

| Écran de la spec | Adresse | Public ou réservé | Référencement (écran public) |
|---|---|---|---|
| La fenêtre Réglages | fenêtre de contrôle `settings` (présentation : barre latérale à gauche, réglages de la rubrique à droite ; valeur de chaque curseur à sa droite en IBM Plex Mono ; palette fixe de pastilles ; ligne d'état en bas ; sans maquette) | réservé (PC du créateur) | sans objet |
| L'accès aux Réglages | « Réglages » du panneau (US-027) et du menu de secours (présentation : sans objet) | réservé | sans objet |
| Le message « réglages abîmés » | notification Windows (`Notifier`) (présentation : sans objet) | réservé | sans objet |

Maquette : aucune · Design : `docs/design.md` et « Notes de conception » de `docs/prd.md`

Motifs : navigation par barre latérale (§ 6) ; liste déroulante (position des touches, caméra) ; boutons d'option (forme de la bulle) ; notification.

### Données

#### Réglages d'apparence

**Stockée** : `settings.json`, champ facultatif `appearance` ; absent ⇒ valeurs du préréglage actif ; une valeur hors bornes ou d'un mauvais type ⇒ fichier entier ramené au « Tutoriel » et notification

| Champ | Type | Obligatoire | Contrainte |
|---|---|---|---|
| `ring` : `color`, `size`, `thickness`, `opacity` | pastille, px, px, % | oui | pastille de la palette ; 24–96 ; 2–10 ; 30–100 |
| `clicks` : `left_color`, `right_color`, `size`, `duration_ms` | pastille, pastille, px, ms | oui | palette ; palette ; 40–160 ; 200–800 |
| `keys` : `position`, `text_size`, `duration_s` | liste, px, s | oui | bas centre · bas gauche · bas droite · haut centre ; 16–48 ; 1–4 |
| `spotlight` : `radius`, `dim` | px, % | oui | 100–400 ; 30–90 |
| `zoom` : `start_factor` | nombre | oui | 1,5–4 |
| `annotations` : `color`, `thickness` | pastille, px | oui | palette ; 2–12 |
| `camera` : `device_name`, `shape` | texte, liste | non ; oui | 256 caractères au plus (absent : caméra par défaut) ; rond · carré arrondi |
| `videos_folder` | chemin | non (absent : `Vidéos\Wouzz`) | dossier existant où Wouzz a pu écrire ; 260 caractères au plus |

Les bornes exactes reprennent celles des specs des effets quand elles en fixent ; sinon celles ci-dessus, notées au journal à la réalisation.

**Contrôle d'accès vérifié** : sans objet (données sur le PC du créateur seulement) ; seules les fenêtres `settings` peuvent écrire un réglage, et chaque valeur est bornée par le cœur

### Où chaque règle est vérifiée

| Règle de la spec | Où (base / serveur ; navigateur en plus) |
|---|---|
| 🔒 Une valeur reste toujours dans ses bornes | cœur Rust (domaine `Appearance` : borne à la réception, refuse à la lecture du fichier) ; la page ne propose que des valeurs bornées |
| Appliqué aussitôt | cœur Rust (`AppearanceState`, version incrémentée, relue par chaque couche) |
| Gardé après fermeture | cœur Rust (`settings.json`, écriture sûre existante) |
| Fichier abîmé ⇒ « Tutoriel » + notification | cœur Rust (lecture au lancement, `Notifier`) |
| « Rétablir » par rubrique | cœur Rust (valeurs du préréglage pour cette rubrique seulement) |
| Pas pendant un enregistrement | cœur Rust (état de `RecordingService` vérifié à l'ouverture) |
| Dossier inscriptible | cœur Rust (essai d'écriture d'un fichier temporaire, effacé) |

### Sécurité

- **Secrets** : aucun
- **Formulaires** : aucune saisie libre ; chaque commande accepte un réglage d'une énumération fermée et une valeur bornée par le cœur ; le chemin du dossier vient de la boîte de dialogue de Windows ouverte par le cœur, jamais de la page
- **Checklist** : S5 (liste blanche des réglages, bornes, chemin jamais reçu d'une page) ; S8 (aucune nouvelle bibliothèque : `slider` et `select` de shadcn sur `radix-ui` déjà présent) ; S11 (messages sans chemin technique ni code d'erreur)

### Arbitrages

- **Ce que ce changement peut casser** : chaque couche du calque (taille et couleur lues dans `AppearanceState` au lieu de constantes) ; la lecture de `settings.json` (un champ de plus ; un fichier abîmé est désormais signalé) ; le dossier des vidéos de US-004 et US-006 (configurable). Les tests des couches, de `video_naming`, `video_rename` et des réglages restent verts.
- **Autre façon envisagée** : une page de réglages qui défile, sans barre latérale ; écartée aux notes de conception du PRD (huit rubriques).

### Fichiers

Organisation générale : voir « Organisation des fichiers » dans `docs/technical.md`.

| Fichier | À créer / à modifier | Rôle |
|---|---|---|
| `src-tauri/src/features/settings/domain/appearance.rs` | à créer | réglages, bornes, palette, valeurs du préréglage, « Rétablir » par rubrique |
| `src-tauri/src/features/settings/infrastructure/settings_window.rs` | à créer | fenêtre `settings`, commandes, refus pendant un enregistrement |
| `src-tauri/src/features/settings/infrastructure/folder_picker.rs` | à créer | boîte « Choisir un dossier », essai d'écriture |
| `src-tauri/src/features/settings/mod.rs` | à modifier | champ `appearance`, `AppearanceState`, fichier abîmé signalé |
| `src-tauri/src/features/settings/domain/presets.rs` | à modifier | apparence du « Tutoriel » |
| `src-tauri/src/features/overlay/domain/ring.rs`, `src-tauri/src/features/overlay/infrastructure/ring_bitmap.rs` | à modifier | anneau d'après les réglages |
| `src-tauri/src/features/overlay/domain/click_wave.rs`, `src-tauri/src/features/overlay/domain/keys_banner.rs` | à modifier | ondes et bandeau des touches d'après les réglages |
| `src-tauri/src/features/overlay/domain/spotlight.rs`, `src-tauri/src/features/zoom/…`, annotations | à modifier | projecteur, zoom, annotations d'après les réglages |
| `src-tauri/src/features/camera/infrastructure/bubble_window.rs` | à modifier | caméra choisie, forme |
| `src-tauri/src/features/recording/infrastructure/video_folder.rs` | à modifier | dossier des vidéos réglable |
| `src-tauri/src/features/tray/panel_state.rs`, `src-tauri/src/features/tray/menu_items.rs` | à modifier | « Réglages » dans le panneau et le menu de secours |
| `src/app/settings/settings.tsx`, `src/main.tsx`, `src-tauri/capabilities/default.json`, `src-tauri/src/lib.rs` | à créer / à modifier | écran `settings` |
| `src/features/settings/ui/containers/settings.tsx` | à créer | barre latérale, rubrique choisie, ligne d'état |
| `src/features/settings/ui/sections/*-section.tsx` | à créer | une section par rubrique |
| `src/features/settings/ui/composites/color-swatches.tsx`, `value-slider.tsx` | à créer | pastilles ; curseur avec sa valeur |
| `src/shared/ui/slider.tsx`, `src/shared/ui/select.tsx` | à créer (`npx shadcn add`) ; `select` déjà créé par US-029 | contrôles accessibles |
| `src/shared/lib/settings-api.ts` | à créer | lecture des réglages, envoi d'une valeur, « Rétablir » |
| `src-tauri/tests/appearance.rs` | à créer | bornes, fichier abîmé, « Rétablir » |

Classes et patrons de conception : `Appearance` (domaine, valeurs bornées, une sous-structure par rubrique) · `Setting` (énumération fermée des réglages) · `AppearanceState` (état partagé versionné) · `FolderPicker` (port ; adaptateur `IFileOpenDialog`)

### Cas limites et états à couvrir

| Cas | Ce que vit la personne | Tâche | Preuve |
|---|---|---|---|
| Curseur glissé vite (des dizaines de valeurs par seconde) | l'anneau suit sans saccade ; le fichier n'est écrit qu'une fois le geste fini | T53 | @manuel |
| Taille de l'anneau 999 écrite à la main dans le fichier | retour au « Tutoriel », notification | T54 | test « valeur hors bornes : fichier refusé » |
| Fichier tronqué (coupure de courant) | retour au « Tutoriel », notification | T54 | test « JSON illisible » |
| « Rétablir » sur Anneau | seule la rubrique Anneau change | T53 | test « Rétablir ne touche qu'une rubrique » |
| Dossier des vidéos sur une clé USB retirée ensuite | enregistrement dans `Vidéos\Wouzz` et notification | T56 | @manuel |
| Dossier en lecture seule | refusé, message, ancien dossier gardé | T56 | test « dossier non inscriptible refusé » (doublure) |
| Caméra choisie débranchée | caméra par défaut, comme le micro (US-029) | T56 | @manuel |
| Réglages ouverts, puis enregistrement lancé par Ctrl + Maj + R | la fenêtre Réglages se ferme ; les valeurs déjà réglées restent | T52 | @manuel |

## Tâches

> US terminée quand : depuis le panneau ou le menu de secours, la fenêtre Réglages règle les huit rubriques en direct ; les réglages sont gardés ; « Rétablir » ramène une rubrique au préréglage ; un fichier abîmé ramène au « Tutoriel » avec une notification.

- [x] **T52 – Ouvrir la fenêtre Réglages et parcourir ses huit rubriques** · US-016
  - Objectif : « Réglages » dans le panneau et le menu de secours ouvre une fenêtre protégée de la capture : barre latérale à huit rubriques (vides pour l'instant, sauf leur titre), ligne d'état « Wouzz est actif » ; pendant un enregistrement : « Arrêtez l'enregistrement pour régler les effets », et un enregistrement lancé la ferme
  - Dépend de : T51
  - Fichiers : à créer : `src-tauri/src/features/settings/infrastructure/settings_window.rs`, `src/app/settings/settings.tsx`, `src/features/settings/ui/containers/settings.tsx` · à modifier : `src-tauri/src/features/tray/panel_state.rs`, `src-tauri/src/features/tray/menu_items.rs`, `src-tauri/src/lib.rs`, `src-tauri/capabilities/default.json`, `src/main.tsx`
  - Vérification : US-016 critère 1 – « Réglages » du panneau puis du menu de secours : la fenêtre s'ouvre, huit rubriques, absente d'une vidéo ; pendant un enregistrement : le message
  - Tests : vitest : la barre latérale montre les huit rubriques et change de rubrique au clic et au clavier

- [x] **T53 – Régler l'anneau en direct, le retrouver à la relance, et le « Rétablir »** · US-016
  - Objectif : rubrique Anneau : pastilles de couleur, taille, épaisseur, opacité (valeur affichée à droite) ; l'anneau change aussitôt ; gardé à la relance ; « Rétablir » ramène l'anneau du « Tutoriel » sans toucher aux autres rubriques
  - Dépend de : T52
  - Fichiers : à créer : `src-tauri/src/features/settings/domain/appearance.rs`, `src/features/settings/ui/sections/ring-section.tsx`, `src/features/settings/ui/composites/color-swatches.tsx`, `src/features/settings/ui/composites/value-slider.tsx`, `src/shared/ui/slider.tsx`, `src/shared/lib/settings-api.ts`, `src-tauri/tests/appearance.rs` · à modifier : `src-tauri/src/features/settings/mod.rs`, `src-tauri/src/features/settings/domain/presets.rs`, `src-tauri/src/features/overlay/domain/ring.rs`, `src-tauri/src/features/overlay/infrastructure/ring_bitmap.rs`
  - Vérification : US-016 critère 1 – bleu, 32 px : l'anneau change aussitôt ; US-016 critère 2 – relance : toujours bleu, 32 px ; US-016 critère 4 – « Rétablir » : anneau du « Tutoriel », autres rubriques inchangées
  - Tests : intégration : « valeur bornée à la réception », « Rétablir ne touche qu'une rubrique », « réglages relus à la relance », « ancien settings.json sans apparence : valeurs du Tutoriel »
  - Attention : écrire `settings.json` à la fin d'un geste, jamais à chaque valeur du curseur

- [x] **T54 – Régler les effets de clic et l'affichage des touches, et retrouver le « Tutoriel » si le fichier est abîmé** · US-016
  - Objectif : rubriques Effets de clic (couleurs gauche et droit, taille, durée) et Affichage des touches (position, taille du texte, durée), en direct, gardées, « Rétablir » ; fichier abîmé ou valeur hors bornes au lancement : réglages du « Tutoriel » et notification
  - Dépend de : T53
  - Fichiers : à créer : `src/features/settings/ui/sections/clicks-section.tsx`, `src/features/settings/ui/sections/keys-section.tsx` · à modifier : `src-tauri/src/features/settings/domain/appearance.rs`, `src-tauri/src/features/settings/mod.rs`, `src-tauri/src/features/overlay/domain/click_wave.rs`, `src-tauri/src/features/overlay/domain/keys_banner.rs`, `src-tauri/tests/appearance.rs`
  - Vérification : US-016 critère 1 – onde verte au clic gauche, bandeau en haut au centre : aussitôt ; US-016 critère 3 – fichier rendu illisible : « Tutoriel » et notification
  - Tests : intégration : « JSON illisible : Tutoriel et signal », « valeur hors bornes : fichier refusé », « position des touches : quatre valeurs seulement »

- [x] **T55 – Régler le projecteur, le zoom et les annotations** · US-016
  - Objectif : rubriques Projecteur (rayon, assombrissement), Zoom (grossissement de départ), Annotations (couleur, épaisseur), en direct (au prochain zoom, au prochain trait), gardées, « Rétablir »
  - Dépend de : T54
  - Fichiers : à créer : `src/features/settings/ui/sections/spotlight-section.tsx`, `src/features/settings/ui/sections/zoom-section.tsx`, `src/features/settings/ui/sections/annotations-section.tsx` · à modifier : `src-tauri/src/features/settings/domain/appearance.rs`, `src-tauri/src/features/overlay/domain/spotlight.rs`, les fichiers de domaine du zoom (US-009) et des annotations (US-010)
  - Vérification : US-016 critère 1 – assombrissement 70 % : aussitôt plus sombre ; zoom de départ 3× : le prochain zoom part à 3× ; trait bleu de 8 px : le prochain trait
  - Tests : intégration : bornes de chaque réglage

- [x] **T56 – Choisir la caméra et la forme de la bulle, et le dossier des vidéos** · US-016
  - Objectif : rubrique Bulle caméra (caméra utilisée parmi celles branchées, forme rond ou carré arrondi), rubrique Enregistrement (dossier des vidéos par la boîte « Choisir un dossier » de Windows, refusé s'il n'est pas inscriptible) ; caméra ou dossier absents plus tard : défaut et notification
  - Dépend de : T55
  - Fichiers : à créer : `src-tauri/src/features/settings/infrastructure/folder_picker.rs`, `src/features/settings/ui/sections/camera-section.tsx`, `src/features/settings/ui/sections/recording-section.tsx` · à modifier : `src-tauri/src/features/settings/domain/appearance.rs`, `src-tauri/src/features/camera/infrastructure/bubble_window.rs`, `src-tauri/src/features/recording/infrastructure/video_folder.rs`
  - Vérification : US-016 critère 1 – forme carré arrondi : la bulle change ; dossier « D:\Tutoriels » : la vidéo suivante y est ; dossier en lecture seule : message, ancien dossier gardé ; US-016 critère 4 – « Rétablir » : `Vidéos\Wouzz`, bulle ronde
  - Tests : intégration (doublure de `FolderPicker`) : « dossier non inscriptible refusé », « dossier absent au démarrage : Vidéos\Wouzz » ; `video_naming` reste vert

## Choix faits par Pulse

- T56 · boîte « Choisir un dossier » de Windows par le crate `windows` · Autre possibilité : `tauri-plugin-dialog` · Raison : aucune bibliothèque de plus.
- T56 · caméra désignée par son nom, commun à Media Foundation et à la WebView de la bulle · Autre possibilité : un identifiant · Raison : la WebView et Media Foundation n'ont pas le même identifiant ; deux caméras au même nom prennent la première, noté comme limite.

## Points d'attention

| Risque | Tâche | Ce qu'on prévoit |
|---|---|---|
| L'US compte 5 tâches (au-delà des 4 visées) | toutes | huit rubriques de même forme ; découpage gardé avec l'accord de la personne |
| Régénérer l'image de l'anneau à chaque valeur du curseur | T53 | régénérée seulement quand la version change, au plus une fois par image |
| Bornes de chaque réglage non fixées par les specs des effets | T53 à T56 | bornes de ce plan, notées au journal |

## Journal

> Une ligne par événement (règles de réalisation) : tâche enregistrée, plan validé ou modifié, correction, annulation, test groupé. La remarque est obligatoire pour un mode autonome, un test reporté ou non concluant, une relecture absente ou un constat laissé sans correction.

| Date | Tâche | Commit | Remarque (écart, limite connue, idée pour plus tard) |
|---|---|---|---|
| 2026-12-07 | — | — | plan validé ; 5 tâches gardées en une US (accord de la personne) ; avertissements gardés : T52 (8 fichiers), T53 (11), T54 (7), T55 (5), T56 (6) |
| 2026-12-07 | T52 | feat(T52): ouvre la fenêtre Réglages et ses huit rubriques | mode autonome · test reporté · rythme rapide · relecture de l'US à la fin ; écarts : créés en plus `settings-sidebar.tsx`, `settings-title-bar.tsx`, `categories.ts`, `settings-api.ts`, `settings.test.tsx`, modifiés en plus `panel_toggles.rs`, `tray/mod.rs`, `recording_actions.rs`, `settings/mod.rs`, `panel.tsx`, `panel-api.ts` ; création de la fenêtre sur un fil à part, état lu sans attente (`recording_flags_now`) ; choix à confirmer : Tab parcourt les rubriques (Entrée ou Espace ouvre, flèches changent), second « Réglages » ramène la fenêtre au premier plan, fermeture à l'issue `Started` (fenêtre ouverte mais protégée pendant le compte à rebours), fenêtre toujours au-dessus et hors barre des tâches, détruite à la fermeture (petit délai d'ouverture) ; limite : rien d'essayé à l'écran ; Rust +6 tests, vitest +6, suites vertes (lib 234, vitest 93) |
| 2026-12-07 | T53 | feat(T53): règle l'anneau en direct, le garde et le rétablit | mode autonome · test reporté · rythme rapide · relecture de l'US à la fin ; écarts : domaine en deux fichiers (`appearance.rs`, `appearance_state.rs`), commandes dans `appearance_commands.rs` (async, réservées à `settings`, refusées pendant un enregistrement), `slider.tsx` écrit à la main sur `radix-ui` (aucun paquet ajouté), hook `use-appearance.ts`, modifiés en plus `startup.rs`, `overlay_window.rs`, `ring_frame.rs`, `lib.rs` ; écritures de `settings.json` sérialisées (un verrou `writing` pour tous les `save_*`, corrige l'écrasement signalé en US-029, testé) ; bornes : taille 24–96 px (56), épaisseur 2–10 px (4), opacité 30–100 % (100), couleur violet ; choix à confirmer : palette de 10 pastilles hors `docs/design.md`, liseré sombre de part et d'autre du trait, message d'échec d'écriture, valeur hors bornes du fichier ramenée à la borne (refus et notification en T54) ; limites : fermeture en plein geste (valeur appliquée non écrite), `Settings` dérive `Eq` (zoom en T55), anneau jamais vu à l'écran ; Rust +23 tests (dont 8 d'intégration), vitest +6, suites vertes (lib 247, vitest 99) |
| 2026-12-07 | T54 | feat(T54): règle les clics et les touches, et reprend le Tutoriel si le fichier est abîmé | mode autonome · test reporté · rythme rapide · relecture de l'US à la fin ; écarts : créés `effects_appearance.rs`, `effects_look.rs`, `choice-radios.tsx`, modifiés en plus `notice.rs`, `lib.rs`, `settings_store.rs`, couches du calque, `color-swatches.tsx` (`useId`), `value-slider.tsx` ; bornes (specs muettes, celles du plan) : clics 40–160 px (76), 200–800 ms (600), violet et ambre ; touches 4 positions (bas centre), texte 16–48 px (26), 1–4 s (2) ; fichier abîmé ou valeur hors bornes : fichier entier refusé, « Tutoriel », notification une fois (le « ramené à la borne » de T53 ne sert plus au chargement) ; choix à confirmer : pastille « Ambre » ajoutée (11e), durée des touches sans effet sur le texte tapé (2 s fixes), taille du texte qui agrandit tout le bandeau, position des touches en boutons radio, accueil qui réapparaît après tout fichier abîmé (comportement US-007 gardé, désormais aussi pour une valeur hors bornes), fichier abîmé non réécrit au lancement (notification à chaque lancement jusqu'au prochain enregistrement) ; limite : rien vu à l'écran ; Rust +16 tests, suites vertes (lib 258, intégration appearance 13, vitest 99) |
| 2026-12-07 | T55 | feat(T55): règle le projecteur, le zoom et les annotations | mode autonome · test reporté · rythme rapide · relecture de l'US à la fin ; écarts : créé `tools_appearance.rs`, modifiés en plus `appearance_state.rs`, `effects_appearance.rs`, `appearance_commands.rs`, `effects_look.rs`, `overlay_window.rs`, `spotlight_layer.rs`, couches et domaine des annotations, `zoom/mod.rs`, `startup.rs` ; bornes (specs muettes, celles du plan) : projecteur 100–400 px (160), 30–90 % (60) ; zoom 1,5–4 en dixièmes au pas de 0,5 (2), `Eq` gardé ; annotations 2–12 px (4), rouge (déjà dans la palette) ; choix à confirmer : grossissement de départ repris seulement quand le réglage change (la molette garde la main, US-009), liseré des traits fixe à 2 px, textes « Pris au prochain zoom… » et « S'applique au prochain trait. » ; limite : rien vu à l'écran ; Rust +15 tests, suites vertes (lib 267, intégration appearance 19, vitest 99) |
| 2026-12-07 | T56 | feat(T56): choisit la caméra, la forme de la bulle et le dossier des vidéos | mode autonome · test reporté · rythme rapide · relecture de l'US à la fin ; écarts : nom de caméra et dossier dans `Settings` (pas dans `Appearance`, lue par le calque), créés `bubble_shape.rs`, `camera_list.rs`, `camera_appearance.rs`, `video_folder_choice.rs`, `choice_commands.rs`, `folder_picker.rs` (fil à part en STA, une boîte à la fois), `tests/video_folder_choice.rs`, `camera-pane.tsx`, `recording-pane.tsx` ; modifiés en plus `session.rs`, `recording_service.rs`, `notice.rs`, `lib.rs`, capability de la bulle, `camera-api.ts`, 11 tests existants (`folder: Default::default()`) ; aucune fonctionnalité du crate `windows` ajoutée ; choix à confirmer : dossier choisi utilisé tel quel (pas de sous-dossier `Wouzz`), chemin affiché en clair dans la rubrique, libellés « Caméra par défaut de Windows », « (absente) », « Rond », « Carré arrondi » (angles à 22 %), textes des notifications, nom ou chemin trop long ignoré (défaut) sans refuser le fichier ; limites : caméra choisie ouverte après la caméra par défaut (deux ouvertures), suffixe matériel du nom retiré à la comparaison non vérifié, rien vu à l'écran ; Rust +20 tests dont 6 d'intégration, vitest +12, suites vertes (lib 287, vitest 111) |
| 2026-12-07 | US-016 | fix(US-016): corrige les constats de la relecture | mode autonome · rythme rapide ; relecture ⚠️ (6 Moyenne, 5 Basse), vérification ❓ sans ❌ ; 4 lots de correction, les 11 constats corrigés (boîte « Choisir un dossier » exclue de la capture, molette du zoom gardée, nettoyage au lancement hors du fil principal, fichier verrouillé jamais écrasé, découpages, message du cœur, caméra choisie si la caméra par défaut est occupée, écriture à la fermeture, valeur lue sous le verrou, renommage) ; choix à confirmer : après une erreur de lecture passagère, réglages non écrits pendant la session ; fiche SMOKE-TEST écrite ; suite verte (45 s) |
| 2026-12-09 | US-016 | e435355 | test groupé conforme sur l'installeur du 2026-12-09 (12:41) ; boîte « Choisir un dossier » absente de la vidéo ; 11 choix faits par Pulse gardés ; Réglages hauts de 600 px avec défilement (décision du test groupé) |
