# Plan – Wouzz – US-002 Voir chaque clic

> Produit par `/pulse:plan` le 2026-12-06 à partir de `SPEC-US-002-voir-chaque-clic.md` (même dossier, verrouillée) et de `docs/technical.md`.
> La spec dit **ce que** l'utilisateur obtient ; ce plan décide **comment** le construire (« Conception technique »), puis le découpe en tâches.
> Un plan par spec, donc par user story. Numéros de tâche uniques dans tout le projet : ce plan reprend après le plus grand `Tn` des autres plans de `aidd_docs/tasks/`.
> La tâche « Mettre en ligne la première version » figure uniquement dans le plan de la **dernière US Indispensable du parcours** (`docs/user-stories.md`).
> Statuts : `[ ]` à faire · `[~]` en cours · `[x]` terminé : c'est le tableau de suivi des tâches.
> Une tâche qui attend une décision de la personne porte la sous-ligne facultative `En pause : Q<n> (votre décision)`.
> Chaque tâche est petite (une seule chose visible à tester) et livre de la valeur (découpage vertical).

## Vue d'ensemble

- **US** : US-002 – Voir chaque clic · **Groupe** : Mettre le curseur en évidence · **Priorité** : Indispensable
- **Tâches** : 2 (T4 à T5)
- **S'appuie sur** : US-001 (T1 calque d'effets, T2 état des effets, T3 tous les écrans)
- **Statut** : validé le 2026-12-06
- **Envoi** : local
- **En parallèle avec** : aucune

## Ordre des tâches

```mermaid
flowchart LR
    T4[T4 – Onde du clic gauche] --> T5[T5 – Clic droit, double-clic, glisser]
```

## Avant de commencer

- rien

## Conception technique

> D'après « Pile retenue », « Organisation des fichiers », « Données et contrôle d'accès » et « Secrets et variables d'environnement » de `docs/technical.md` : y renvoyer plutôt que les recopier.

### Pile et services

| Élément | Choix | Pourquoi (en une phrase) |
|---|---|---|
| Pile | Cœur Rust ; écoute des clics par un hook souris bas niveau Win32 (`windows` 0.101, « Écoute souris/clavier » de « Pile retenue ») ; dessin dans le calque Direct2D de US-001 | Le hook voit chaque clic, quelle que soit l'application, sans le bloquer. |
| Données | aucune donnée gardée (chaque clic vit le temps de son effet, en mémoire) | — |
| Services externes | aucun | 100 % local. |

### Écrans

| Écran de la spec | Adresse | Public ou réservé | Référencement (écran public) |
|---|---|---|---|
| L'effet de clic | dans le calque d'effets de US-001 (présentation : sans objet) | réservé (PC du créateur) | sans objet |

Maquette : aucune · Design : `docs/design.md` (§ 9 « Effets à l'écran », § 10 : effets effacés en moins d'une seconde ; onde gauche `--violet-500`, onde droite `--ambre-500` à double cercle, liseré sombre)

### Données

#### Clic

**Stockée** : nulle part ; en mémoire le temps de l'animation (moins d'une seconde)

| Champ | Type | Obligatoire | Contrainte |
|---|---|---|---|
| type | gauche / droit | oui | la molette est ignorée |
| position | point de l'écran virtuel (tous écrans) | oui | — |
| instant | horodatage | oui | sert à l'animation |

**Contrôle d'accès vérifié** : sans objet (rien n'est gardé)

### Où chaque règle est vérifiée

| Règle de la spec | Où (base / serveur ; navigateur en plus) |
|---|---|
| Deux effets distincts, brefs, à l'endroit exact | cœur Rust (domaine de l'onde : durée, forme, couleur) |
| Les clics atteignent l'application | cœur Rust (le hook laisse toujours passer le clic et rend la main tout de suite) |
| Effets coupés : pas d'onde | cœur Rust (état des effets de US-001) |
| Clic maintenu : effet à l'appui seulement ; molette ignorée | cœur Rust (seul l'appui gauche ou droit crée une onde) |

