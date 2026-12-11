# Plan – Wouzz – US-035 Changer la couleur des annotations depuis la barre d'enregistrement

> Produit par `/pulse:spirc` (étape plan) le 2026-12-11 à partir de `SPEC-US-035-changer-la-couleur-depuis-la-barre.md` (même dossier, verrouillée) et de `docs/technical.md`.
> Statuts : `[ ]` à faire · `[~]` en cours · `[x]` terminé : c'est le tableau de suivi des tâches.

## Vue d'ensemble

- **US** : US-035 – Changer la couleur des annotations depuis la barre d'enregistrement · **Groupe** : Montrer en direct · **Priorité** : Essentiel
- **Tâches** : 2 (T81 à T82)
- **S'appuie sur** : US-010, US-016, US-004 (barre)
- **Statut** : validé le 2026-12-11 (validation déléguée : objectif du créateur « sans me poser de questions »)
- **Envoi** : local (aucun dépôt distant relié)
- **En parallèle avec** : aucune (série réalisée à la suite)

## Ordre des tâches

```mermaid
flowchart LR
    T81[T81 – Pastille de couleur] --> T82[T82 – Liste des couleurs]
```

## Avant de commencer

- rien

## Conception technique

### Pile et services

| Élément | Choix | Pourquoi (en une phrase) |
|---|---|---|
| Pile | Rust + Tauri 2 (cœur), React 19 + shadcn/ui (barre d'enregistrement) | déjà en place |
| Données | `settings.json`, champ existant `appearance.annotations.color` (`PaletteColor`) | même valeur que Réglages > Annotations |
| Services externes | aucun | 100 % local |

### Écrans

| Écran de la spec | Adresse | Public ou réservé | Référencement (écran public) |
|---|---|---|---|
| Barre d'enregistrement | fenêtre `recording-bar` (`recording-pill.tsx`) | réservé (fenêtre de contrôle, exclue de la capture) | sans objet |

Maquette : aucune. Motifs : choisir dans une liste (11 pastilles en grille, au clavier : flèches, Entrée, Échap).

### Données

#### Couleur des annotations

**Stockée** : `settings.json`, `appearance.annotations.color` (existant) ; mise à jour de `AppearanceState` (le calque relit le crayon au trait suivant grâce au numéro de version, `annotation_layer.rs`).

**Contrôle d'accès vérifié** : dans le cœur : lecture ouverte à `recording-bar` et `settings` ; écriture de la couleur seule ouverte à `recording-bar` (même pendant un enregistrement) et `settings` (règles existantes).

### Où chaque règle est vérifiée

| Règle de la spec | Où |
|---|---|
| La couleur vaut pour les annotations à venir | cœur : `AppearanceState` + version du crayon (existant) |
| Seule la barre peut changer la couleur pendant l'enregistrement | cœur : la nouvelle commande vérifie l'étiquette de la fenêtre appelante |
| Valeur dans la palette | cœur : `PaletteColor` (refus de toute pastille inconnue, comme `Setting::AnnotationsColor`) |

### Sécurité

- **Secrets** : aucun
- **Formulaires** : la commande refuse une fenêtre autre que `recording-bar` ou `settings`, et toute couleur hors palette.
- **Checklist** : S4 (action réservée à une fenêtre), S5 (liste blanche des couleurs). Les autres : non concernés.

### Arbitrages

- **Ce que ce changement peut casser** : la règle « aucun réglage pendant un enregistrement » de `appearance_commands.rs` (les autres réglages doivent rester refusés : test @securite) ; la barre fixe de 320 × 128 px (la liste doit tenir dans la fenêtre ou la fenêtre s'agrandir seulement le temps de la liste).
- **Autre façon envisagée** : un raccourci qui fait tourner les couleurs ; écarté : la demande veut un bouton et une liste visibles.

### Fichiers

| Fichier | À créer / à modifier | Rôle |
|---|---|---|
| `src-tauri/src/features/settings/infrastructure/appearance_commands.rs` | à modifier | lire la couleur courante et la palette ; écrire la couleur depuis la barre |
| `src-tauri/src/lib.rs` | à modifier | déclarer les commandes |
| `src/shared/lib/recording-api.ts` | à modifier | appels depuis la barre |
| `src/features/recording/ui/composites/recording-pill.tsx` | à modifier | la pastille |
| `src/features/recording/ui/composites/annotation-color-menu.tsx` | à créer | la liste des 11 couleurs |
| `src-tauri/src/features/recording/infrastructure/control_windows.rs` | à modifier si la liste ne tient pas | taille de la barre |
| `src-tauri/tests/annotation_color_bar.rs` | à créer | tests d'intégration US-035 |

### Cas limites et états à couvrir

| Cas | Ce que vit la personne | Tâche | Preuve |
|---|---|---|---|
| choix pendant la pause | la pastille et la couleur changent | T82 | @manuel |
| Échap ou clic hors de la liste | liste fermée, couleur inchangée | T82 | @manuel US-035-3 |
| autre fenêtre qui demande la couleur | refus, couleur inchangée | T82 | test « US-035-4 » @securite |
| enregistrement d'une couleur impossible (disque) | la pastille garde l'ancienne couleur | T82 | relecture |
| liste plus haute que la barre | la liste reste entière, jamais rognée | T82 | @manuel |

## Tâches

> US terminée quand : pendant un enregistrement, le créateur voit la couleur des annotations dans la barre, la change depuis la liste, et la retrouve dans les Réglages après l'arrêt.

- [x] **T81 – Voir la couleur des annotations dans la barre** · US-035
  - Objectif : pendant un enregistrement, une pastille ronde de la barre montre la couleur courante des annotations, avec son nom en infobulle.
  - Dépend de : —
  - Fichiers : à modifier : `src-tauri/src/features/settings/infrastructure/appearance_commands.rs`, `src-tauri/src/lib.rs`, `src/shared/lib/recording-api.ts`, `src/features/recording/ui/composites/recording-pill.tsx` · écart : `src/features/recording/ui/containers/recording-bar.tsx` (lit la couleur à l'ouverture), `src/features/recording/ui/containers/recording-bar.test.tsx` (mock de l'appel), `src-tauri/src/features/recording/infrastructure/control_windows.rs` (barre élargie de 320 à 360 px)
  - Vérification : US-035 critère 1 (la pastille montre Rouge au départ)
  - Tests : aucun (lecture sans règle)

- [x] **T82 – Choisir la couleur des annotations dans la liste de la barre** · US-035
  - Objectif : un clic sur la pastille ouvre les 11 couleurs ; un choix change la pastille, les annotations suivantes et Réglages > Annotations ; Échap ferme sans changer.
  - Dépend de : T81
  - Fichiers : à créer : `src/features/recording/ui/composites/annotation-color-menu.tsx`, `src-tauri/tests/annotation_color_bar.rs` · à modifier : `src-tauri/src/features/settings/infrastructure/appearance_commands.rs`, `src/features/recording/ui/composites/recording-pill.tsx`, `src-tauri/src/features/recording/infrastructure/control_windows.rs` (si la liste ne tient pas) · réel : `control_windows.rs` intact (la liste tient dans 360 × 128) ; écart : `src-tauri/src/lib.rs`, `src/shared/lib/recording-api.ts`, `src/features/recording/ui/containers/recording-bar.tsx`, `src/features/recording/ui/composites/recording-pill.test.tsx`, `src/features/recording/ui/containers/recording-bar.test.tsx`
  - Vérification : US-035 critères 1, 2, 3, 4
  - Tests : « Choix du Bleu accepté pendant un enregistrement » (@US-035-1, intégration) · « Bleu choisi depuis la barre : relu dans les réglages » (@US-035-4, intégration) · « Une autre fenêtre ne peut pas changer la couleur pendant l'enregistrement » (@US-035-4, intégration, sécurité)
  - Attention : seule la couleur des annotations échappe au refus pendant l'enregistrement ; la barre fait 320 × 128 px (agrandir seulement si nécessaire, sans `SetWindowPos` depuis un autre fil quand le verrou du zoom est tenu, mémoire).

## Choix faits par Pulse

- T81 · validation de la spec et du plan prise sans vous, à la demande de l'objectif « sans me poser de questions » · Autre possibilité : s'arrêter pour votre accord · Raison : votre consigne ; tout est à revoir au test groupé
- T82 · couleur gardée dans les réglages (préréglage « (modifié) ») · Autre possibilité : seulement le temps de l'enregistrement · Raison : même valeur que Réglages > Annotations, pas de second état à expliquer

## Points d'attention

| Risque | Tâche | Ce qu'on prévoit |
|---|---|---|
| ouvrir l'écriture des réglages pendant l'enregistrement | T82 | commande dédiée à la couleur seule, étiquette de fenêtre vérifiée ; test @securite |
| liste rognée par la petite fenêtre | T82 | grille compacte ; agrandir la fenêtre si besoin |

## Journal

| Date | Tâche | Commit | Remarque (écart, limite connue, idée pour plus tard) |
|---|---|---|---|
| 2026-12-11 | — | — | plan validé (validation déléguée : objectif « sans me poser de questions ») |
| 2026-12-11 | T81 | feat(T81): montre la couleur des annotations dans la barre | mode autonome · test reporté · rythme rapide · relecture de l'US à la fin · écart : `recording-bar.tsx`, `recording-bar.test.tsx`, `control_windows.rs` (barre 360 px) |
| 2026-12-11 | T82 | feat(T82): change la couleur des annotations depuis la barre | mode autonome · test reporté · rythme rapide · relecture de l'US à la fin · échec d'écriture : pastille inchangée, sans message visible (place) |
| 2026-12-11 | — | fix(US-035): allège la liste des couleurs et ferme-la au clavier | examen de l'US : constat Moyenne et 4 Basse corrigés |
| 2026-12-12 | — | — | test groupé concluant (« Tout est bon ») |
