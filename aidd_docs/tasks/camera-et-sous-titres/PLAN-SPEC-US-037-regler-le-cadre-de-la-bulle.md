# Plan – Wouzz – US-037 Régler le cadre de la bulle caméra

> Produit par `/pulse:plan` le 2026-12-18 à partir de `SPEC-US-037-regler-le-cadre-de-la-bulle.md` (même dossier, verrouillée) et de `docs/technical.md`.
> La spec dit **ce que** l'utilisateur obtient ; ce plan décide **comment** le construire (« Conception technique »), puis le découpe en tâches.
> Un plan par spec, donc par user story. Numéros de tâche uniques dans tout le projet : ce plan reprend après le plus grand `Tn` des autres plans de `aidd_docs/tasks/`.
> La tâche « Mettre en ligne la première version » figure uniquement dans le plan de la **dernière US Indispensable du parcours** (`docs/user-stories.md`).
> Statuts : `[ ]` à faire · `[~]` en cours · `[x]` terminé : c'est le tableau de suivi des tâches.
> Une tâche qui attend une décision de la personne porte la sous-ligne facultative `En pause : Q<n> (votre décision)`.
> Chaque tâche est petite (une seule chose visible à tester) et livre de la valeur (découpage vertical).

## Vue d'ensemble

- **US** : US-037 – Régler le cadre de la bulle caméra · **Groupe** : Caméra et sous-titres · **Priorité** : Essentiel
- **Tâches** : 3 (T91 à T93)
- **S'appuie sur** : US-031 (forme et ombre de la bulle, terminée), US-016 (rubrique « Bulle caméra », terminée)
- **Statut** : validé le 2026-12-18
- **Envoi** : branche principale
- **En parallèle avec** : aucune (US-038 touche les mêmes fichiers de la bulle)

## Ordre des tâches

```mermaid
flowchart LR
    T91[T91 – Format portrait] --> T92[T92 – Contour réglable] --> T93[T93 – Arrondi réglable]
```

## Avant de commencer

- rien

## Conception technique

> D'après « Pile retenue », « Organisation des fichiers » et « Données et contrôle d'accès » de `docs/technical.md` : y renvoyer plutôt que les recopier.

### Pile et services

