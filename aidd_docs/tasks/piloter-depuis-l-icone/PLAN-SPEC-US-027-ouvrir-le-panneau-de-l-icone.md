# Plan – Wouzz – US-027 Ouvrir le panneau de l'icône

> Produit par `/pulse:plan` le 2026-12-07 à partir de `SPEC-US-027-ouvrir-le-panneau-de-l-icone.md` (même dossier, verrouillée) et de `docs/technical.md`.
> La spec dit **ce que** l'utilisateur obtient ; ce plan décide **comment** le construire (« Conception technique »), puis le découpe en tâches.
> Un plan par spec, donc par user story. Numéros de tâche uniques dans tout le projet : ce plan reprend après le plus grand `Tn` des autres plans de `aidd_docs/tasks/`.
> La tâche « Mettre en ligne la première version » figure uniquement dans le plan de la **dernière US Indispensable du parcours** (`docs/user-stories.md`).
> Statuts : `[ ]` à faire · `[~]` en cours · `[x]` terminé : c'est le tableau de suivi des tâches.
> Une tâche qui attend une décision de la personne porte la sous-ligne facultative `En pause : Q<n> (votre décision)`.
> Chaque tâche est petite (une seule chose visible à tester) et livre de la valeur (découpage vertical).

## Vue d'ensemble

- **US** : US-027 – Ouvrir le panneau de l'icône · **Groupe** : Piloter depuis l'icône · **Priorité** : Essentiel
- **Tâches** : 3 (T45 à T47)
- **S'appuie sur** : US-004 (`RecordingService`, `ScreenWatch`, `ControlWindows` et protection de la capture), US-007 (préréglage actif), US-003 (option de frappe), US-011, US-012, US-014, US-015 (cases du menu de l'icône, reprises dans le panneau)
- **Statut** : validé le 2026-12-07
- **Envoi** : local
- **En parallèle avec** : aucune

## Ordre des tâches

```mermaid
flowchart LR
    T45[T45 – Ouvrir et fermer le panneau] --> T46[T46 – Piloter en direct]
    T46 --> T47[T47 – Cases reprises, clavier]
```

## Avant de commencer

- rien

## Conception technique

> D'après « Pile retenue », « Organisation des fichiers », « Données et contrôle d'accès » et « Secrets et variables d'environnement » de `docs/technical.md` : y renvoyer plutôt que les recopier.

### Pile et services

| Élément | Choix | Pourquoi (en une phrase) |
|---|---|---|
| Pile | Le panneau est une fenêtre de contrôle WebView (React + shadcn/ui), créée cachée au lancement puis montrée au clic, sans cadre, hors de la barre des tâches, protégée de la capture **avant** d'être montrée (`ControlWindows`, comme les autres fenêtres de contrôle) | Elle s'ouvre aussitôt, comme les panneaux de Windows 11, et n'entre jamais dans la vidéo. |
| Position | calculée par le cœur à partir du rectangle de l'icône que donne l'événement de clic de l'icône (Tauri), bornée à la zone de travail de l'écran (sans la barre des tâches) | Aucune bibliothèque de positionnement (`tauri-plugin-positioner` évité). |
| Clic gauche / clic droit | le clic gauche montre ou cache le panneau ; le menu natif ne s'ouvre plus qu'au clic droit et devient le menu de secours (« Enregistrer » ou « Arrêter », « Quitter ») | Le menu natif reste le secours fiable si la WebView ne répond pas. |
| État | le cœur reste la seule source : un instantané de l'état (préréglage, effets, enregistrement, pause, frappe, son du PC, sous-titres, bulle caméra) est envoyé au panneau à chaque changement, d'où qu'il vienne (raccourci, barre, panneau) ; le panneau envoie des actions d'une liste fermée | Panneau, raccourcis et barre d'enregistrement ne se contredisent jamais. |
| Interrupteurs | composant `switch` de shadcn/ui (sur `radix-ui` 1.8.2, déjà installé) | Aucune bibliothèque de plus. |
| Données | aucune nouvelle ; les états restent ceux de leurs US (en mémoire ou `settings.json`) | — |
| Services externes | aucun | 100 % local. |

### Écrans

