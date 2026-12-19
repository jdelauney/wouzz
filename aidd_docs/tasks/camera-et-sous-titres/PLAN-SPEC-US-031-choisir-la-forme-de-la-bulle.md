# Plan – Wouzz – US-031 Choisir la forme de la bulle caméra

> Produit par `/pulse:plan` le 2026-12-07 à partir de `SPEC-US-031-choisir-la-forme-de-la-bulle.md` (même dossier, verrouillée) et de `docs/technical.md`.
> La spec dit **ce que** l'utilisateur obtient ; ce plan décide **comment** le construire (« Conception technique »), puis le découpe en tâches.
> Un plan par spec, donc par user story. Numéros de tâche uniques dans tout le projet : ce plan reprend après le plus grand `Tn` des autres plans de `aidd_docs/tasks/`.
> La tâche « Mettre en ligne la première version » figure uniquement dans le plan de la **dernière US Indispensable du parcours** (`docs/user-stories.md`).
> Statuts : `[ ]` à faire · `[~]` en cours · `[x]` terminé : c'est le tableau de suivi des tâches.
> Une tâche qui attend une décision de la personne porte la sous-ligne facultative `En pause : Q<n> (votre décision)`.
> Chaque tâche est petite (une seule chose visible à tester) et livre de la valeur (découpage vertical).

## Vue d'ensemble

- **US** : US-031 – Choisir la forme de la bulle caméra · **Groupe** : Caméra et sous-titres · **Priorité** : Essentiel
- **Tâches** : 2 (T65 à T66)
- **S'appuie sur** : US-011 (fenêtre `camera-bubble`, région, place et taille), US-016 (rubrique « Bulle caméra », `Appearance`), US-017 (préréglages)
- **Statut** : validé le 2026-12-07
- **Envoi** : local
- **En parallèle avec** : aucune

## Ordre des tâches

```mermaid
flowchart LR
    T65[T65 – Rond, carré, rectangle] --> T66[T66 – Ombre, bulle entière]
```

## Avant de commencer

- rien

## Conception technique

> D'après « Pile retenue », « Organisation des fichiers », « Données et contrôle d'accès » et « Secrets et variables d'environnement » de `docs/technical.md` : y renvoyer plutôt que les recopier.

### Pile et services

| Élément | Choix | Pourquoi (en une phrase) |
|---|---|---|
| Pile | La fenêtre `camera-bubble` de US-011 reçoit la forme : région Win32 elliptique (rond) ou à coins arrondis (`CreateRoundRectRgn`, carré et rectangle), taille de la fenêtre selon la forme (rectangle : largeur = hauteur × 16/9) ; la page recadre l'image au centre (`object-fit: cover`) ; l'ombre est dessinée par la page (fond transparent, `box-shadow`) dans une marge ajoutée à la fenêtre et à sa région | Aucune bibliothèque de plus, et la capture enregistre la bulle telle qu'elle est affichée. |
| Données | `Appearance.camera.shape` et `Appearance.camera.shadow` (`settings.json`, US-016), donc aussi dans les préréglages (US-017) ; valeur inconnue ⇒ rond, sans ombre | Un seul endroit, lu sans confiance. |
| Services externes | aucun | 100 % local. |

### Écrans

| Écran de la spec | Adresse | Public ou réservé | Référencement (écran public) |
|---|---|---|---|
| La rubrique « Bulle caméra » | fenêtre `settings`, rubrique existante (présentation : « Forme » en trois boutons à bascule, « Ombre » en interrupteur) | réservé | sans objet |
| La bulle caméra | fenêtre `camera-bubble` (présentation : forme choisie, liseré sombre, ombre facultative) | visible dans la vidéo | sans objet |

Maquette : aucune · Design : `docs/design.md`

Motifs : groupe de choix exclusifs ; interrupteur.

### Données

#### Forme de la bulle

**Stockée** : `settings.json`, dans `Appearance.camera` : `shape` (`round`, `square`, `rectangle`) et `shadow` (booléen) ; champs facultatifs

| Champ | Type | Obligatoire | Contrainte |
|---|---|---|---|
| `shape` | énumération fermée | oui | rond par défaut |
| `shadow` | booléen | oui | faux par défaut |
| taille (US-011) | entier | oui | hauteur de 120 à 400 px ; rectangle : largeur = hauteur × 16/9 |

**Contrôle d'accès vérifié** : sans objet (PC du créateur) ; le cœur contrôle les valeurs

### Où chaque règle est vérifiée

| Règle de la spec | Où (base / serveur ; navigateur en plus) |
|---|---|
| Trois formes, 16:9, coins arrondis | cœur Rust (domaine `bubble_placement.rs` : dimensions et région) |
| Image recadrée, jamais étirée | page de la bulle (`object-fit: cover`) |
| Bulle et ombre entières à l'écran | cœur Rust (domaine : place ramenée dans l'écran, marge d'ombre comprise) |
| Gardé, porté par les préréglages | cœur Rust (`AppearanceState`) |

