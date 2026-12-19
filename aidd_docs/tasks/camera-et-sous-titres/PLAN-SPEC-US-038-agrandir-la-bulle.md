# Plan – Wouzz – US-038 Agrandir la bulle caméra

> Produit par `/pulse:plan` le 2026-12-18 à partir de `SPEC-US-038-agrandir-la-bulle.md` (même dossier, verrouillée) et de `docs/technical.md`.
> La spec dit **ce que** l'utilisateur obtient ; ce plan décide **comment** le construire (« Conception technique »), puis le découpe en tâches.
> Un plan par spec, donc par user story. Numéros de tâche uniques dans tout le projet : ce plan reprend après le plus grand `Tn` des autres plans de `aidd_docs/tasks/`.
> La tâche « Mettre en ligne la première version » figure uniquement dans le plan de la **dernière US Indispensable du parcours** (`docs/user-stories.md`).
> Statuts : `[ ]` à faire · `[~]` en cours · `[x]` terminé : c'est le tableau de suivi des tâches.
> Une tâche qui attend une décision de la personne porte la sous-ligne facultative `En pause : Q<n> (votre décision)`.
> Chaque tâche est petite (une seule chose visible à tester) et livre de la valeur (découpage vertical).

## Vue d'ensemble

- **US** : US-038 – Agrandir la bulle caméra · **Groupe** : Caméra et sous-titres · **Priorité** : Essentiel
- **Tâches** : 3 (T94 à T96)
- **S'appuie sur** : US-011, US-031, US-032, US-037 (bulle, forme, raccourcis de coin, cadre : terminées), US-016 (rubrique « Bulle caméra », terminée)
- **Statut** : validé le 2026-12-18
- **Envoi** : branche principale
- **En parallèle avec** : aucune (les US restantes du parcours ne sont pas encore planifiées ; US-038 touche les fichiers de la bulle)

## Ordre des tâches

```mermaid
flowchart LR
    T94[T94 – Jusqu'à 800 px, entière à l'écran] --> T95[T95 – Jauge « Taille »] --> T96[T96 – « Coller au bord »]
```

## Avant de commencer

- rien

## Conception technique

> D'après « Pile retenue », « Organisation des fichiers » et « Données et contrôle d'accès » de `docs/technical.md` : y renvoyer plutôt que les recopier.

### Pile et services