| Écran de la spec | Adresse | Public ou réservé | Référencement (écran public) |
|---|---|---|---|
| Le panneau de l'icône | fenêtre de contrôle `panel` (présentation : une seule colonne, préréglage en tête, interrupteurs et cases en lignes, bouton principal « Enregistrer » ; sans maquette, d'après `docs/design.md`) | réservé (PC du créateur) | sans objet |
| Le menu de secours | menu natif de l'icône, clic droit (présentation : sans objet) | réservé | sans objet |

Maquette : aucune · Design : `docs/design.md`

Motifs : panneau ancré (comme les panneaux de Windows 11) ; boutons d'option et interrupteurs visibles d'un coup (§ 2 des motifs : 2 à 6 choix).

### Données

#### Instantané de l'état de Wouzz

**Stockée** : en mémoire, construit par le cœur à chaque changement ; aucune écriture nouvelle

| Champ | Type | Obligatoire | Contrainte |
|---|---|---|---|
| `preset` | texte | oui | nom du préréglage actif |
| `effects`, `typing`, `systemSound`, `captions`, `cameraBubble` | booléens | oui | état réel de chaque option |
| `recording` | `idle` · `countdown` · `recording` · `paused` · `stopping` | oui | état de `RecordingService` |

**Contrôle d'accès vérifié** : sans objet (données sur le PC du créateur seulement) ; seule la fenêtre `panel` peut envoyer une action

### Où chaque règle est vérifiée

| Règle de la spec | Où (base / serveur ; navigateur en plus) |
|---|---|
| Effets coupés aussitôt, vidéo comprise | cœur Rust (`EffectsState`, même chemin que le menu et le raccourci) |
| « Enregistrer » devient « Arrêter » | cœur Rust (état de l'enregistrement dans l'instantané) ; le panneau ne fait que l'afficher |
| Jamais dans la vidéo | cœur Rust (protection avant de montrer ; non protégeable ⇒ jamais montré) |
| Écran du curseur à l'ouverture | cœur Rust (`ScreenWatch::working_screen` relevé au clic sur l'icône) |
| Action reçue d'une liste fermée, de la seule fenêtre `panel` | cœur Rust (désérialisation d'une énumération, nom de la fenêtre vérifié) |

### Sécurité

- **Secrets** : aucun
- **Formulaires** : aucun ; une seule commande d'action, à valeurs d'une énumération fermée, refusée hors de la fenêtre `panel`
- **Checklist** : S5 (liste blanche des actions) ; S8 (aucune nouvelle bibliothèque : `switch` de shadcn sur `radix-ui` déjà présent) ; S11 (aucune erreur technique affichée) ; capability `panel` réduite à l'écoute des événements

### Arbitrages

- **Ce que ce changement peut casser** : le menu de l'icône (réduit au secours ; ses cases passent au panneau) et tout ce qui le met à jour (barre d'enregistrement, raccourci Ctrl + Maj + R, notifications). Les tests du menu sont adaptés ; un test prouve que chaque changement d'état, d'où qu'il vienne, produit un instantané à jour.
- **Autre façon envisagée** : garder seulement le menu natif enrichi ; écartée par la personne au PRD (panneau à la place du menu, préréglage visible en tête).

### Fichiers

Organisation générale : voir « Organisation des fichiers » dans `docs/technical.md`.

| Fichier | À créer / à modifier | Rôle |
|---|---|---|
| `src-tauri/src/features/tray/panel_window.rs` | à créer | fenêtre `panel` : création cachée, protection, position au-dessus de l'icône, fermeture (focus perdu, Échap, second clic) |
| `src-tauri/src/features/tray/panel_state.rs` | à créer | instantané de l'état ; actions (liste fermée) et leur exécution par les chemins existants |
| `src-tauri/src/features/tray/mod.rs` | à modifier | clic gauche → panneau ; clic droit → menu de secours ; instantané envoyé à chaque changement |
| `src-tauri/src/features/tray/menu_items.rs` | à modifier | menu réduit au secours : « Enregistrer » ou « Arrêter », « Quitter » |
| `src-tauri/src/features/tray/recording_actions.rs` | à modifier | après chaque action d'enregistrement, instantané envoyé au panneau |
| `src-tauri/src/lib.rs`, `src-tauri/capabilities/default.json` | à modifier | commande d'action, fenêtre `panel` |
| `src/app/panel/panel.tsx`, `src/main.tsx` | à créer / à modifier | écran `panel` |
| `src/features/panel/ui/containers/panel.tsx` | à créer | le panneau : instantané reçu, actions envoyées, Échap, clavier |
| `src/features/panel/ui/composites/panel-row.tsx` | à créer | une ligne : libellé, aide éventuelle, interrupteur ou case |
| `src/shared/ui/switch.tsx` | à créer (`npx shadcn add switch`) | interrupteur accessible |
| `src/shared/lib/panel-api.ts` | à créer | type de l'instantané, écoute, envoi des actions |
| `src/features/panel/ui/containers/panel.test.tsx` | à créer | tests vitest du panneau |