### Sécurité

- **Secrets** : aucun
- **Formulaires** : des valeurs d'énumération et un booléen, contrôlés par le cœur
- **Checklist** : S5 (valeurs contrôlées côté cœur)

### Arbitrages

- **Ce que ce changement peut casser** : la bulle ronde de US-011 (même rendu en rond sans ombre) ; la place ramenée à l'écran (calcul avec la largeur réelle et la marge) ; le bandeau des sous-titres de US-013, placé au-dessus de la bulle (il lit la hauteur réelle). Les tests existants de la bulle restent verts.
- **Autre façon envisagée** : l'ombre comme fenêtre à part derrière la bulle ; écartée : deux fenêtres à déplacer ensemble, avec un décalage visible pendant le glisser.

### Fichiers

Organisation générale : voir « Organisation des fichiers » dans `docs/technical.md`.

| Fichier | À créer / à modifier | Rôle |
|---|---|---|
| `src-tauri/src/features/camera/domain/bubble_placement.rs` | à modifier | `BubbleShape`, dimensions selon la forme, marge d'ombre, place ramenée dans l'écran |
| `src-tauri/src/features/camera/infrastructure/bubble_window.rs` | à modifier | région et taille selon la forme et l'ombre, changées aussitôt |
| `src/app/camera-bubble/camera-bubble.tsx` | à modifier | forme, recadrage au centre, ombre |
| `src-tauri/src/features/settings/domain/appearance.rs` | à modifier | `camera.shape`, `camera.shadow`, lecture sans confiance |
| `src/features/settings/ui/sections/camera-section.tsx` | à modifier | « Forme » et « Ombre » |
| `src-tauri/tests/bubble_shape.rs` | à créer | dimensions, place ramenée avec l'ombre, valeur inconnue |

Classes et patrons de conception : `BubbleShape` (énumération) · `BubblePlacement` (domaine existant, étendu)

### Cas limites et états à couvrir

| Cas | Ce que vit la personne | Tâche | Preuve |
|---|---|---|---|
| Rectangle de 400 px de haut sur un écran de 1366 px de large | 711 px de large, entier à l'écran | T65 | test « dimensions du rectangle » |
| Passage de rond à rectangle près du bord droit | la bulle est ramenée dans l'écran | T65 | test « place ramenée après changement de forme » |
| Webcam 4:3 dans un rectangle 16:9 | image recadrée, visage non déformé | T65 | @manuel |
| Ombre activée, bulle collée au bord | ombre entière à l'écran | T66 | test « marge d'ombre dans l'écran » |
| Valeur inconnue dans `settings.json` | rond, sans ombre | T65 | test « valeur inconnue » |
| Changement de forme pendant un enregistrement | refusé, comme tout réglage pendant un enregistrement (US-016) | T65 | test existant |

## Tâches

> US terminée quand : le créateur choisit rond, carré ou rectangle (16:9), avec ou sans ombre ; la bulle change aussitôt, à l'écran et dans la vidéo, image recadrée au centre ; bulle et ombre restent entières à l'écran ; le choix est gardé et porté par les préréglages.

- [x] **T65 – Choisir une bulle ronde, carrée ou rectangulaire** · US-031
  - Objectif : « Forme » dans Réglages > Bulle caméra ; la bulle prend la forme choisie aussitôt (carré et rectangle aux coins légèrement arrondis, rectangle en 16:9), image recadrée au centre ; place ramenée dans l'écran ; choix gardé à la relance et porté par les préréglages
  - Dépend de : T36, T56, T59
  - Fichiers : à créer : `src-tauri/tests/bubble_shape.rs` · à modifier : `src-tauri/src/features/camera/domain/bubble_placement.rs`, `src-tauri/src/features/camera/infrastructure/bubble_window.rs`, `src/app/camera-bubble/camera-bubble.tsx`, `src-tauri/src/features/settings/domain/appearance.rs`, `src/features/settings/ui/sections/camera-section.tsx`
  - Vérification : US-031 critère 1 – « Rectangle » : rectangle 16:9 aux coins arrondis, à l'écran et dans la vidéo, visage non étiré ; US-031 critère 3 – « Carré », relance : carré
  - Tests : intégration : « dimensions du rectangle », « place ramenée après changement de forme », « valeur inconnue »

- [x] **T66 – Ajouter une ombre à la bulle, toujours entière à l'écran** · US-031
  - Objectif : « Ombre » dans Réglages > Bulle caméra ; une ombre portée douce autour de la bulle, à l'écran et dans la vidéo ; bulle et ombre restent entières à l'écran, même collées au bord
  - Dépend de : T65
  - Fichiers : à modifier : `src-tauri/src/features/camera/domain/bubble_placement.rs`, `src-tauri/src/features/camera/infrastructure/bubble_window.rs`, `src/app/camera-bubble/camera-bubble.tsx`, `src/features/settings/ui/sections/camera-section.tsx`
  - Vérification : US-031 critère 1 – « Rectangle » + « Ombre » : rectangle ombré, à l'écran et dans la vidéo ; US-031 critère 2 – glissé contre le bord droit : bulle et ombre entières
  - Tests : intégration : « marge d'ombre dans l'écran »