### Sécurité

- **Secrets** : aucun
- **Formulaires** : aucun
- **Checklist** : S1, S8 (pas de nouvelle dépendance), S9 (la position des clics n'est jamais enregistrée) ; S11 (le journal ne note jamais la position des clics) ; les autres non concernés

### Arbitrages

- **Ce que ce changement peut casser** : le calque de US-001 (l'anneau doit rester fluide avec les ondes en plus ; vérifié dans la fiche de test de l'US) ; les clics de toutes les applications si le hook tarde à rendre la main (voir « Points d'attention »).
- **Autre façon envisagée** : lire l'état des boutons de la souris à chaque image ; écartée parce qu'un clic très bref entre deux images serait manqué (double-clic).

### Fichiers

Organisation générale : voir « Organisation des fichiers » dans `docs/technical.md`.

| Fichier | À créer / à modifier | Rôle |
|---|---|---|
| `src-tauri/src/features/input/mod.rs` | à créer | module d'écoute souris (et clavier, US-003) |
| `src-tauri/src/features/input/infrastructure/mouse_hook.rs` | à créer | hook souris bas niveau : transmet l'appui gauche ou droit au calque, sans attendre |
| `src-tauri/src/features/overlay/domain/click_wave.rs` | à créer | l'onde : type, durée (< 1 s), rayon et opacité selon le temps écoulé, couleur et forme |
| `src-tauri/src/features/overlay/infrastructure/overlay_window.rs` | à modifier | dessine les ondes en cours avec l'anneau |
| `src-tauri/src/lib.rs` | à modifier | démarre l'écoute souris |

Classes et patrons de conception : `ClickWave` (valeur du domaine : type, position, instant ; calcule son allure à un instant donné et dit quand elle est finie) · `MouseHook` (adaptateur Win32 ; publie des `ClickEvent` dans un canal, sans travail dans le hook) · le calque consomme le canal à chaque image.

### Cas limites et états à couvrir

| Cas | Ce que vit la personne | Tâche | Preuve |
|---|---|---|---|
| Double-clic | deux ondes ; l'application reçoit bien un double-clic | T5 | @manuel (US-002-3) |
| Clics très rapides (5 clics en une seconde) | une onde par clic, sans ralentir l'anneau | T5 | @manuel |
| Clic maintenu (glisser-déposer) | une seule onde, à l'appui ; le fichier est bien déplacé | T5 | @manuel (US-002-3) |
| Clic de la molette | aucun effet | T5 | @manuel (US-002-1) |
| Effets coupés | aucune onde | T4 | @manuel (US-002-1) |
| Clic sur le second écran, d'échelle différente | l'onde apparaît à l'endroit exact du clic | T4 | @manuel (US-002-1) |
| Clic dans une fenêtre lancée en administrateur | l'onde apparaît si Windows transmet le clic ; sinon, limite connue notée au journal | T4 | @manuel |

## Tâches

> US terminée quand : chaque clic gauche et droit du créateur est marqué par son onde, à l'endroit exact, et tous les clics (double-clic, glisser) fonctionnent comme sans Wouzz.

- [x] **T4 – Voir une onde violette à chaque clic gauche** · US-002
  - Objectif : chaque clic gauche fait apparaître une onde violette à l'endroit exact du clic, qui s'efface en moins d'une seconde ; aucune onde quand les effets sont coupés
  - Dépend de : T1, T2
  - Fichiers : à créer : `src-tauri/src/features/input/mod.rs`, `src-tauri/src/features/input/infrastructure/mouse_hook.rs`, `src-tauri/src/features/overlay/domain/click_wave.rs`, `src-tauri/src/features/overlay/infrastructure/wave_layer.rs`, `src-tauri/src/features/overlay/infrastructure/wave_canvas.rs`, `src-tauri/src/features/overlay/infrastructure/pixel_surface.rs` · à modifier : `src-tauri/src/features/overlay/infrastructure/overlay_window.rs`, `src-tauri/src/features/overlay/infrastructure/layered_window.rs`, `src-tauri/src/features/overlay/infrastructure/ring_bitmap.rs`, `src-tauri/src/features/overlay/mod.rs`, `src-tauri/src/lib.rs`
  - Vérification : US-002 critère 1 – cliquer sur la cellule C7 d'Excel : une onde violette apparaît sur C7 et disparaît en moins d'une seconde ; couper les effets : plus d'onde
  - Tests : aucun (rythme rapide : « Clic gauche sur une cellule… », « Clic sur le second écran… », « Effets coupés… » sont `@manuel`)
  - Attention : le hook doit rendre la main immédiatement (au-delà du délai de Windows, il est retiré en silence et les clics paraissent ralentis) : aucun dessin ni verrou dans le hook, seulement un envoi dans un canal

- [x] **T5 – Distinguer le clic droit, et garder double-clic et glisser intacts** · US-002
  - Objectif : le clic droit fait une onde ambre à double cercle ; un double-clic donne deux ondes et ouvre le fichier ; un glisser-déposer n'a qu'une onde, à l'appui ; la molette n'a aucun effet
  - Dépend de : T4
  - Fichiers : à modifier : `src-tauri/src/features/overlay/domain/click_wave.rs`, `src-tauri/src/features/input/infrastructure/mouse_hook.rs`, `src-tauri/src/features/overlay/infrastructure/overlay_window.rs`, `src-tauri/src/features/input/mod.rs`, `src-tauri/src/features/overlay/infrastructure/wave_canvas.rs`, `src-tauri/src/features/overlay/infrastructure/wave_layer.rs`
  - Vérification : US-002 critère 2 – clic droit sur C7 : onde ambre à double cercle et menu d'Excel ouvert ; US-002 critère 3 – double-clic sur « Budget.xlsx » : deux ondes, le classeur s'ouvre ; glisser le fichier vers « Archives » : une seule onde ; clic de molette sur un lien : aucune onde
  - Tests : aucun (rythme rapide : « Clic droit sur une cellule… », « Double-clic sur un fichier… », « Glisser-déposer d'un fichier… », « Clic de la molette… » sont `@manuel`)

## Points d'attention

| Risque | Tâche | Ce qu'on prévoit |
|---|---|---|
| Hook trop lent : Windows le retire, les clics rament | T4 | aucun travail dans le hook, envoi dans un canal ; vérifié en cliquant vite pendant 30 s |
| Fenêtres lancées en administrateur : clic peut-être invisible pour Wouzz | T4 | essayé à la main ; si l'onde manque, limite notée au journal (Wouzz n'a pas à tourner en administrateur) |

## Journal

> Une ligne par événement (règles de réalisation) : tâche enregistrée, plan validé ou modifié, correction, annulation, test groupé. La remarque est obligatoire pour un mode autonome, un test reporté ou non concluant, une relecture absente ou un constat laissé sans correction.

| Date | Tâche | Commit | Remarque (écart, limite connue, idée pour plus tard) |
|---|---|---|---|
| 2026-12-06 | — | — | plan validé (T4 garde 5 fichiers, dont 2 de branchement : avertissement accepté) |
| 2026-12-06 | T4 | feat(T4): marque chaque clic gauche d'une onde violette | mode autonome · test reporté · rythme rapide · relecture de l'US à la fin ; écart : une petite fenêtre en couches par onde active (réserve de 8), surface Direct2D extraite dans `pixel_surface.rs` et partagée avec l'anneau ; limite attendue : pas d'onde sur une fenêtre lancée en administrateur |
| 2026-12-06 | T5 | feat(T5): distingue le clic droit par une onde ambre a double cercle | mode autonome · test reporté · rythme rapide · relecture de l'US à la fin ; écart : type de bouton ajouté à `ClickEvent` ; réserve pleine : la plus ancienne onde est remplacée |
| 2026-12-07 | — | (ce commit) | test groupé concluant (fiche SMOKE-TEST de l'US, app en développement) |