Classes et patrons de conception : `PanelSnapshot` (valeur) · `PanelAction` (énumération fermée) · `PanelWindow` (adaptateur Tauri, comme `MicWarningWindow`) · le panneau React reste un affichage de l'instantané (aucun état métier côté page)

### Cas limites et états à couvrir

| Cas | Ce que vit la personne | Tâche | Preuve |
|---|---|---|---|
| Clic sur l'icône alors que le panneau est ouvert (le panneau perd d'abord le focus) | le panneau se ferme et ne se rouvre pas aussitôt | T45 | @manuel |
| Panneau non protégeable de la capture | il ne s'ouvre pas ; le clic droit reste disponible | T45 | @manuel |
| Icône dans le menu de débordement (^) de la barre des tâches | le panneau s'ouvre au-dessus de ce menu, entièrement visible | T45 | test unitaire « position bornée à la zone de travail » · @manuel |
| Ctrl + Maj + R pendant que le panneau est ouvert | le bouton passe à « Arrêter » sans rouvrir le panneau | T46 | test « instantané envoyé à chaque changement » |
| Deux clics rapides sur « Enregistrer » | un seul enregistrement ; le panneau se ferme au premier | T46 | @manuel |
| « Quitter » pendant un enregistrement | même comportement que le menu actuel (vidéo finalisée) | T46 | @manuel |
| Écran à 150 % ou 200 % | panneau net et à la bonne place | T45 | @manuel |

## Tâches

> US terminée quand : un clic gauche sur l'icône ouvre au-dessus d'elle un panneau, préréglage actif en tête, qui pilote en direct effets, enregistrement, pause, frappe, son du PC, sous-titres et bulle caméra, se ferme d'un clic ailleurs, par Échap ou d'un second clic, et n'apparaît jamais dans la vidéo ; le clic droit garde un menu de secours.

- [x] **T45 – Ouvrir le panneau d'un clic gauche, au-dessus de l'icône, et le fermer** · US-027
  - Objectif : clic gauche sur l'icône : le panneau s'ouvre au-dessus d'elle, entièrement visible, « Tutoriel » en tête, « Quitter » en bas ; il se ferme d'un clic ailleurs, par Échap ou d'un second clic sur l'icône ; il n'apparaît jamais dans la vidéo ; clic droit : menu de secours « Enregistrer » ou « Arrêter », « Quitter »
  - Dépend de : T44 (dernière US réalisée avant celle-ci), T31, T33, T36, T37 (cases du menu à reprendre)
  - Fichiers : à créer : `src-tauri/src/features/tray/panel_window.rs`, `src/app/panel/panel.tsx`, `src/features/panel/ui/containers/panel.tsx` · à modifier : `src-tauri/src/features/tray/mod.rs`, `src-tauri/src/features/tray/menu_items.rs`, `src-tauri/src/lib.rs`, `src-tauri/capabilities/default.json`, `src/main.tsx`
  - Vérification : US-027 critère 1 – clic gauche : panneau au-dessus de l'icône, « Tutoriel » en tête ; US-027 critère 3 – clic sur le bureau, Échap, second clic : il se ferme ; clic droit : menu de secours ; US-027 critère 2 – enregistrement d'une minute panneau ouvert : la vidéo ne le montre pas
  - Tests : unitaire : « position bornée à la zone de travail » (icône au bord droit, icône dans le menu de débordement, écran à 150 %) ; tests du menu adaptés au menu de secours
  - Attention : un clic sur l'icône fait d'abord perdre le focus au panneau, qui se cache ; ignorer le clic qui suit de moins de 300 ms, sinon le panneau se rouvre aussitôt

