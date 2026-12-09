# Plan – Wouzz – US-030 Choisir la forme d'une annotation

> Produit par `/pulse:plan` le 2026-12-07 à partir de `SPEC-US-030-choisir-la-forme-d-une-annotation.md` (même dossier, verrouillée) et de `docs/technical.md`.
> La spec dit **ce que** l'utilisateur obtient ; ce plan décide **comment** le construire (« Conception technique »), puis le découpe en tâches.
> Un plan par spec, donc par user story. Numéros de tâche uniques dans tout le projet : ce plan reprend après le plus grand `Tn` des autres plans de `aidd_docs/tasks/`.
> La tâche « Mettre en ligne la première version » figure uniquement dans le plan de la **dernière US Indispensable du parcours** (`docs/user-stories.md`).
> Statuts : `[ ]` à faire · `[~]` en cours · `[x]` terminé : c'est le tableau de suivi des tâches.
> Une tâche qui attend une décision de la personne porte la sous-ligne facultative `En pause : Q<n> (votre décision)`.
> Chaque tâche est petite (une seule chose visible à tester) et livre de la valeur (découpage vertical).

## Vue d'ensemble

- **US** : US-030 – Choisir la forme d'une annotation · **Groupe** : Montrer en direct · **Priorité** : Essentiel
- **Tâches** : 2 (T63 à T64)
- **S'appuie sur** : US-010 (couche « annotations », maintien, Échap, hook clavier), US-016 (rubrique « Annotations », `Appearance`), US-017 (préréglages : la forme fait partie de l'apparence), US-018 (raccourci d'annotation réglable)
- **Statut** : validé le 2026-12-07
- **Envoi** : local
- **En parallèle avec** : aucune

## Ordre des tâches

```mermaid
flowchart LR
    T63[T63 – Six formes, touches 1 à 6] --> T64[T64 – Forme dans les Réglages, gardée]
```

## Avant de commencer

- rien

## Conception technique

> D'après « Pile retenue », « Organisation des fichiers », « Données et contrôle d'accès » et « Secrets et variables d'environnement » de `docs/technical.md` : y renvoyer plutôt que les recopier.

### Pile et services

| Élément | Choix | Pourquoi (en une phrase) |
|---|---|---|
| Pile | Cœur Rust ; la couche « annotations » de US-010 dessine chaque forme par les primitives Direct2D (`DrawLine`, `DrawRectangle`, `DrawRoundedRectangle`, `DrawEllipse`, géométrie de chemin pour la pointe de flèche et le tracé libre) ; la forme en cours est redessinée à chaque mouvement pendant le glisser ; le hook clavier de US-003 retient 1 à 6 seulement pendant le maintien du raccourci | Aucune bibliothèque de plus, et le calque reste celui capturé dans la vidéo. |
| Données | la forme choisie dans `Appearance` (`settings.json`, US-016), donc aussi dans les préréglages de US-017 ; une valeur inconnue ⇒ « libre » | Un seul endroit pour la forme, quel que soit le moyen de la choisir. |
| Services externes | aucun | 100 % local. |

### Écrans

| Écran de la spec | Adresse | Public ou réservé | Référencement (écran public) |
|---|---|---|---|
| Les annotations | dans le calque d'effets (présentation : sans objet) | réservé (PC du créateur) | sans objet |
| Le choix de la forme | molette pendant le maintien (touches 1 à 6 jusqu'à T76) ; rubrique « Annotations » de la fenêtre `settings` (présentation : une liste de six formes, chacune avec son signe, dans l'ordre de la molette) | réservé | sans objet |

Maquette : aucune · Design : `docs/design.md` (§ 9 « Effets à l'écran »)

Motifs : groupe de choix exclusifs (boutons à bascule) avec signe et libellé.

### Données

#### Annotation (en mémoire)

| Champ | Type | Obligatoire | Contrainte |
|---|---|---|---|
| forme | énumération fermée | oui | `free`, `line`, `arrow`, `rectangle`, `rounded_rectangle`, `ellipse` |
| points | libre : liste de points ; autres : point d'appui et point courant | oui | une forme dont les deux points sont confondus (moins de 3 px) n'est pas gardée |
| écran, couleur, épaisseur | comme US-010 et US-016 | oui | — |

#### Forme choisie

**Stockée** : `Appearance.annotation_shape` dans `settings.json` (champ facultatif, « libre » par défaut, version de l'apparence relevée si besoin)

**Contrôle d'accès vérifié** : sans objet (PC du créateur) ; la fenêtre `settings` envoie une valeur que le cœur contrôle (énumération fermée)

### Où chaque règle est vérifiée

| Règle de la spec | Où (base / serveur ; navigateur en plus) |
|---|---|
| Six formes ; ellipse et rectangle inscrits dans la zone parcourue | cœur Rust (domaine `annotation.rs`) |
| Clic sans glisser : rien | cœur Rust (domaine : forme sous 3 px écartée) |
| 1 à 6 changent la forme sans parvenir à l'application | cœur Rust (hook clavier, seulement pendant le maintien) |
| Forme gardée à la relance, la même partout | cœur Rust (`AppearanceState`) |
| Signe de la forme sur le crayon | cœur Rust (un curseur par forme) |

### Sécurité

- **Secrets** : aucun
- **Formulaires** : une valeur d'une énumération fermée, contrôlée par le cœur
- **Checklist** : S5 (valeur contrôlée côté cœur) ; règle propre au projet : le hook clavier ne journalise jamais une touche, et ne retient 1 à 6 que pendant le maintien

### Arbitrages

- **Ce que ce changement peut casser** : le tracé libre de US-010 (devient la forme « libre », même rendu) ; le hook clavier (il retient 1 à 6 pendant le maintien ; l'affichage des touches et le masquage des mots de passe ne changent pas) ; `settings.json` et `presets.json` (un champ de plus, facultatif, lu sans confiance). Les tests existants des annotations, du masquage et de l'apparence restent verts.
- **Autre façon envisagée** : dessiner le signe de la forme dans le calque, à côté du curseur ; écartée : il bougerait en retard sur le curseur.

### Fichiers

Organisation générale : voir « Organisation des fichiers » dans `docs/technical.md`.

| Fichier | À créer / à modifier | Rôle |
|---|---|---|
| `src-tauri/src/features/overlay/domain/annotation.rs` | à modifier | `AnnotationShape`, géométrie de chaque forme (zone inscrite, pointe de flèche, rayon des coins), forme trop petite écartée |
| `src-tauri/src/features/overlay/infrastructure/annotation_layer.rs` | à modifier | dessin des six formes, forme en cours pendant le glisser, curseur crayon avec signe |
| `src-tauri/src/features/input/infrastructure/keyboard_hook.rs` | à modifier | 1 à 6 retenues pendant le maintien, forme changée |
| `src-tauri/src/features/overlay/mod.rs` | à modifier | forme active dans l'état des annotations |
| `src-tauri/src/features/settings/domain/appearance.rs` | à modifier | `annotation_shape`, lecture sans confiance |
| `src/features/settings/ui/sections/annotations-section.tsx` | à modifier | six formes au choix |
| `src-tauri/tests/annotation_shapes.rs` | à créer | géométrie, forme trop petite, valeur inconnue |

Classes et patrons de conception : `AnnotationShape` (énumération) · `Annotations` (domaine existant, étendu)

### Cas limites et états à couvrir

| Cas | Ce que vit la personne | Tâche | Preuve |
|---|---|---|---|
| Glisser de droite à gauche et de bas en haut | rectangle et ellipse corrects | T63 | test « zone inscrite dans tous les sens » |
| Clic sans glisser, ou glisser de 2 px | rien n'est dessiné | T63 | test « forme trop petite écartée » |
| Flèche très courte | la pointe reste lisible, sans dépasser le trait | T63 | test « pointe de flèche bornée » |
| 7, 8, 9 ou une lettre pressés pendant le maintien | passent à l'application, la forme ne change pas | T63 | @manuel |
| 1 pressé hors maintien | « 1 » écrit dans l'application | T63 | @manuel |
| Valeur de forme inconnue dans `settings.json` | « libre » | T64 | test « valeur inconnue » |
| Préréglage appliqué | la forme du préréglage | T64 | test « préréglage porte la forme » |

## Tâches

> US terminée quand : le créateur choisit une des six formes (molette pendant le maintien, ou Réglages > Annotations) et la dessine d'un glisser ; elle suit la souris et reste affichée, à l'écran et dans la vidéo ; la forme est gardée à la relance ; un clic sans glisser ne dessine rien.

- [x] **T63 – Dessiner les six formes, choisies par les touches 1 à 6 (remplacées par la molette en T76)** · US-030
  - Objectif : pendant le maintien du raccourci d'annotation, 1 à 6 choisissent la forme (sans parvenir à l'application) et le crayon en montre le signe ; la forme suit la souris pendant le glisser et reste au relâchement ; ellipse et rectangle inscrits dans la zone parcourue ; un clic sans glisser ne dessine rien
  - Dépend de : T29, T56, T61
  - Fichiers : à créer : `src-tauri/tests/annotation_shapes.rs` · à modifier : `src-tauri/src/features/overlay/domain/annotation.rs`, `src-tauri/src/features/overlay/infrastructure/annotation_layer.rs`, `src-tauri/src/features/input/infrastructure/keyboard_hook.rs`, `src-tauri/src/features/overlay/mod.rs`
  - Vérification : US-030 critère 1 – touche 5, glisser autour d'un tableau : rectangle arrondi qui suit la souris, gardé ; vidéo : idem ; touche 3 dans Word : aucun « 3 » écrit, flèche vers F12 ; US-030 critère 2 – touche 6, glisser en diagonale : ellipse inscrite ; US-030 critère 3 – clic sans glisser : rien
  - Tests : intégration : « zone inscrite dans tous les sens », « forme trop petite écartée », « pointe de flèche bornée »

- [x] **T64 – Choisir la forme dans les Réglages, et la retrouver à la relance** · US-030
  - Objectif : la rubrique « Annotations » propose les six formes ; la forme choisie (Réglages ou touches) est la même partout, gardée à la relance et portée par les préréglages
  - Dépend de : T63
  - Fichiers : à modifier : `src-tauri/src/features/settings/domain/appearance.rs`, `src/features/settings/ui/sections/annotations-section.tsx`, `src-tauri/src/features/overlay/mod.rs`, `src-tauri/tests/annotation_shapes.rs`
  - Vérification : US-030 critère 1 – « Flèche » choisie dans les Réglages : le glisser dessine une flèche ; touche 4 pendant le maintien : les Réglages montrent « Rectangle » ; relance : « Rectangle » gardé
  - Tests : intégration : « valeur inconnue », « préréglage porte la forme » ; vitest : la forme choisie est mise en évidence

- [x] **T72 – Effacer les annotations après un délai réglable** · US-030 (ajout du test groupé, décidé par la personne le 2026-12-09)
  - Objectif : nouveau réglage « Effacer après » dans la rubrique « Annotations » (Jamais, ou 2 à 10 s) ; chaque trait s'efface par un fondu bref une fois ce délai passé après son tracé ; Échap efface toujours tout ; « Jamais » garde le comportement actuel ; le réglage fait partie de l'apparence, donc des préréglages
  - Dépend de : T64
  - Fichiers : à modifier : `src-tauri/src/features/settings/domain/tools_appearance.rs`, `src-tauri/src/features/settings/domain/setting.rs`, `src-tauri/src/features/overlay/domain/annotation.rs`, `src-tauri/src/features/overlay/infrastructure/annotation_layer.rs`, `src/features/settings/ui/sections/annotations-section.tsx` · à créer : `src-tauri/src/features/overlay/domain/annotation_fade.rs`, `src-tauri/tests/annotation_fade.rs`
  - Vérification : délai 3 s : un trait disparaît en fondu 3 s après son tracé, un trait plus récent reste ; « Jamais » : les traits restent jusqu'à Échap ; relance : délai gardé
  - Tests : intégration : « trait effacé après le délai », « Jamais garde les traits », « valeur hors bornes ramenée »
- [x] **T76 – Choisir la forme à la molette pendant le maintien, à la place des chiffres** · US-030 (décidé par la personne le 2026-12-09 : sur son clavier, Ctrl + Maj + D + 5 ou 6 n'arrive jamais à Windows)
  - Objectif : pendant le maintien d'Annoter, un cran de molette vers l'avant passe à la forme suivante, vers l'arrière à la précédente, en boucle ; la molette ne fait pas défiler la page dessous ; le signe de la forme et les Réglages suivent. Les chiffres 1 à 6 (rangée du haut et pavé) ne choisissent plus la forme et ne sont plus retenus. Zoom en direct allumé : la molette choisit la forme tant que D est tenu, sinon elle règle le zoom
  - Dépend de : T64
  - Fichiers : à modifier : `src-tauri/src/features/input/infrastructure/mouse_hook.rs`, `src-tauri/src/features/input/infrastructure/keyboard_hook.rs`, `src-tauri/src/features/overlay/domain/shape_keys.rs`, `src-tauri/src/features/overlay/domain/annotation_shape.rs`, `src-tauri/src/features/overlay/mod.rs`, `src/features/settings/ui/sections/shortcuts-section.tsx`, tests
  - Vérification : Ctrl + Maj + D tenus, molette vers l'avant : Libre → Ligne → … → Cercle → Libre ; la page ne défile pas ; Ctrl + Maj + D + 5 tape normalement ; Réglages > Raccourcis dit « molette pendant Annoter »
  - Tests : intégration : « molette avant : forme suivante, en boucle », « molette hors maintien : rien », « chiffres plus retenus »

## Choix faits par Pulse

- T63 · signe de la forme porté par un curseur dédié (un par forme) · Autre possibilité : un signe dessiné dans le calque · Raison : il suit le curseur sans retard.
- T64 · la forme fait partie de l'apparence, donc des préréglages · Autre possibilité : un réglage à part, hors préréglages · Raison : les préréglages de US-017 gardent toute l'apparence.

## Points d'attention

| Risque | Tâche | Ce qu'on prévoit |
|---|---|---|
| Retenir une touche dans le hook bloque la frappe si le maintien est mal détecté | T63 | retenue seulement quand la couche est en mode dessin ; @manuel « 1 hors maintien » |
| Redessin à chaque mouvement trop coûteux sur un grand écran | T63 | redessin limité à l'image suivante du calque, comme US-010 |

## Journal

> Une ligne par événement (règles de réalisation) : tâche enregistrée, plan validé ou modifié, correction, annulation, test groupé. La remarque est obligatoire pour un mode autonome, un test reporté ou non concluant, une relecture absente ou un constat laissé sans correction.

| Date | Tâche | Commit | Remarque (écart, limite connue, idée pour plus tard) |
|---|---|---|---|
| 2026-12-07 | — | — | plan validé ; avertissements gardés : T63 (5 fichiers), T64 (4) |
| 2026-12-08 | T63 | feat(T63): dessine les six formes, choisies par les touches 1 à 6 | mode autonome · test reporté · rythme rapide · relecture de l'US à la fin ; écarts : créés `annotation_shape.rs`, `annotation_tests.rs` (tests sortis, `annotation.rs` était à 370 lignes), `annotation_geometry.rs`, `annotation_sign.rs` ; `AnnotationShape` déjà sérialisable pour T64 ; six curseurs crayon, `ACTIVE_PENCIL` global (un seul calque) ; choix à confirmer : chiffres de la rangée du haut seulement (pavé numérique transmis), relâchement de 1 à 6 retenu pendant le maintien, touche retenue ni publiée ni affichée, pointe de flèche max(4 × épaisseur, 14 px) bornée par le trait à 28°, rayon des coins 3 × épaisseur, forme gardée à partir de 3 px ; limites : rien vu à l'écran ; tests : 6 d'intégration, 3 unitaires, overlay 44 verts, clippy sans avertissement |
| 2026-12-08 | T64 | feat(T64): choisit la forme dans les Réglages et la garde à la relance | mode autonome · test reporté · rythme rapide · relecture de l'US à la fin ; écarts : créés `shape_link.rs` (lien calque ↔ apparence, calcul pur), `shape_keeping.rs` (écriture par `spawn_blocking`, jamais dans le hook ni sur le fil principal) ; modifiés en plus `tools_appearance.rs`, `setting.rs`, `appearance_state.rs`, `startup.rs`, `overlay_window.rs`, `settings-api.ts`, `use-appearance.ts`, `settings.test.tsx`, `tests/appearance.rs` ; choix à confirmer : libellé « Ellipse », forme choisie aux touches gardée même pendant un enregistrement, écrite une fois au relâchement du raccourci ; limites : rien vu à l'écran ; tests : annotation_shapes 10, appearance 19, lib 307, vitest 141, clippy sans avertissement |
| 2026-12-08 | US-030 | fix(US-030): corrige les constats de la relecture | mode autonome · rythme rapide · relecture de l'US ; 6 constats corrigés (raccourci d'annotation sur un chiffre, signe et chiffre dans les Réglages, « Cercle ou ellipse », retenue liée aux touches de modification, fonction trop longue, commentaire) ; fiche SMOKE-TEST écrite ; suite verte |
| 2026-12-09 | US-030 | c91c2f3 | test groupé conforme sur l'installeur du 2026-12-09 (12:41) : forme choisie à la molette pendant le maintien (T76, d0edd43 puis c91c2f3), « Effacer après » avec fondu (T72) ; fiche SMOKE-TEST réécrite pour la molette ; choix faits par Pulse gardés |