| Élément | Choix | Pourquoi (en une phrase) |
|---|---|---|
| Pile | Rust + Tauri 2 (cœur), React + Tailwind (Réglages et page de la bulle) | Celle du projet : la bulle est une fenêtre WebView découpée par le cœur (`SetWindowRgn`), capturée dans la vidéo. |
| Données | Fichier des réglages `%APPDATA%\Wouzz\` (rubrique `camera` de l'apparence) et fichiers des préréglages | La forme et l'ombre y sont déjà ; le cadre les rejoint. |
| Services externes | aucun | 100 % local. |

### Écrans

| Écran de la spec | Adresse | Public ou réservé | Référencement (écran public) |
|---|---|---|---|
| La rubrique « Bulle caméra » | fenêtre Réglages, rubrique « Bulle caméra » | fenêtre de contrôle (protégée de la capture) | sans objet |
| La bulle caméra | fenêtre `camera-bubble` | visible dans la vidéo | sans objet |

Présentation (spec) : « reprise de US-016 et US-031 : boutons à bascule, curseurs avec leur valeur, pastilles ; sans maquette ». Motifs : boutons d'option (2 à 6 choix) pour la forme et la proportion, curseur avec valeur, pastilles de couleur.

Maquette : aucune · Design : `docs/design.md`

### Données

#### Cadre de la bulle (rubrique `camera` de l'apparence)

**Stockée** : sur l'appareil (fichier des réglages et préréglages)

| Champ | Type | Obligatoire | Contrainte |
|---|---|---|---|
| `shape` | forme | oui | `round`, `rounded_square`, `rectangle`, `portrait` (nouveau) ; valeur inconnue → rond (existant) |
| `portrait_ratio` | proportion | oui | `4:5`, `3:4`, `9:16` ; inconnue ou absente → 3:4 ; gardée quelle que soit la forme |
| `border_width` | entier (px) | oui | 0 à 12, ramené à la borne ; absent → 3 |
| `border_color` | couleur | oui | une pastille de la palette ou `graphite` ; inconnue ou absente → graphite |
| `corner_percent` | entier (%) | oui | 0 à 100, ramené à la borne ; absent → 44 |

**Contrôle d'accès vérifié** : sans objet (données sur le PC du créateur) ; chaque valeur est bornée **par le cœur** (`Setting::apply`), la page n'envoie qu'un choix ou un nombre.

### Où chaque règle est vérifiée

| Règle de la spec | Où (base / serveur ; navigateur en plus) |
|---|---|
| Contour de 0 à 12 px, arrondi de 0 à 100 %, proportion parmi trois, couleur de la palette ou graphite | cœur Rust (`Setting::apply`, bornes et listes fermées) ; les curseurs de la page le répètent |
| Valeurs de départ « Tutoriel » (graphite 3 px, 44 %, 3:4) et fichier ancien sans ces champs | cœur Rust (`CameraAppearance::tutorial()` et valeurs par défaut de la lecture du fichier) |
| Image recadrée, jamais étirée ; contour pris à l'intérieur | page de la bulle (`object-cover`, bordure intérieure) ; la découpe de la fenêtre vient du cœur |
| La bulle reste entière à l'écran, contour et ombre compris | cœur Rust (placement existant, avec la largeur du portrait) |

### Sécurité

- **Secrets** : aucun
- **Formulaires** : chaque réglage est borné ou refusé par le cœur (`SettingRefused`), comme les autres rubriques
- **Checklist** : S5 (valeurs bornées côté cœur), S11 (aucun message technique) ; S1 à S4, S6 à S10, S12, S13 non concernés

### Arbitrages

- **Ce que ce changement peut casser** : le placement, le redimensionnement, les raccourcis de coin et le plein écran de la bulle (US-011, US-032) tirent la largeur de la forme ; les préréglages déjà enregistrés. Les tests Rust existants de `bubble_placement`, `bubble_corner` et `setting` s'en assurent, plus le test groupé.
- **Autre façon envisagée** : ajouter trois formes « Portrait 4:5 / 3:4 / 9:16 » à la liste des formes ; écartée, la spec garde la proportion à part, choisie une fois et gardée.

### Fichiers

Organisation générale : voir « Organisation des fichiers » dans `docs/technical.md`.

| Fichier | À créer / à modifier | Rôle |
|---|---|---|
| `src-tauri/src/features/camera/domain/bubble_shape.rs` | à modifier | forme `Portrait`, proportion, largeur pour une hauteur, diamètre des angles selon l'arrondi |
| `src-tauri/src/features/settings/domain/camera_appearance.rs` | à modifier | champs du cadre, valeurs « Tutoriel » et lecture tolérante du fichier |
| `src-tauri/src/features/settings/domain/setting.rs` | à modifier | réglages `camera_portrait_ratio`, `camera_border_width`, `camera_border_color`, `camera_corner` |
| `src-tauri/src/features/camera/infrastructure/bubble_look.rs` | à modifier | ce que la page de la bulle reçoit : proportion, contour, arrondi |
| `src-tauri/src/features/camera/infrastructure/bubble_region.rs` | à modifier | découpe de la fenêtre selon le portrait et l'arrondi |
| `src/shared/lib/settings-api.ts` | à modifier | types et identifiants des nouveaux réglages |
| `src/shared/lib/camera-api.ts` | à modifier | `BubbleLook` et `bubbleFrame` : largeur, rayon, contour |
| `src/features/settings/ui/sections/camera-section.tsx` | à modifier | Forme (4 choix), Proportion, Contour, Couleur du contour, Arrondi |
| `src/features/settings/ui/containers/camera-pane.tsx` | à modifier | relie les nouveaux champs |
| `src/features/camera/ui/containers/camera-bubble.tsx` | à modifier | contour de l'épaisseur et de la couleur reçues |

Classes et patrons de conception : `BubbleShape` (valeur, porte la largeur et l'angle) · `PortraitRatio` (valeur, liste fermée) · `CameraAppearance` (rubrique, valeurs « Tutoriel ») · `Setting` (réglage borné, existant).

### Cas limites et états à couvrir

| Cas | Ce que vit la personne | Tâche | Preuve |
|---|---|---|---|
| Fichier de réglages ou préréglage écrit avant US-037 (champs absents) | la bulle garde l'allure actuelle : graphite 3 px, arrondi 44 %, 3:4 | T91, T92, T93 | test Rust de lecture du fichier · test groupé |
| Valeur hors borne ou inconnue (fichier modifié à la main) | ramenée à la borne ou à la valeur de départ, sans perdre les autres réglages | T91, T92, T93 | test Rust `setting` |
| Portrait 9:16 à la taille minimale (120 px de haut) | une bulle étroite (67 px), entière, image recadrée | T91 | @manuel US-037-1 |
| Bulle portrait près d'un bord, avec ombre | la bulle et son ombre restent entières à l'écran | T91 | @manuel |
| Contour à 12 px sur une petite bulle | la bulle garde sa taille, l'image rétrécit à l'intérieur | T92 | @manuel US-037-2 |
| Forme ronde | « Arrondi » grisé, la bulle reste ronde | T93 | @manuel US-037-3 |
| Plein écran (US-032) | ni contour ni arrondi : la webcam couvre l'écran comme avant | T92, T93 | @manuel |
| Bulle masquée pendant le réglage | le cadre s'applique au prochain affichage | T91 | @manuel |

## Tâches

> US terminée quand : le créateur règle le format (dont portrait), le contour et l'arrondi de sa bulle ; elle change aussitôt, à l'écran et dans la vidéo, garde ce cadre à la relance et dans les préréglages.

- [x] **T91 – Choisir le format portrait de la bulle** · US-037
  - Objectif : dans la rubrique « Bulle caméra », le créateur choisit « Portrait » et sa proportion (4:5, 3:4, 9:16) ; la bulle devient verticale aussitôt, image recadrée, à l'écran et dans la vidéo.
  - Dépend de : — (US-031 terminée)
  - Fichiers : à modifier : `src-tauri/src/features/camera/domain/bubble_shape.rs`, `src-tauri/src/features/settings/domain/camera_appearance.rs`, `src-tauri/src/features/settings/domain/setting.rs`, `src-tauri/src/features/camera/infrastructure/bubble_look.rs`, `src-tauri/src/features/camera/infrastructure/bubble_region.rs`, `src/shared/lib/settings-api.ts`, `src/shared/lib/camera-api.ts`, `src/features/settings/ui/sections/camera-section.tsx`, `src/features/settings/ui/containers/camera-pane.tsx`, `src-tauri/src/features/settings/infrastructure/appearance_commands.rs` (écart : rafraîchit la bulle quand la proportion change), `src/features/settings/ui/containers/use-appearance.ts` (écart : écrit le nouveau réglage)
  - Vérification : US-037 critère 1 – choisir Portrait 3:4, puis 4:5 et 9:16 : la bulle prend chaque proportion sans déformer le visage ; « Proportion » n'apparaît qu'en portrait · critère 4 – relancer Wouzz : le portrait reste
  - Tests : « Chaque proportion du portrait recadre l'image sans la déformer » (@manuel) ; tests Rust de la largeur du portrait, de la proportion bornée et de la lecture d'un fichier ancien
  - Attention : la largeur passe par `BubbleShape::width_for`, appelée par le placement, les coins, le plein écran et le redimensionnement : garder ces appels inchangés en donnant à la forme sa proportion. `CameraAppearance` dérive `Default` : les champs absents d'un fichier ancien doivent prendre les valeurs « Tutoriel », pas zéro.

- [x] **T92 – Régler le contour de la bulle** · US-037
  - Objectif : le créateur règle l'épaisseur du contour (0 à 12 px, « Aucun » à 0) et sa couleur (pastilles, plus Graphite) ; le liseré change aussitôt, pris à l'intérieur de la bulle, l'ombre reste sans contour.
  - Dépend de : T91
  - Fichiers : à modifier : `src-tauri/src/features/settings/domain/camera_appearance.rs`, `src-tauri/src/features/settings/domain/setting.rs`, `src-tauri/src/features/camera/infrastructure/bubble_look.rs`, `src/shared/lib/settings-api.ts`, `src/shared/lib/camera-api.ts`, `src/features/settings/ui/sections/camera-section.tsx`, `src/features/settings/ui/containers/camera-pane.tsx`, `src/features/camera/ui/containers/camera-bubble.tsx` ; écarts : à créer `src-tauri/src/features/settings/domain/border_color.rs` (couleur du contour, graphite + palette) et `src-tauri/src/features/settings/mod.rs` ; `src-tauri/src/features/settings/infrastructure/appearance_commands.rs` (pastilles du contour, rafraîchissement) ; `src-tauri/src/features/camera/infrastructure/bubble_window.rs` et `src-tauri/src/features/camera/mod.rs` (rafraîchissement léger sans redimensionner la fenêtre) ; `src/features/settings/ui/containers/settings.tsx` et `src/features/settings/ui/containers/use-appearance.ts` (transmission)
  - Vérification : US-037 critère 1 – contour blanc de 6 px sur la bulle portrait, à l'écran et dans une vidéo · critère 2 – contour à 0 sur une bulle carrée ombrée : plus de liseré, ombre visible ; contour à 12 px : la bulle garde sa hauteur
  - Tests : « Contour réglé à 0 sur une bulle ombrée », « Contour au maximum » (@manuel) ; tests Rust de l'épaisseur bornée et de la couleur refusée hors liste
  - Attention : la palette partagée (`palette.rs`) n'a pas de graphite ; il s'ajoute seulement au contour, pas aux autres rubriques.

- [x] **T93 – Régler l'arrondi des coins** · US-037
  - Objectif : le créateur règle l'arrondi de 0 % (coins droits) à 100 % (côtés courts en demi-cercle) pour le carré, le rectangle et le portrait ; grisé en rond ; « Rétablir » ramène le cadre « Tutoriel ».
  - Dépend de : T92
  - Fichiers : à modifier : `src-tauri/src/features/camera/domain/bubble_shape.rs`, `src-tauri/src/features/settings/domain/camera_appearance.rs`, `src-tauri/src/features/settings/domain/setting.rs`, `src-tauri/src/features/camera/infrastructure/bubble_look.rs`, `src-tauri/src/features/camera/infrastructure/bubble_region.rs`, `src/shared/lib/camera-api.ts`, `src/features/settings/ui/sections/camera-section.tsx` ; écarts : `src-tauri/src/features/camera/infrastructure/bubble_window.rs` et `src-tauri/src/features/camera/mod.rs` (refaire la découpe sans déplacer la fenêtre), `src-tauri/src/features/settings/infrastructure/appearance_commands.rs`, `src/shared/lib/settings-api.ts`, `src/features/settings/ui/containers/camera-pane.tsx`, `src/features/settings/ui/containers/use-appearance.ts`, `src/features/camera/ui/containers/camera-bubble.tsx` (transmission), `src/features/settings/ui/composites/value-slider.tsx` (curseur grisable)
  - Vérification : US-037 critère 3 – arrondi sur une bulle ronde : grisé, la bulle reste ronde ; 0 % puis 100 % sur un rectangle · critère 4 – « Rétablir » : bulle ronde, liseré graphite 3 px ; un préréglage enregistré garde le cadre
  - Tests : « Arrondi réglé sur une bulle ronde », « Les bornes de l'arrondi sur un rectangle », « Rétablir revient au cadre du préréglage Tutoriel », « Wouzz relancé avec un médaillon portrait » (@manuel) ; tests Rust du diamètre des angles selon l'arrondi (0, 44, 100 %) et de l'arrondi borné
  - Attention : la découpe de la fenêtre (`bubble_region.rs`) et le rayon CSS (`bubbleFrame`) doivent donner exactement la même courbe, sinon un liseré déborde ou un coin se coupe ; l'arrondi se calcule sur le plus petit côté.

## Points d'attention

| Risque | Tâche | Ce qu'on prévoit |
|---|---|---|
| Préréglages et réglages déjà enregistrés sans les nouveaux champs | T91, T92, T93 | lecture tolérante, valeurs « Tutoriel » par défaut, test Rust sur un fichier ancien |
| Découpe Win32 et rayon CSS qui divergent | T93 | une seule règle de calcul (plus petit côté × arrondi), reprise des deux côtés |
| Placement, coins et plein écran qui tirent la largeur de la forme | T91 | largeur portée par la forme, appels existants inchangés, tests de placement existants relancés |

## Journal

> Une ligne par événement (règles de réalisation) : tâche enregistrée, plan validé ou modifié, correction, annulation, test groupé. La remarque est obligatoire pour un mode autonome, un test reporté ou non concluant, une relecture absente ou un constat laissé sans correction.

| Date | Tâche | Commit | Remarque (écart, limite connue, idée pour plus tard) |
|---|---|---|---|
| 2026-12-18 | — | — | plan validé |
| 2026-12-18 | T91 | feat(T91): ajoute le format portrait de la bulle caméra | mode autonome · test reporté · rythme rapide, relecture de l'US à la fin · écart : appearance_commands.rs, use-appearance.ts |
| 2026-12-18 | T92 | feat(T92): permet de régler le contour de la bulle caméra | mode autonome · test reporté · rythme rapide, relecture de l'US à la fin · écart : border_color.rs créé, rafraîchissement léger (bubble_window.rs, camera/mod.rs), settings.tsx, use-appearance.ts, appearance_commands.rs |
| 2026-12-18 | T93 | feat(T93): permet de régler l'arrondi des coins de la bulle | mode autonome · test reporté · rythme rapide, relecture de l'US à la fin · écart : refresh_corners (bubble_window.rs, camera/mod.rs), value-slider.tsx grisable, transmission · limite : pendant un zoom en direct, la découpe suit au prochain placement |
| 2026-12-18 | — | fix(US-037): allège les fichiers de la bulle et grise le curseur inactif | relecture de l'US : 1 Moyenne et 3 Basses corrigées, 1 Basse écartée (découpe pendant un zoom en direct) ; relecture de contrôle ✅ · `revues/PLAN-SPEC-US-037-regler-le-cadre-de-la-bulle/US-2026-12-18.md` |
| 2026-12-18 | — | — | audit de sécurité de fin : 🟢 Bon, 0 bloquant(s), 0 corrigé(s) · `aidd_docs/securite/2026-12-18-US-037.md` |
| 2026-12-18 | — | — | test groupé concluant · `SMOKE-TEST-US-037-regler-le-cadre-de-la-bulle.md` |