- [x] **T46 – Couper les effets, enregistrer ou arrêter, mettre en pause et afficher la frappe depuis le panneau, en direct** · US-027
  - Objectif : l'interrupteur des effets, « Enregistrer » / « Arrêter » (écran du curseur à l'ouverture ; le panneau se ferme aussitôt), « Pause » pendant un enregistrement, « Afficher la frappe » et son avertissement ; tout changement, d'où qu'il vienne (raccourci, barre, panneau), se voit aussitôt dans le panneau
  - Dépend de : T45
  - Fichiers : à créer : `src-tauri/src/features/tray/panel_state.rs`, `src/shared/lib/panel-api.ts`, `src/shared/ui/switch.tsx`, `src/features/panel/ui/composites/panel-row.tsx` · à modifier : `src/features/panel/ui/containers/panel.tsx`, `src-tauri/src/features/tray/mod.rs`, `src-tauri/src/features/tray/recording_actions.rs`
  - Vérification : US-027 critère 1 – « Enregistrer » puis, panneau rouvert, « Arrêter » : la fenêtre de fin s'ouvre ; US-027 critère 2 – enregistrement en cours, effets coupés dans le panneau : ils disparaissent aussitôt de la vidéo, le bouton dit « Arrêter » ; US-027 critère 4 – deux écrans, curseur sur le secondaire à l'ouverture : l'écran secondaire est enregistré
  - Tests : unitaire : « action inconnue refusée », « instantané envoyé à chaque changement » (raccourci, barre, panneau) ; vitest : « Enregistrer » devient « Arrêter », « Pause » seulement pendant un enregistrement

- [x] **T47 – Retrouver « Son du PC », « Sous-titres » et « Bulle caméra » dans le panneau, et le piloter au clavier** · US-027
  - Objectif : les cases « Son du PC », « Sous-titres » et « Bulle caméra » quittent le menu pour le panneau, avec leurs règles (« au prochain enregistrement », téléchargement du modèle, messages de la caméra) ; tout le panneau se pilote au clavier (Tab, Espace, Entrée), focus visible
  - Dépend de : T46
  - Fichiers : à modifier : `src-tauri/src/features/tray/panel_state.rs`, `src-tauri/src/features/tray/mod.rs`, `src/features/panel/ui/containers/panel.tsx` · à créer : `src/features/panel/ui/containers/panel.test.tsx`
  - Vérification : US-027 critère 1 – panneau ouvert hors enregistrement : « Son du PC », « Sous-titres », « Bulle caméra », pas de « Pause » ; Tab jusqu'à « Enregistrer », Entrée : focus visible à chaque pas, l'enregistrement démarre et le panneau se ferme
  - Tests : vitest : les cases présentes et cochées selon l'instantané, ordre du focus au clavier ; scénarios `@manuel` du clavier et des cases

## Choix faits par Pulse

- T45 · position calculée par le cœur depuis le rectangle de l'icône · Autre possibilité : `tauri-plugin-positioner` (évoqué au PRD) · Raison : aucune bibliothèque de plus ; quelques lignes suffisent.

## Points d'attention

| Risque | Tâche | Ce qu'on prévoit |
|---|---|---|
| Le panneau se rouvre aussitôt après un clic sur l'icône qui l'a fermé | T45 | délai de 300 ms après la perte du focus |
| Panneau et menu de secours désaccordés | T46 | un seul instantané, construit par le cœur, envoyé à chaque changement |
| Panneau préchargé : une WebView de plus en mémoire en permanence | T45 | noté au journal ; c'est le prix d'une ouverture immédiate |

## Journal

> Une ligne par événement (règles de réalisation) : tâche enregistrée, plan validé ou modifié, correction, annulation, test groupé. La remarque est obligatoire pour un mode autonome, un test reporté ou non concluant, une relecture absente ou un constat laissé sans correction.

