# Plan – Wouzz – US-017 Créer ses préréglages

> Produit par `/pulse:plan` le 2026-12-07 à partir de `SPEC-US-017-creer-ses-prereglages.md` (même dossier, verrouillée) et de `docs/technical.md`.
> La spec dit **ce que** l'utilisateur obtient ; ce plan décide **comment** le construire (« Conception technique »), puis le découpe en tâches.
> Un plan par spec, donc par user story. Numéros de tâche uniques dans tout le projet : ce plan reprend après le plus grand `Tn` des autres plans de `aidd_docs/tasks/`.
> La tâche « Mettre en ligne la première version » figure uniquement dans le plan de la **dernière US Indispensable du parcours** (`docs/user-stories.md`).
> Statuts : `[ ]` à faire · `[~]` en cours · `[x]` terminé : c'est le tableau de suivi des tâches.
> Une tâche qui attend une décision de la personne porte la sous-ligne facultative `En pause : Q<n> (votre décision)`.
> Chaque tâche est petite (une seule chose visible à tester) et livre de la valeur (découpage vertical).

## Vue d'ensemble

- **US** : US-017 – Créer ses préréglages · **Groupe** : Régler et mémoriser · **Priorité** : Essentiel
- **Tâches** : 3 (T57 à T59)
- **S'appuie sur** : US-016 (fenêtre Réglages, `Appearance`, `AppearanceState`), US-027 (panneau, instantané), US-028 (`EffectsState` et ses interrupteurs), US-014 et US-012 (son du PC, sous-titres), US-007 (`Preset`, `settings.json`)
- **Statut** : validé le 2026-12-07
- **Envoi** : local
- **En parallèle avec** : aucune

## Ordre des tâches

```mermaid
flowchart LR
    T57[T57 – Enregistrer sous un nom] --> T58[T58 – Choisir, modifié, Mettre à jour]
    T58 --> T59[T59 – Renommer, supprimer]
```

## Avant de commencer

- rien

## Conception technique

> D'après « Pile retenue », « Organisation des fichiers », « Données et contrôle d'accès » et « Secrets et variables d'environnement » de `docs/technical.md` : y renvoyer plutôt que les recopier.

### Pile et services