| Élément | Choix | Pourquoi (en une phrase) |
|---|---|---|
| Pile | Rust + Tauri 2 (cœur), React + Tailwind (Réglages) | Celle du projet : la bulle est une fenêtre WebView posée et découpée par le cœur, capturée dans la vidéo. |
| Données | `settings.json` de `%APPDATA%\Wouzz\` : la taille dans la place gardée (`camera_bubble.diameter`), « Coller au bord » dans la rubrique `camera` de l'apparence (donc dans les préréglages) | La taille suit la place (hors préréglages, décidé dans la spec) ; l'option suit les autres réglages de la rubrique. |
| Services externes | aucun | 100 % local. |

### Écrans

| Écran de la spec | Adresse | Public ou réservé | Référencement (écran public) |
|---|---|---|---|
| La rubrique « Bulle caméra » | fenêtre Réglages, rubrique « Bulle caméra » | fenêtre de contrôle (protégée de la capture) | sans objet |
| La bulle caméra | fenêtre `camera-bubble` | visible dans la vidéo | sans objet |

Présentation (spec) : « reprise de US-016 et US-037 : curseur avec sa valeur, case à cocher ; sans maquette ». Motifs : curseur avec valeur (`value-slider`), case à cocher.

Maquette : aucune · Design : `docs/design.md`

### Données

#### Taille de la bulle (place gardée `camera_bubble`)

**Stockée** : sur l'appareil (`settings.json`)

| Champ | Type | Obligatoire | Contrainte |
|---|---|---|---|
| `diameter` | entier (px physiques) | oui | 120 à 800 (était 400), ramené à la borne à la lecture ; puis ramené à la plus grande taille qui tient dans l'écran de la bulle au moment de la poser |

#### « Coller au bord » (rubrique `camera` de l'apparence)

| Champ | Type | Obligatoire | Contrainte |
|---|---|---|---|
| `stick_to_edge` | vrai/faux | oui | absent ou illisible → faux (« Tutoriel ») ; porté par les préréglages |

**Contrôle d'accès vérifié** : sans objet (données sur le PC du créateur) ; la taille envoyée par la jauge est bornée **par le cœur**, la page n'envoie qu'un nombre.

### Où chaque règle est vérifiée

| Règle de la spec | Où (base / serveur ; navigateur en plus) |
|---|---|
| Taille de 120 à 800 px ; molette par crans de 20 px | cœur Rust (`bubble_placement` : bornes, `wheel_diameter`) |
| Bulle entière dans son écran, taille ramenée si l'écran est trop petit | cœur Rust (placement : taille ramenée puis `keep_inside`) |
| Jauge de 120 à 800 px par pas de 10 px, qui suit la molette | page des Réglages (curseur) ; cœur : borne la valeur reçue et prévient les Réglages après un cran de molette |
| Coins sans marge si « Coller au bord » ; bord du bas = zone de travail | cœur Rust (`BubbleCorner::place`, zone de travail existante) |
| Cocher ou décocher recolle ou décolle une bulle posée dans un coin, ne bouge pas une bulle ailleurs | cœur Rust (reconnaître la place d'un coin, avec ou sans marge) |
| Ombre coupée côté bord | cœur Rust (marge de `keep_inside` à 0 quand la bulle est collée) |
| « Tutoriel » décoché ; « Rétablir » décoche sans changer la taille | cœur Rust (`CameraAppearance::tutorial()`) ; la taille n'est pas dans l'apparence |

### Sécurité

- **Secrets** : aucun
- **Formulaires** : la taille reçue de la jauge est bornée par le cœur (120 à 800) ; « Coller au bord » est un vrai/faux, refusé sinon (`SettingRefused`)
- **Checklist** : S5 (valeurs bornées côté cœur), S11 (aucun message technique) ; S1 à S4, S6 à S10, S12, S13 non concernés

### Arbitrages

- **Ce que ce changement peut casser** : le placement, la molette, les raccourcis de coin, le plein écran et le zoom en direct de la bulle (US-011, US-032, US-031) ; les places et préréglages déjà enregistrés. Les tests Rust existants de `bubble_placement`, `bubble_corner` et `setting` s'en assurent, plus le test groupé.
- **Autre façon envisagée** : mettre la taille dans l'apparence (préréglages) ; écartée par la spec, la taille suit la place, comme aujourd'hui.

### Fichiers

Organisation générale : voir « Organisation des fichiers » dans `docs/technical.md`.

| Fichier | À créer / à modifier | Rôle |
|---|---|---|
| `src-tauri/src/features/camera/domain/bubble_placement.rs` | à modifier | borne 800 px, taille la plus grande qui tient dans une zone, `keep_inside` sans marge si collée |
| `src-tauri/src/features/camera/infrastructure/bubble_window.rs` | à modifier | molette, ouverture et nouvelle taille ramenées à l'écran ; taille réglée depuis les Réglages ; Réglages prévenus |
| `src-tauri/src/features/camera/infrastructure/bubble_frame.rs` | à modifier | `fitted` qui ramène aussi la taille |
| `src-tauri/src/features/camera/infrastructure/bubble_commands.rs` | à modifier | commandes lire / régler la taille (réservées à la fenêtre des Réglages) |
| `src-tauri/src/features/camera/domain/bubble_corner.rs` | à modifier | coin sans marge ; reconnaître une bulle posée dans un coin |
| `src-tauri/src/features/camera/infrastructure/bubble_shortcuts.rs` | à modifier | coin selon « Coller au bord » ; recoller une bulle de coin à la bascule |
| `src-tauri/src/features/settings/domain/camera_appearance.rs` | à modifier | champ `stick_to_edge`, « Tutoriel » décoché, lecture tolérante |
| `src-tauri/src/features/settings/domain/setting.rs` | à modifier | réglage `camera_stick_to_edge` |
| `src/shared/lib/camera-api.ts` | à modifier | lire / régler la taille, écouter son changement |
| `src/shared/lib/settings-api.ts` | à modifier | identifiant du réglage `camera_stick_to_edge` |
| `src/features/settings/ui/sections/camera-section.tsx` | à modifier | jauge « Taille », case « Coller au bord » |
| `src/features/settings/ui/containers/camera-pane.tsx` | à modifier | relie la taille (commande et événement) et l'option |

Classes et patrons de conception : `BubblePlace` (valeur, existante) · fonction pure de taille ramenée à une zone (`bubble_placement`) · `BubbleCorner` (valeur, gagne une marge choisie) · `CameraAppearance` (rubrique, valeurs « Tutoriel ») · `Setting` (réglage borné, existant).

### Cas limites et états à couvrir

| Cas | Ce que vit la personne | Tâche | Preuve |
|---|---|---|---|
| Place gardée avant US-038 (≤ 400 px) ou fichier modifié à la main (999 px) | la bulle s'ouvre à sa taille ; 999 devient 800 | T94 | test Rust `clamped` |
| Bulle 800 px près d'un bord | elle se décale vers l'intérieur, entière | T94 | test Rust · @manuel US-038-2 |
| Rectangle 16:9 de 800 px sur un écran 1280 px de large | taille ramenée à la plus grande qui tient | T94 | test Rust · @manuel US-038-2 |
| Changement de forme (rond → rectangle) d'une grande bulle | la bulle reste entière, taille ramenée si besoin | T94 | @manuel |
| Plein écran (US-032) | la molette et la jauge ne changent rien en plein écran ; le retour par un coin rend la taille | T94, T95 | @manuel |
| Bulle masquée | la jauge règle la taille gardée ; la bulle s'ouvre à cette taille | T95 | @manuel |
| Jauge glissée vite | la bulle suit, une seule place gardée à la fin | T95 | @manuel |
| Préréglage ou réglages sans `stick_to_edge` | décoché | T96 | test Rust de lecture |
| Bulle collée avec ombre, deux écrans côte à côte | l'ombre du côté du bord peut déborder de quelques pixels sur l'écran voisin | T96 | @manuel (limite connue) |
| Bulle glissée à la main après un coin collé | elle ne bouge plus à la bascule (plus dans un coin) | T96 | @manuel US-038-3 |

## Tâches

> US terminée quand : le créateur règle sa bulle jusqu'à 800 px à la jauge ou à la molette, elle reste entière à l'écran, et « Coller au bord » la place contre les bords des coins, à l'écran et dans la vidéo.

- [x] **T94 – Agrandir la bulle jusqu'à 800 px, entière à l'écran** · US-038
  - Objectif : à la molette, la bulle grandit jusqu'à 800 px ; près d'un bord ou sur un petit écran, elle reste entière (décalée, ou ramenée à la plus grande taille qui tient).
  - Dépend de : — (US-037 terminée)
  - Fichiers : à modifier : `src-tauri/src/features/camera/domain/bubble_placement.rs`, `src-tauri/src/features/camera/infrastructure/bubble_frame.rs`, `src-tauri/src/features/camera/infrastructure/bubble_window.rs`, `src-tauri/src/features/camera/infrastructure/bubble_commands.rs` (commentaire de borne) ; écart : `src/shared/lib/camera-api.ts` (commentaire de borne)
  - Vérification : US-038 critère 1 – molette jusqu'à 800 px, la vidéo montre la même taille · critère 2 – bulle près du bord droit agrandie au maximum : entière ; rectangle sur un écran 1280 px : taille ramenée
  - Tests : « La taille reste entre 120 et 800 px », « Bulle près du bord droit agrandie au maximum », « Rectangle trop large pour l'écran » (@manuel) ; tests Rust de la borne 800, de la taille ramenée à une zone et du décalage vers l'intérieur
  - Attention : la taille ramenée se calcule sur l'écran de la bulle (`fitted`), marge d'ombre comprise, avec la largeur de la forme (`width_for`) ; le zoom en direct et le plein écran restent inchangés (`shape_and_place` sous le verrou du zoom).

- [x] **T95 – Régler la taille par une jauge** · US-038
  - Objectif : dans la rubrique « Bulle caméra », une jauge « Taille » (120 à 800 px, pas de 10 px, valeur à droite) redimensionne la bulle autour de son centre ; un cran de molette fait bouger la jauge.
  - Dépend de : T94
  - Fichiers : à modifier : `src-tauri/src/features/camera/infrastructure/bubble_commands.rs`, `src-tauri/src/features/camera/infrastructure/bubble_window.rs`, `src/features/settings/ui/sections/camera-section.tsx`, `src/features/settings/ui/containers/camera-pane.tsx` ; écarts : `src/shared/lib/settings-api.ts` à la place de `camera-api.ts` (porte des Réglages, écritures dans l'ordre), `src/features/settings/ui/sections/camera-frame-fields.tsx` (champ « Taille »), `src-tauri/src/features/camera/mod.rs` et `src-tauri/src/lib.rs` (commandes), `src-tauri/src/features/camera/domain/bubble_placement.rs` (test de la borne)
  - Vérification : US-038 critère 1 – jauge sur 600 px pendant un enregistrement : la bulle mesure 600 px à l'écran et dans la vidéo ; deux crans de molette : la jauge suit
  - Tests : « Jauge réglée sur 600 px pendant un enregistrement », « La molette fait bouger la jauge », « Wouzz relancé avec une bulle de 600 px collée au bord » (taille) (@manuel)
  - Attention : commandes `async` (elles posent la fenêtre, voir mémoire) et réservées à la fenêtre des Réglages ; la fenêtre des Réglages doit avoir `core:event:allow-listen` pour l'événement de taille ; bulle fermée : la jauge lit et écrit la taille gardée.

- [x] **T96 – Coller la bulle au bord** · US-038
  - Objectif : la case « Coller au bord » fait placer la bulle par les raccourcis de coin contre les bords, sans marge (au-dessus de la barre des tâches, ombre coupée côté bord) ; la cocher ou la décocher recolle ou décolle aussitôt une bulle posée dans un coin ; « Tutoriel » la décoche.
  - Dépend de : T95
  - Fichiers : à modifier : `src-tauri/src/features/camera/domain/bubble_corner.rs`, `src-tauri/src/features/camera/infrastructure/bubble_shortcuts.rs`, `src-tauri/src/features/settings/domain/camera_appearance.rs`, `src-tauri/src/features/settings/domain/setting.rs`, `src/shared/lib/settings-api.ts`, `src/features/settings/ui/sections/camera-section.tsx`, `src/features/settings/ui/containers/camera-pane.tsx` ; écarts : `bubble_placement.rs` (`keep_margin`), `bubble_frame.rs`, `bubble_window.rs` et `bubble_look.rs` (marge 0 et recollage), `appearance_commands.rs` (prévenir la bulle), `use-appearance.ts` (réglage), `settings.test.tsx` (mock de T95 réparé)
  - Vérification : US-038 critère 3 – option cochée, Ctrl + Alt + pavé 9 : la bulle touche les bords du haut et de droite ; pavé 3 : au-dessus de la barre des tâches ; cocher l'option sur une bulle en coin : elle se recolle ; sur une bulle au milieu : rien ; « Rétablir » décoche, taille inchangée
  - Tests : « Raccourci de coin avec Coller au bord coché », « Collée en bas, la bulle reste au-dessus de la barre des tâches », « Cocher l'option recolle aussitôt une bulle posée dans un coin », « Cocher l'option ne déplace pas une bulle posée ailleurs », « Bulle ombrée collée au bord », « Rétablir décoche l'option sans changer la taille » (@manuel) ; tests Rust du coin sans marge, de la reconnaissance d'une bulle de coin et de la lecture d'un fichier sans le champ
  - Attention : une bulle collée ne doit pas être repoussée de la marge d'ombre par un ajustement suivant (`fitted`, `bring_back_inside`, changement de forme) : la marge de `keep_inside` vaut 0 quand l'option est cochée. Reconnaître une bulle de coin à 1 ou 2 px près (arrondis d'échelle d'écran).

## Choix faits par Pulse

- T96 · le placement dans un coin (raccourci, retour du plein écran) passe aussi par la taille ramenée à l'écran (`fit_inside`), en plus de la marge choisie · Autre possibilité : le traiter dans T94 · Raison : `bubble_corner.rs` est déjà modifié par T96 ; en T94, seul ce chemin ne ramenait pas une bulle de 800 px trop grande pour son écran

## Points d'attention

| Risque | Tâche | Ce qu'on prévoit |
|---|---|---|
| Une grande bulle déborde d'un petit écran ou d'un écran voisin | T94 | taille ramenée à l'écran de la bulle, tests Rust du calcul |
| La jauge et la molette se contredisent (deux sources de taille) | T95 | le cœur seul décide de la taille et prévient les Réglages ; la page n'envoie qu'un nombre |
| La bulle collée repoussée par un ajustement suivant | T96 | marge 0 dans `keep_inside` quand l'option est cochée |
| Ombre d'une bulle collée visible sur l'écran voisin | T96 | limite connue, notée au test groupé |

## Journal

> Une ligne par événement (règles de réalisation) : tâche enregistrée, plan validé ou modifié, correction, annulation, test groupé. La remarque est obligatoire pour un mode autonome, un test reporté ou non concluant, une relecture absente ou un constat laissé sans correction.

| Date | Tâche | Commit | Remarque (écart, limite connue, idée pour plus tard) |
|---|---|---|---|
| 2026-12-18 | — | — | plan validé |
| 2026-12-18 | T94 | feat(T94): agrandit la bulle caméra jusqu'à 800 px, entière à l'écran | mode autonome · test reporté · rythme rapide, relecture de l'US à la fin · écart : camera-api.ts (commentaire) · coin trop grand traité en T96 |
| 2026-12-18 | T95 | feat(T95): permet de régler la taille de la bulle par une jauge | mode autonome · test reporté · rythme rapide, relecture de l'US à la fin · écart : settings-api.ts au lieu de camera-api.ts, camera-frame-fields.tsx, camera/mod.rs, lib.rs, bubble_placement.rs (test) |
| 2026-12-18 | T96 | feat(T96): colle la bulle caméra au bord par une option | mode autonome · test reporté · rythme rapide, relecture de l'US à la fin · écarts : bubble_placement.rs, bubble_frame.rs, bubble_window.rs, bubble_look.rs, appearance_commands.rs, use-appearance.ts · mock de settings.test.tsx réparé (oubli de T95) · limite : bulle glissée à la main après un coin collé ne bouge plus à la bascule |
| 2026-12-18 | US-038 | fix(US-038): met à jour les tests d'intégration de la bulle (800 px, Coller au bord) | tests d'intégration restés sur 400 px et sans « Coller au bord » (oubli de T94 et T96, suite complète non lancée par tâche) |
| 2026-12-19 | US-038 | fix(US-038): garde la jauge juste et la bulle de coin au-dessus de la barre des tâches | relecture de l'US : 2 Moyenne et 3 Basse corrigés · revues/PLAN-SPEC-US-038-agrandir-la-bulle/US-2026-12-19.md |
| 2026-12-19 | US-038 | fix(US-038): enregistre la taille en attente à la fermeture et teste le retour de la jauge | relecture de contrôle validée : 3 Basse corrigés, 1 écarté |
| 2026-12-19 | — | — | audit de sécurité de fin : 🟢 Bon, 0 bloquant(s), 0 corrigé(s) · aidd_docs/securite/2026-12-19-US-038.md |
| 2026-12-19 | — | — | test groupé concluant · remarques hors critères : barre de titre de la bulle parfois visible au déplacement ; Réglages trop bas pour tout le menu de gauche |
