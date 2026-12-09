# Plan – Wouzz – US-032 Placer la bulle caméra d'un raccourci

> Produit par `/pulse:plan` le 2026-12-07 à partir de `SPEC-US-032-placer-la-bulle-d-un-raccourci.md` (même dossier, verrouillée) et de `docs/technical.md`.
> La spec dit **ce que** l'utilisateur obtient ; ce plan décide **comment** le construire (« Conception technique »), puis le découpe en tâches.
> Un plan par spec, donc par user story. Numéros de tâche uniques dans tout le projet : ce plan reprend après le plus grand `Tn` des autres plans de `aidd_docs/tasks/`.
> La tâche « Mettre en ligne la première version » figure uniquement dans le plan de la **dernière US Indispensable du parcours** (`docs/user-stories.md`).
> Statuts : `[ ]` à faire · `[~]` en cours · `[x]` terminé : c'est le tableau de suivi des tâches.
> Une tâche qui attend une décision de la personne porte la sous-ligne facultative `En pause : Q<n> (votre décision)`.
> Chaque tâche est petite (une seule chose visible à tester) et livre de la valeur (découpage vertical).

## Vue d'ensemble

- **US** : US-032 – Placer la bulle caméra d'un raccourci · **Groupe** : Caméra et sous-titres · **Priorité** : Essentiel
- **Tâches** : 2 (T67 à T68)
- **S'appuie sur** : US-011 (fenêtre `camera-bubble`, place gardée), US-031 (forme, recadrage, marge d'ombre), US-018 (`ShortcutAction`, `ShortcutMap`, fil des raccourcis, rubrique « Raccourcis »)
- **Statut** : validé le 2026-12-07
- **Envoi** : local
- **En parallèle avec** : aucune

## Ordre des tâches

```mermaid
flowchart LR
    T67[T67 – Coins par Ctrl + Alt + pavé 7, 9, 1 ou 3] --> T68[T68 – Plein écran par Ctrl + Alt + pavé 0]
```

## Avant de commencer

- rien

## Conception technique

> D'après « Pile retenue », « Organisation des fichiers », « Données et contrôle d'accès » et « Secrets et variables d'environnement » de `docs/technical.md` : y renvoyer plutôt que les recopier.

### Pile et services

| Élément | Choix | Pourquoi (en une phrase) |
|---|---|---|
| Pile | Cœur Rust ; cinq actions de plus dans `ShortcutAction` (US-018), posées par le même fil `RegisterHotKey` et listées dans la rubrique « Raccourcis » ; le domaine de placement calcule la place d'un coin (zone de travail de l'écran de la bulle, marge, ombre comprise) ; le plein écran agrandit la fenêtre `camera-bubble` à l'écran entier (région retirée, image recadrée) et garde la place d'avant en mémoire | Aucune bibliothèque de plus ; la capture enregistre la bulle telle qu'elle est affichée. |
| Données | `settings.json` : la place de la bulle (US-011) et les cinq raccourcis (`shortcuts`, US-018) ; le plein écran n'est jamais écrit | Le plein écran n'est jamais gardé à la relance. |
| Services externes | aucun | 100 % local. |

### Écrans

| Écran de la spec | Adresse | Public ou réservé | Référencement (écran public) |
|---|---|---|---|
| La bulle caméra | fenêtre `camera-bubble` (présentation : bulle ou plein écran) | visible dans la vidéo | sans objet |
| La rubrique « Raccourcis » | fenêtre `settings`, rubrique de US-018 (présentation : cinq lignes de plus) | réservé | sans objet |

Maquette : aucune · Design : `docs/design.md`

### Données

#### Raccourcis de la bulle

**Stockée** : `settings.json`, `shortcuts` (US-018) : `bubble_top_left`, `bubble_top_right`, `bubble_bottom_left`, `bubble_bottom_right`, `bubble_fullscreen`

| Champ | Type | Obligatoire | Contrainte |
|---|---|---|---|
| raccourci d'origine | `Shortcut` | oui | Ctrl + Alt + pavé 7, 9, 1, 3 et 0 |