## Choix faits par Pulse

- T66 · ombre dessinée par la page dans une marge de la fenêtre · Autre possibilité : une fenêtre d'ombre à part · Raison : la bulle et son ombre bougent d'un bloc.
- T65 · pour le rectangle, la molette règle la hauteur (120 à 400 px) · Autre possibilité : régler la largeur · Raison : mêmes bornes que la bulle ronde de US-011.

## Points d'attention

| Risque | Tâche | Ce qu'on prévoit |
|---|---|---|
| La marge d'ombre prend les clics autour de la bulle | T66 | marge étroite, incluse dans la région seulement si l'ombre est active |
| Bandeau des sous-titres (US-013) mal placé avec un rectangle | T65 | il lit la hauteur réelle de la bulle ; @manuel avec une version sous-titrée |

## Journal

> Une ligne par événement (règles de réalisation) : tâche enregistrée, plan validé ou modifié, correction, annulation, test groupé. La remarque est obligatoire pour un mode autonome, un test reporté ou non concluant, une relecture absente ou un constat laissé sans correction.

| Date | Tâche | Commit | Remarque (écart, limite connue, idée pour plus tard) |
|---|---|---|---|
| 2026-12-07 | — | — | plan validé ; avertissements gardés : T65 (6 fichiers), T66 (4) |
| 2026-12-08 | T65 | feat(T65): choisit une bulle ronde, carrée ou rectangulaire | mode autonome · test reporté · rythme rapide · relecture de l'US à la fin ; écarts : identifiant du carré gardé `rounded_square` (fichiers existants), créés `bubble_region.rs` et `tests/bubble_shape.rs`, modifiés en plus `bubble_shape.rs`, `bubble_trace.rs`, `bubble_tracking.rs`, `bubble_sampler.rs`, `camera_appearance.rs`, `camera-api.ts`, `settings-api.ts` ; `camera-bubble.tsx` sans changement de fond (image déjà en `object-cover`) ; choix à confirmer : boutons radio comme les autres choix, rectangle 16:9 dont la taille est la hauteur, coins à 22 % de la hauteur, bulle ramenée dans l'écran entier (pas la zone de travail) à l'ouverture, au changement de forme et à la molette ; limites : glisser à la main non borné (critère 2, à faire avec T66), `bubble_window.rs` à 358 lignes (373 avant), rien vu à l'écran ; tests : bubble_shape 4, lib bubble 17, vitest 141, clippy sans avertissement |
| 2026-12-08 | T66 | feat(T66): ajoute une ombre à la bulle, toujours entière à l'écran | mode autonome · test reporté · rythme rapide · relecture de l'US à la fin ; écarts : créés `bubble_frame.rs` et `bubble_look.rs` (`bubble_window.rs` ramené de 358 à 290 lignes), modifiés en plus `bubble_region.rs`, `bubble_commands.rs`, `camera/mod.rs`, `camera_appearance.rs`, `setting.rs`, `appearance_commands.rs`, `settings-api.ts`, `use-appearance.ts`, `camera-pane.tsx` ; bulle hors de tout écran ramenée sur l'écran principal ; choix à confirmer : interrupteur « Ombre » (faux dans « Tutoriel »), ombre dessinée par la page dans une marge de 32 px physiques, noir à 50 %, glisser à la main ramené dans l'écran après 80 ms de pause (fil à part, pas de `WM_MOVING`) ; limites : la bulle peut dépasser un instant pendant un glisser continu, la marge d'ombre prend les clics, WebView transparente et ombre dans la vidéo non vues ; tests : bubble_shape 7, lib 313, vitest 144, clippy sans avertissement |
| 2026-12-08 | US-031 | fix(US-031): corrige les constats de la relecture | mode autonome · rythme rapide · relecture de l'US ; 7 constats corrigés (état global de la marge, échelle d'écran, marge d'ombre 21 px, composant trop long, flash au premier affichage, ligne du plan, nom du minuteur) ; fiche SMOKE-TEST écrite ; suite verte |
| 2026-12-09 | US-031 | e435355 | test groupé conforme sur l'installeur du 2026-12-09 (12:41) ; ombre et fond transparent vus dans la vidéo ; choix faits par Pulse gardés |
| 2026-12-19 | US-031 | fix: cache la barre de titre de la bulle caméra au déplacement | correction : barre de titre classique « Wouzz » repeinte sur la bulle découpée (`SetWindowRgn`) pendant un glisser ; `WM_NCACTIVATE` passé avec lParam -1 (`bubble_caption.rs`) ; essai de la personne concluant |