| Élément | Choix | Pourquoi (en une phrase) |
|---|---|---|
| Pile | Cœur Rust : un préréglage du créateur est une valeur `PresetContent` (interrupteurs d'effet, `Appearance` sans dossier ni caméra, son du PC, sous-titres) ; « Tutoriel » reste écrit dans le code ; appliquer un préréglage passe par les états partagés existants (`EffectsState`, `AppearanceState`, cases du panneau), puis l'instantané du panneau part ; la page Réglages et le panneau envoient des actions d'une liste fermée | Un seul chemin pour appliquer, quel que soit l'endroit du choix. |
| Données | fichier à part `%APPDATA%\Wouzz\presets.json` (écriture sûre de `settings.json` réutilisée) ; `settings.json` garde le nom du préréglage actif et le drapeau « modifié » | Un fichier de réglages abîmé ne fait pas perdre les préréglages, et inversement. |
| Services externes | aucun | 100 % local. |

### Écrans

| Écran de la spec | Adresse | Public ou réservé | Référencement (écran public) |
|---|---|---|---|
| La liste des préréglages | rubrique « Préréglages » en tête de la fenêtre `settings` (présentation : liste simple ; création directement dans la liste, champ « Nom » et « Enregistrer mes réglages » ; renommage dans la liste ; suppression avec confirmation qui nomme le préréglage) | réservé (PC du créateur) | sans objet |
| Le choix dans le panneau | en tête de la fenêtre `panel` (présentation : liste déroulante, comme le micro de US-029) | réservé | sans objet |

Maquette : aucune · Design : `docs/design.md`

Motifs : action destructive (confirmation qui nomme ce qui disparaît, bouton en couleur d'erreur) ; formulaire en place ; liste déroulante.

### Données

#### Préréglage du créateur

**Stockée** : `%APPDATA%\Wouzz\presets.json` (liste, 19 au plus en plus de « Tutoriel ») ; une entrée illisible ou hors bornes est écartée seule, et une notification le dit au lancement

| Champ | Type | Obligatoire | Contrainte |
|---|---|---|---|
| `name` | texte | oui | 1 à 40 caractères après retrait des espaces du début et de la fin ; unique sans tenir compte des majuscules, « Tutoriel » compris |
| `effects` | 5 booléens | oui | anneau, effets de clic, affichage des touches, projecteur, bulle caméra |
| `appearance` | `Appearance` de US-016, sans `videos_folder` ni `camera.device_name` | oui | bornes de US-016 |
| `system_sound`, `captions` | booléens | oui | — |

#### Préréglage actif

**Stockée** : `settings.json`, champs `active_preset` (existant) et `preset_modified` (facultatif, faux par défaut) ; un nom actif introuvable ⇒ « Tutoriel »

**Contrôle d'accès vérifié** : sans objet (données sur le PC du créateur seulement) ; seules les fenêtres `settings` et `panel` envoient ces actions, le cœur valide chaque nom

### Où chaque règle est vérifiée

| Règle de la spec | Où (base / serveur ; navigateur en plus) |
|---|---|
| 🔒 Nom unique sans tenir compte des majuscules, rien d'écrasé | cœur Rust (domaine `PresetName` et `PresetBook`) ; la page répète le message en complément |
| « Tutoriel » ni supprimé, ni renommé, ni mis à jour | cœur Rust (`PresetBook`) |
| 20 au plus | cœur Rust (`PresetBook`) |
| Choisir applique tout aussitôt | cœur Rust (application par les états partagés) |
| « (modifié) » | cœur Rust (tout réglage ou interrupteur changé après un choix lève le drapeau ; un choix ou « Mettre à jour » le baisse) |

### Sécurité

- **Secrets** : aucun
- **Formulaires** : le nom est contrôlé par le cœur (longueur, caractères de contrôle refusés, unicité) ; message clair, saisie gardée ; les actions viennent d'une énumération fermée
- **Checklist** : S5 (nom contrôlé côté cœur, liste blanche des actions) ; S6 (nom affiché comme du texte par React, jamais interprété) ; S11 (messages sans détail technique)

### Arbitrages

- **Ce que ce changement peut casser** : le préréglage en tête du panneau (devient un choix) ; la lecture de `settings.json` (nom actif d'un préréglage du créateur, plus seulement « Tutoriel » : `or_default_if_invalid` doit l'accepter s'il existe dans `presets.json`) ; « Rétablir » de US-016 (revient au préréglage actif, plus seulement au « Tutoriel »). Les tests des réglages et de l'apparence restent verts ; de nouveaux tests couvrent ces points.
- **Autre façon envisagée** : garder les préréglages dans `settings.json` ; écartée : un fichier abîmé ramène au « Tutoriel » (US-016) et ferait perdre tous les préréglages.

### Fichiers

Organisation générale : voir « Organisation des fichiers » dans `docs/technical.md`.

| Fichier | À créer / à modifier | Rôle |
|---|---|---|
| `src-tauri/src/features/settings/domain/preset_book.rs` | à créer | `PresetName`, `PresetContent`, `PresetBook` : créer, renommer, mettre à jour, supprimer, limites |
| `src-tauri/src/features/settings/infrastructure/presets_store.rs` | à créer | `presets.json` : lecture sans confiance, entrées écartées une à une, écriture sûre |
| `src-tauri/src/features/settings/mod.rs` | à modifier | préréglage actif d'un nom du créateur ; drapeau « modifié » ; appliquer un préréglage |
| `src-tauri/src/features/settings/domain/presets.rs` | à modifier | « Tutoriel » exprimé en `PresetContent` |
| `src-tauri/src/features/settings/infrastructure/settings_window.rs` | à modifier | commandes de la rubrique « Préréglages » |
| `src-tauri/src/features/tray/panel_state.rs` | à modifier | liste, actif, « (modifié) » ; action « choisir ce préréglage » |
| `src/features/settings/ui/sections/presets-section.tsx` | à créer | liste, champ « Nom », renommer, supprimer avec confirmation |
| `src/features/panel/ui/composites/preset-select.tsx` | à créer | liste déroulante en tête du panneau |
| `src/features/panel/ui/containers/panel.tsx` | à modifier | en-tête du panneau |
| `src/shared/lib/settings-api.ts` | à modifier | actions des préréglages |
| `src-tauri/tests/preset_book.rs` | à créer | noms, limites, « Tutoriel » protégé, fichier abîmé |

Classes et patrons de conception : `PresetName` (valeur validée) · `PresetContent` (valeur) · `PresetBook` (agrégat : règles de la liste) · `PresetsStore` (port ; adaptateur fichier, doublé dans les tests)

### Cas limites et états à couvrir

| Cas | Ce que vit la personne | Tâche | Preuve |
|---|---|---|---|
| Nom « tutoriel » ou « Formation en salle » avec des espaces autour | refusé comme déjà pris | T57 | test « unicité sans casse, espaces retirés » |
| Nom de 41 caractères, ou avec un retour à la ligne | refusé, message | T57 | test « nom trop long ou avec caractère de contrôle » |
| 21e préréglage | refusé, message | T57 | test « 20 au plus » |
| `presets.json` dont une entrée est abîmée | les autres restent ; notification au lancement | T57 | test « entrée abîmée écartée seule » |
| Préréglage actif supprimé | « Tutoriel » devient actif | T59 | test « supprimer l'actif » |
| Renommer en un nom pris | refusé, ancien nom gardé | T59 | test « renommage refusé » |
| « Rétablir » une rubrique avec un préréglage du créateur actif | valeurs de ce préréglage | T58 | test « Rétablir suit le préréglage actif » |
| Choix d'un préréglage pendant un enregistrement | appliqué aussitôt, vidéo comprise (comme les interrupteurs) | T58 | @manuel |

## Tâches

> US terminée quand : le créateur enregistre ses réglages sous un nom, les retrouve dans la liste et le panneau, passe d'un préréglage à l'autre en un clic, voit « (modifié) » et peut « Mettre à jour », renommer et supprimer ; les noms vides, pris ou trop longs sont refusés, rien n'est écrasé, « Tutoriel » reste intact.

- [x] **T57 – Enregistrer ses réglages sous un nom et le voir dans la liste et le panneau** · US-017
  - Objectif : rubrique « Préréglages » en tête des Réglages : la liste (« Tutoriel » d'abord), un champ « Nom » et « Enregistrer mes réglages » ; le nouveau préréglage apparaît dans la liste et dans la liste déroulante du panneau ; nom vide, pris (sans tenir compte des majuscules), trop long, ou 21e préréglage : message, rien d'écrasé
  - Dépend de : T56
  - Fichiers : à créer : `src-tauri/src/features/settings/domain/preset_book.rs`, `src-tauri/src/features/settings/infrastructure/presets_store.rs`, `src/features/settings/ui/sections/presets-section.tsx`, `src/features/panel/ui/composites/preset-select.tsx`, `src-tauri/tests/preset_book.rs` · à modifier : `src-tauri/src/features/settings/mod.rs`, `src-tauri/src/features/settings/domain/presets.rs`, `src-tauri/src/features/settings/infrastructure/settings_window.rs`, `src-tauri/src/features/tray/panel_state.rs`, `src/shared/lib/settings-api.ts`
  - Vérification : US-017 critère 1 – projecteur et zoom réglés, enregistrés sous « Formation en salle » : dans la liste et le panneau ; US-017 critère 3 – nom vide, « Tutoriel », « formation en salle », 41 caractères : message, rien d'écrasé
  - Tests : intégration : « unicité sans casse, espaces retirés », « nom trop long ou avec caractère de contrôle », « 20 au plus », « entrée abîmée écartée seule », « Tutoriel jamais écrit dans presets.json »

- [x] **T58 – Choisir un préréglage dans le panneau, voir « (modifié) » et le mettre à jour** · US-017
  - Objectif : choisir un préréglage dans le panneau (ou la liste) applique aussitôt ses interrupteurs, son apparence, le son du PC et les sous-titres ; il reste actif à la relance ; un réglage changé ensuite affiche « (modifié) » ; « Mettre à jour » l'enregistre (sauf « Tutoriel ») ; « Rétablir » suit le préréglage actif
  - Dépend de : T57
  - Fichiers : à modifier : `src-tauri/src/features/settings/mod.rs`, `src-tauri/src/features/tray/panel_state.rs`, `src/features/panel/ui/containers/panel.tsx`, `src/features/settings/ui/sections/presets-section.tsx`, `src-tauri/tests/preset_book.rs`
  - Vérification : US-017 critère 2 – « Tutoriel » choisi dans le panneau : effets du Tutoriel aussitôt ; relance : préréglage gardé ; couleur de l'anneau changée : « (modifié) » ; « Mettre à jour » : « (modifié) » disparaît, couleur gardée
  - Tests : intégration : « appliquer un préréglage change tous ses réglages », « drapeau modifié levé puis baissé », « Rétablir suit le préréglage actif », « préréglage actif introuvable au lancement : Tutoriel »

- [x] **T59 – Renommer et supprimer un préréglage** · US-017
  - Objectif : renommer un préréglage dans la liste (mêmes règles de nom) ; le supprimer après la confirmation « Supprimer le préréglage <nom> ? » ; « Tutoriel » ni renommable ni supprimable ; supprimer l'actif rend « Tutoriel » actif
  - Dépend de : T58
  - Fichiers : à modifier : `src-tauri/src/features/settings/domain/preset_book.rs`, `src-tauri/src/features/settings/infrastructure/settings_window.rs`, `src/features/settings/ui/sections/presets-section.tsx`
  - Vérification : US-017 critère 1 – « Formation en salle » renommé « Formation » : la liste et le panneau suivent ; supprimé après confirmation : il disparaît ; US-017 critère 3 – « Tutoriel » : aucun bouton pour le renommer ni le supprimer
  - Tests : intégration : « renommage refusé si le nom est pris », « supprimer l'actif rend Tutoriel actif », « Tutoriel protégé » ; vitest : la confirmation nomme le préréglage

## Choix faits par Pulse

- T57 · préréglages du créateur dans `presets.json`, à part de `settings.json` · Autre possibilité : un champ de `settings.json` · Raison : un fichier de réglages abîmé (retour au « Tutoriel », US-016) ne doit pas effacer les préréglages.

## Points d'attention

| Risque | Tâche | Ce qu'on prévoit |
|---|---|---|
| Appliquer un préréglage oublie un réglage (son du PC, sous-titres) | T58 | un seul `PresetContent`, appliqué champ par champ ; test « appliquer change tous ses réglages » |
| Nom actif dans `settings.json` qui n'existe plus | T58 | « Tutoriel » ; test au lancement |

## Journal

> Une ligne par événement (règles de réalisation) : tâche enregistrée, plan validé ou modifié, correction, annulation, test groupé. La remarque est obligatoire pour un mode autonome, un test reporté ou non concluant, une relecture absente ou un constat laissé sans correction.

| Date | Tâche | Commit | Remarque (écart, limite connue, idée pour plus tard) |
|---|---|---|---|
| 2026-12-07 | — | — | plan validé ; avertissements gardés : T57 (10 fichiers), T58 (5) |
| 2026-12-07 | T57 | feat(T57): enregistre ses réglages sous un nom et les montre dans la liste et le panneau | mode autonome · test reporté · rythme rapide · relecture de l'US à la fin ; écarts : logique hors de `settings/mod.rs` (créés `preset_service.rs`, `preset_commands.rs` async réservées à `settings`, `presets-pane.tsx`), `presets.rs` et `settings_window.rs` inchangés (Tutoriel en `PresetContent` reporté à T58), écriture sûre extraite (`write_replacing`), commande `panel_preset` remplacée par l'instantané du panneau, `Notice::PresetsDiscarded` ; bornes : nom 1–40 caractères après retrait des espaces, caractères de contrôle refusés, 20 « Tutoriel » compris (19 du créateur), `presets.json` 256 Ko au plus ; fichier entier illisible mis de côté en `presets.json.abime` ; choix à confirmer : rubrique « Préréglages » ouverte par défaut, textes des messages et de la notification, le préréglage créé ne devient pas actif (à trancher en T58 : recommandé oui) ; écart de spec : « 21e refusé » lu comme 20 Tutoriel compris ; limites : choix dans le panneau sans effet (T58), rien vu à l'écran ; Rust +8 tests d'intégration, vitest +5, suites vertes (preset_book 8, vitest 119) |
| 2026-12-07 | T58 | feat(T58): choisit un préréglage, montre « (modifié) » et le met à jour | mode autonome · test reporté · rythme rapide · relecture de l'US à la fin ; écarts : créés `preset_live.rs` (seul chemin pour lire et poser un préréglage), `panel_presets.rs` (commande async `panel_choose_preset`) ; « (modifié) » calculé par comparaison avec la référence du préréglage actif (revenir à la main à la valeur d'origine le baisse) ; drapeau gardé en fin de geste seulement ; « Choisir » et « Mettre à jour » dans la liste des Réglages, « Choisir » aussi dans le panneau ; nom actif absent de `presets.json` → « Tutoriel » au lancement ; un test existant de `settings_store.rs` adapté (nom impossible au lieu de nom inconnu) ; choix à confirmer (pris en autonome) : le préréglage créé devient actif sans « (modifié) » ; au lancement, bulle caméra coupée, son du PC décoché et sous-titres tels que gardés, quel que soit le préréglage ; libellés « Actif (modifié) », « Ce préréglage n'existe plus. », « « Tutoriel » ne peut pas être modifié… » ; limites : interrupteurs changés à la main perdus à la relance (comme avant), sous-titres sans modèle restent décochés, choix pendant un enregistrement non essayé, `panel_toggles.rs` 317 lignes et `settings/mod.rs` 406 ; Rust +8 tests (dont 5 d'intégration), vitest +4, suites vertes (lib 291, preset_book 13, vitest 123) |
| 2026-12-07 | T59 | feat(T59): renomme et supprime un préréglage | mode autonome · test reporté · rythme rapide · relecture de l'US à la fin ; écarts : créé `preset-row.tsx` (renommage et confirmation dans la ligne, sans boîte modale), modifiés en plus `preset_service.rs`, `preset_commands.rs` (async, réservées à `settings`), `lib.rs`, `settings-api.ts`, `presets-pane.tsx` ; supprimer l'actif passe par le même chemin que « Choisir » (« Tutoriel » posé, sans « (modifié) ») ; renommer l'actif écrit d'abord `settings.json` puis `presets.json`, retour arrière si le second échoue ; choix à confirmer : renommer et supprimer refusés pendant un enregistrement (« Choisir » reste permis), pas de confirmation pour renommer, changement de casse seul accepté, libellés « Renommer », « Supprimer », « Annuler », « Supprimer le préréglage <nom> ? » ; limites : suppression de l'actif en deux étapes (`settle_active` rattrape au lancement), rien vu à l'écran, `biome-ignore noAutofocus` sur le champ de renommage ; Rust +4 tests d'intégration, vitest +3, suites vertes (preset_book 17, vitest 126) |
| 2026-12-07 | US-017 | fix(US-017): corrige les constats de la relecture | mode autonome · rythme rapide ; relecture ⚠️ (1 Haute, 6 Moyenne, 5 Basse), vérification ❓ sans ❌ ; 4 lots de correction : bulle caméra et son du PC gardés dans le préréglage après une relance (choix à confirmer), messages par action et « fichier non lu », accueil qui suit le préréglage actif, un seul chemin pour les interrupteurs, refus de liste séparés du champ « Nom », découpages (fichiers < 300 lignes), « (modifié) » juste quand la bulle échoue, événement après les cases du panneau, retour arrière journalisé ; C11 laissé (idée au PRD « En attente ») ; fiche SMOKE-TEST écrite ; suite verte (36 s) |
| 2026-12-09 | US-017 | e435355 | test groupé conforme sur l'installeur du 2026-12-09 (12:41) ; choix faits par Pulse gardés (bulle caméra et son du PC coupés au lancement mais gardés dans le préréglage) ; effets coupés au lancement (décision du test groupé) |