| Date | Tâche | Commit | Remarque (écart, limite connue, idée pour plus tard) |
|---|---|---|---|
| 2026-12-07 | — | — | plan validé ; avertissements gardés : T45 (8 fichiers), T46 (7), T47 (4) |
| 2026-12-07 | T45 | feat(T45): ouvre le panneau d'un clic gauche sur l'icône | mode autonome · test reporté · rythme rapide · relecture de l'US à la fin ; écarts : créés en plus `panel_placement.rs` (calcul testable) et `panel-api.ts` (prévu en T46), modifié `control_windows.rs` (`wait_until_ready`), `menu_items.rs` intact ; choix à confirmer : le clic droit garde tout le menu (cases et pause) jusqu'à T47, panneau centré au-dessus de l'icône ou dessous si la barre des tâches est en haut, borné à la zone de travail de l'écran de l'icône, panneau préchargé caché au lancement (une WebView de plus en mémoire, prévu), hauteur fixe 200 pt à agrandir en T46/T47 ; limites : ouverture, fermeture et focus jamais essayés à l'écran, rectangle d'une icône du menu de débordement non garanti par Tauri ; 6 tests unitaires, suites vertes (lib 188, vitest 68) |
| 2026-12-07 | T46 | feat(T46): pilote effets, enregistrement, pause et frappe depuis le panneau | mode autonome · test reporté · rythme rapide · relecture de l'US à la fin ; écarts : modifiés en plus `panel_window.rs`, `lib.rs`, `panel.test.tsx` créé dès T46 ; Switch du paquet `radix-ui` déjà installé (aucun paquet ajouté) ; choix à confirmer : « Enregistrer » prend l'écran de travail retenu à l'ouverture, second clic ignoré une fois le panneau caché, « Pause » ne ferme pas le panneau et devient « Reprendre », avertissement de la frappe toujours visible, hauteur fixe 380 pt (espace vide hors enregistrement) ; limites : `tray/mod.rs` à 332 lignes (326 avant, dépassement antérieur), instantané testé sur le chemin pur, rien d'essayé à l'écran (150 %, 200 %) ; 3 tests Rust, 4 vitest, suites vertes (lib 191, vitest 72) |
| 2026-12-07 | T47 | feat(T47): met les cases dans le panneau et réduit le clic droit au secours | mode autonome · test reporté · rythme rapide · relecture de l'US à la fin ; écarts : créé `panel_toggles.rs` (`tray/mod.rs` de 332 à 194 lignes), modifiés en plus `menu_items.rs`, `recording_actions.rs`, `panel_window.rs`, `panel-api.ts` ; choix à confirmer : hauteur fixe 520 pt estimée (non mesurée), libellés du menu de secours « Démarrer / Arrêter l'enregistrement », ordre du focus vérifié par l'ordre du DOM (`user-event` absent) ; limite : la fenêtre du modèle fait perdre le focus au panneau, qui se cache (la case suit à la réouverture) ; tests vitest +3, Rust étendus, suites vertes (lib 191, vitest 75) |
| 2026-12-07 | US-027 | fix(US-027): corrige le gel du panneau et suit la spec | examen : relecture ⛔, vérification ❓ sans ❌ ; 4 lots de correction : interblocage de la bulle caméra (cases atomiques, case grisée pendant l'ouverture, envoi de l'instantané sous verrou), contrôleur du panneau à ports remplaçables (7 tests de publication), composant découpé et ordre de la spec, menu de secours « Enregistrer » / « Arrêter », « Quitter », placement déplacé dans `tray/mod.rs`, hauteur calée sur le contenu (200 à 900 pt), infobulle et capability ; constat 13 laissé (accepté par la spec) ; risque : `emit_to` sous verrou si la fonction `tracing` de Tauri est activée ; fiche SMOKE-TEST écrite ; suite verte (43 s) |
| 2026-12-07 | US-027 | fix(US-027): ne fait plus attendre le panneau pendant un démarrage | relecture de contrôle ⚠️ : lecture sans attente de l'état d'enregistrement pour le panneau (gel possible après Ctrl + Maj + R, antérieur à T46), « Pause » après « Bulle caméra » (spec § 3), republication après panique de la bulle, commentaire de `startup.rs` ; laissé : placement dans `tray/mod.rs` (rangement) ; 6 fichiers ; suite verte (44 s) |
| 2026-12-09 | US-027 | e435355 | test groupé conforme sur l'installeur du 2026-12-09 (12:41) ; aucun gel aux étapes 5 et 6 ; menu de secours devenu « Enregistrer / Arrêter », « Réglages », « Quitter » ; effets coupés au lancement (décision du test groupé) |