**Contrôle d'accès vérifié** : sans objet (PC du créateur)

### Où chaque règle est vérifiée

| Règle de la spec | Où (base / serveur ; navigateur en plus) |
|---|---|
| Coin de l'écran où se trouve la bulle, marge, ombre comprise | cœur Rust (domaine `bubble_placement.rs`) |
| Plein écran ; seul un coin en ramène ; 0 sans effet en plein écran | cœur Rust (état de la bulle) |
| Bulle masquée : rien | cœur Rust (état de la bulle) |
| Plein écran jamais gardé ; Échap sans effet | cœur Rust (place écrite seulement hors plein écran ; aucun traitement d'Échap) |
| Raccourcis réglables, conflits | cœur Rust (`ShortcutMap` de US-018) |

### Sécurité

- **Secrets** : aucun
- **Formulaires** : comme US-018
- **Checklist** : S5 (actions d'une énumération fermée)

### Arbitrages

- **Ce que ce changement peut casser** : la place gardée de la bulle (US-011 : une place de coin est écrite comme une place glissée) ; la table des raccourcis (cinq actions de plus, conflits vérifiés avec les quatre existantes) ; le bandeau des sous-titres (US-013), sans bulle visible en plein écran. Les tests de US-018 et de la bulle restent verts.
- **Autre façon envisagée** : une fenêtre à part pour le plein écran ; écartée : deux flux de webcam ouverts en même temps.

### Fichiers

Organisation générale : voir « Organisation des fichiers » dans `docs/technical.md`.

| Fichier | À créer / à modifier | Rôle |
|---|---|---|
| `src-tauri/src/features/camera/domain/bubble_placement.rs` | à modifier | place d'un coin dans la zone de travail, plein écran, place d'avant |
| `src-tauri/src/features/camera/mod.rs` | à modifier | actions coin et plein écran ; rien si la bulle est masquée |
| `src-tauri/src/features/camera/infrastructure/bubble_window.rs` | à modifier | déplacement au coin, plein écran (région retirée), retour |
| `src-tauri/src/features/input/domain/shortcut.rs` | à modifier | cinq actions et leurs raccourcis d'origine |
| `src/features/settings/ui/sections/shortcuts-section.tsx` | à modifier | libellés des cinq actions |
| `src-tauri/tests/bubble_shape.rs` | à modifier | places des coins, plein écran et retour |

Classes et patrons de conception : `BubbleCorner` (énumération) · `BubblePlacement` (domaine étendu) · `ShortcutAction` (énumération étendue)

### Cas limites et états à couvrir

| Cas | Ce que vit la personne | Tâche | Preuve |
|---|---|---|---|
| Barre des tâches en bas | la bulle du coin 4 reste au-dessus de la barre | T67 | test « coin dans la zone de travail » |
| Bulle ombrée au coin | ombre entière à l'écran | T67 | test « coin avec ombre » |
| Deux écrans, bulle sur le second | coin du second écran | T67 | @manuel |
| Bulle masquée | rien | T67 | test « bulle masquée » |
| Ctrl + Alt + pavé 0 en plein écran | rien | T68 | test « plein écran : 0 sans effet » |
| Wouzz quitté en plein écran, relancé | bulle à sa place d'avant | T68 | test « plein écran jamais gardé » |
| Glisser en plein écran | rien (la fenêtre ne se déplace pas) | T68 | @manuel |

## Tâches

> US terminée quand : Ctrl + Alt + pavé 7, 9, 1 ou 3 placent la bulle dans un coin de son écran ; Ctrl + Alt + pavé 0 met la webcam en plein écran, à l'écran et dans la vidéo, et un coin la ramène ; bulle masquée, rien ; le plein écran n'est jamais gardé ; les cinq raccourcis sont réglables.

- [x] **T67 – Placer la bulle dans un coin par Ctrl + Alt + pavé 7, 9, 1 ou 3** · US-032
  - Objectif : Ctrl + Alt + pavé 7, 9, 1 ou 3 placent la bulle (7 en haut à gauche, 9 en haut à droite, 1 en bas à gauche, 3 en bas à droite, comme la disposition du pavé) sur l'écran où elle se trouve, dans la zone de travail, ombre comprise ; la place est gardée ; bulle masquée, rien ; les quatre raccourcis apparaissent dans la rubrique « Raccourcis » et sont réglables
  - Dépend de : T61, T66
  - Fichiers : à modifier : `src-tauri/src/features/camera/domain/bubble_placement.rs`, `src-tauri/src/features/camera/mod.rs`, `src-tauri/src/features/camera/infrastructure/bubble_window.rs`, `src-tauri/src/features/input/domain/shortcut.rs`, `src/features/settings/ui/sections/shortcuts-section.tsx`, `src-tauri/tests/bubble_shape.rs`
  - Vérification : US-032 critère 1 – bulle en bas à droite, Ctrl + Alt + pavé 7 : en haut à gauche ; relance : même place ; US-032 critère 3 – bulle masquée, Ctrl + Alt + pavé 9 : rien
  - Tests : intégration : « coin dans la zone de travail », « coin avec ombre », « bulle masquée »

- [x] **T68 – Mettre la webcam en plein écran par Ctrl + Alt + pavé 0** · US-032
  - Objectif : Ctrl + Alt + pavé 0 met la webcam sur tout l'écran de la bulle (image recadrée), à l'écran et dans la vidéo ; seul Ctrl + Alt + pavé 7, 9, 1 ou 3 la ramène, dans ce coin, à sa taille ; Ctrl + Alt + pavé 0 et Échap n'y font rien ; jamais gardé à la relance ; réglable dans la rubrique « Raccourcis »
  - Dépend de : T67
  - Fichiers : à modifier : `src-tauri/src/features/camera/domain/bubble_placement.rs`, `src-tauri/src/features/camera/mod.rs`, `src-tauri/src/features/camera/infrastructure/bubble_window.rs`, `src-tauri/src/features/input/domain/shortcut.rs`, `src-tauri/tests/bubble_shape.rs`
  - Vérification : US-032 critère 2 – enregistrement, Ctrl + Alt + pavé 0 : la webcam couvre l'écran, la vidéo ne montre qu'elle ; Ctrl + Alt + pavé 3 : bulle en bas à droite, à sa taille ; Wouzz relancé après un plein écran : bulle à sa place
  - Tests : intégration : « plein écran : 0 sans effet », « plein écran jamais gardé », « retour à la taille d'avant »

- [x] **T74 – Allumer ou éteindre la bulle caméra par Ctrl + Maj + C** · US-032 (ajout du test groupé, décidé par la personne le 2026-12-09)
  - Objectif : nouvelle action « Bulle caméra » (allumer ou éteindre), Ctrl + Maj + C par défaut, comme l'interrupteur du panneau ; réglable dans Réglages > Raccourcis, ajoutée à la fin de la liste des actions ; sans effet si les effets sont coupés
  - Dépend de : T68
  - Fichiers : à modifier : `src-tauri/src/features/input/domain/shortcut_action.rs`, `src-tauri/src/startup.rs`, `src-tauri/src/features/camera/mod.rs`, `src-tauri/tests/shortcuts.rs`
  - Vérification : Ctrl + Maj + C allume la bulle, la rappuyer l'éteint ; le panneau suit ; le raccourci se change dans Réglages > Raccourcis
  - Tests : intégration : « Bulle caméra » dans la liste, conflit refusé

## Choix faits par Pulse

- T67 · coins calculés dans la zone de travail (hors barre des tâches) · Autre possibilité : l'écran entier · Raison : la bulle ne passe jamais sous la barre des tâches.
- T68 · plein écran par agrandissement de la même fenêtre · Autre possibilité : une fenêtre à part · Raison : un seul flux de webcam ouvert.

## Points d'attention

| Risque | Tâche | Ce qu'on prévoit |
|---|---|---|
| Ctrl + Maj + chiffre déjà pris par une application montrée | T67 | refus et message de US-018, réglable |
| Plein écran : le créateur ne voit plus ses applications | T68 | décidé par la personne ; le retour se fait au clavier sans rien voir |

## Journal

> Une ligne par événement (règles de réalisation) : tâche enregistrée, plan validé ou modifié, correction, annulation, test groupé. La remarque est obligatoire pour un mode autonome, un test reporté ou non concluant, une relecture absente ou un constat laissé sans correction.

| Date | Tâche | Commit | Remarque (écart, limite connue, idée pour plus tard) |
|---|---|---|---|
| 2026-12-07 | — | — | plan validé ; avertissements gardés : T67 (6 fichiers), T68 (5) |
| 2026-12-08 | T67 | feat(T67): place la bulle dans un coin par Ctrl + Maj + 1 à 4 | mode autonome · test reporté · rythme rapide · relecture de l'US à la fin ; écarts : créés `shortcut_action.rs` (sorti de `shortcut.rs`), `bubble_corner.rs` (domaine), `bubble_builder.rs` (sorti de `bubble_window.rs`), `tests/bubble_corner.rs` (au lieu de `bubble_shape.rs`) ; `shortcuts-section.tsx` inchangé (lignes envoyées par le cœur) ; modifiés en plus `bubble_rules.rs`, `bubble_frame.rs`, `startup.rs`, `notice.rs`, `shortcuts-api.ts` ; quatre actions ajoutées à la fin de `ALL` (identifiants Win32 inchangés) ; pas de conflit avec les chiffres de forme d'US-030 hors maintien ; choix à confirmer : 24 px du bord (ou la marge d'ombre si plus grande), raccourci ignoré pendant l'ouverture ou la fermeture de la bulle ; limites : un raccourci personnalisé existant sur Ctrl + Maj + 1 à 4 revient à son origine, deux coins pressés presque ensemble : le dernier gagne, rien vu à l'écran ; tests : bubble_corner 5, bubble_shape 7, shortcuts 12, shortcut_conflicts 6, lib 313, vitest 144 |
| 2026-12-08 | T68 | feat(T68): met la webcam en plein écran par Ctrl + Maj + 0 | mode autonome · test reporté · rythme rapide · relecture de l'US à la fin ; écarts : créés `bubble_fullscreen.rs` (domaine) et `tests/bubble_fullscreen.rs`, modifiés en plus `notice.rs`, `bubble_look.rs` (`is_fullscreen`), `bubble_region.rs` (`clear_shape`), `bubble_frame.rs`, `camera-api.ts`, `camera-bubble.tsx` ; choix à confirmer : écran entier barre des tâches comprise, ni bordure ni coins ni ombre en plein écran, forme et ombre changées pendant le plein écran appliquées au retour dans un coin, place d'avant écrite avant d'entrer en plein écran, plein écran jamais écrit ; limites : barre des tâches peut-être par-dessus, rechargement de la page en plein écran non traité, sous-titres sur une bulle plein écran non relus, rien vu à l'écran ; tests : bubble_fullscreen 5, bubble_corner 5, bubble_shape 7, shortcuts 12, shortcut_conflicts 6, lib 313, vitest 145 |
| 2026-12-08 | US-032 | fix(US-032): corrige les constats de la relecture | mode autonome · rythme rapide · relecture de l'US ; 8 constats corrigés (règles en méthodes, sous-titres en plein écran, nom de la règle, raccourcis l'un après l'autre, plein écran oublié à l'ouverture, libellé, état du plein écran relu, commentaire) ; fiche SMOKE-TEST écrite ; suite verte |
| 2026-12-09 | US-032 | e435355 | test groupé conforme sur l'installeur du 2026-12-09 (12:41) : bulle placée par Ctrl + Alt + pavé 7, 9, 1, 3 et 0 (Verr Num allumé ou éteint), Ctrl + Maj + C (T74) ; fiche SMOKE-TEST réécrite ; choix faits par Pulse gardés |
