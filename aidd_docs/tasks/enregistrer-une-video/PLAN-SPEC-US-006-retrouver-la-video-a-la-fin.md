# Plan – Wouzz – US-006 Retrouver la vidéo à la fin

> Produit par `/pulse:plan` le 2026-12-06 à partir de `SPEC-US-006-retrouver-la-video-a-la-fin.md` (même dossier, verrouillée) et de `docs/technical.md`.
> La spec dit **ce que** l'utilisateur obtient ; ce plan décide **comment** le construire (« Conception technique »), puis le découpe en tâches.
> Un plan par spec, donc par user story. Numéros de tâche uniques dans tout le projet : ce plan reprend après le plus grand `Tn` des autres plans de `aidd_docs/tasks/`.
> La tâche « Mettre en ligne la première version » figure uniquement dans le plan de la **dernière US Indispensable du parcours** (`docs/user-stories.md`).
> Statuts : `[ ]` à faire · `[~]` en cours · `[x]` terminé : c'est le tableau de suivi des tâches.
> Une tâche qui attend une décision de la personne porte la sous-ligne facultative `En pause : Q<n> (votre décision)`.
> Chaque tâche est petite (une seule chose visible à tester) et livre de la valeur (découpage vertical).

## Vue d'ensemble

- **US** : US-006 – Retrouver la vidéo à la fin · **Groupe** : Enregistrer une vidéo · **Priorité** : Indispensable
- **Tâches** : 3 (T20 à T22)
- **S'appuie sur** : US-004 (vidéo, dossier, nommage : T10) ; toute la première version pour T22
- **Statut** : validé
- **Envoi** : local
- **En parallèle avec** : aucune

## Ordre des tâches

```mermaid
flowchart LR
    T20[T20 – Fenêtre de fin : ouvrir, retrouver] --> T21[T21 – Renommer sans rien perdre]
    T21 --> T22[T22 – Mettre en ligne la première version]
```

## Avant de commencer

- rien

## Conception technique

> D'après « Pile retenue », « Organisation des fichiers », « Données et contrôle d'accès » et « Secrets et variables d'environnement » de `docs/technical.md` : y renvoyer plutôt que les recopier.

### Pile et services

| Élément | Choix | Pourquoi (en une phrase) |
|---|---|---|
| Fenêtre de fin | fenêtre de contrôle React `finish` (`src/app/finish/`), en haut au centre, protégée de la capture | « Organisation des fichiers » ; maquette retenue. |
| Ouvrir, afficher dans le dossier | `tauri-plugin-opener` (déjà dans `Cargo.toml`) : ouverture par le lecteur par défaut, Explorateur avec la vidéo sélectionnée | Aucune bibliothèque en plus. |
| Renommage | cœur Rust : règles du nom dans le domaine, renommage par `std::fs::rename` sans écrasement | La règle 🔒 se vérifie côté cœur, jamais seulement dans la fenêtre. |
| Durée | durée mesurée par l'enregistrement (`RecordingSession`, T10), transmise à la fenêtre | Aucune relecture du fichier. |
| Installeur | bundler NSIS de Tauri, `npm run tauri build` (« Hébergement et mise en ligne ») | Mise en ligne = construire l'installeur et l'installer. |
| Services externes | aucun | 100 % local. |

### Écrans

| Écran de la spec | Adresse | Public ou réservé | Référencement (écran public) |
|---|---|---|---|
| La fenêtre de fin d'enregistrement | fenêtre Tauri `finish` (sans objet) | réservé | sans objet |

Maquette : `docs/design/maquettes/US-006-retrouver-la-video-a-la-fin/retenue/` (v3 « Nommer d'abord ») · Design : `docs/design.md`

Motifs (`ui/motifs.md`) : champ avec message d'erreur sous le champ ; états chargement et erreur ; Échap = Fermer.

### Données

#### Vidéo (vue depuis la fenêtre de fin)

**Stockée** : fichier MP4 dans `Vidéos\Wouzz\` (US-004)

| Champ | Type | Obligatoire | Contrainte |
|---|---|---|---|
| nom | texte | oui | non vide après suppression des espaces de bord ; sans `\ / : * ? " < > \|` ; unique dans `Vidéos\Wouzz` (comparaison sans tenir compte de la casse, comme Windows) ; `.mp4` ajouté par Wouzz |
| durée | minutes et secondes | oui | « 4 min 12 s » |
| état | en finalisation / prête / introuvable | oui | « prête » quand l'encodeur a fermé le fichier |

**Contrôle d'accès vérifié** : sans objet (fichiers de la session Windows du créateur) ; le cœur n'accepte de renommer que la vidéo qu'il vient de créer, dans `Vidéos\Wouzz`

### Où chaque règle est vérifiée

| Règle de la spec | Où (base / serveur ; navigateur en plus) |
|---|---|
| 🔒 Un renommage n'écrase jamais une autre vidéo et ne perd jamais la vidéo | cœur Rust, domaine `video_rename` + renommage qui échoue si la cible existe ; la fenêtre ne fait que répéter le message |
| Nom pris, vide ou interdit : refusé, avec la raison | cœur Rust, domaine `video_rename` ; message affiché sous le champ |
| Le nom devient un champ modifiable dans la fenêtre de fin | fenêtre `finish` |
| « Finalisation de la vidéo… », boutons inactifs | cœur Rust (événement « vidéo prête ») ; fenêtre `finish` |
| Vidéo déplacée ou supprimée : « Ouvrir » et « Renommer » le disent | cœur Rust (existence du fichier vérifiée à chaque action) |
| La fenêtre reste ouverte jusqu'à « Fermer » ou Échap | fenêtre `finish` |
| Nom un chemin détourné (`..`, nom réservé de Windows comme `CON`) | cœur Rust, domaine `video_rename` : refusé comme caractère interdit |

### Sécurité

- **Secrets** : aucun
- **Formulaires** : le nom de la vidéo (validé dans le cœur Rust)
- **Checklist** : S1 ; S3 (le nom reçu de la fenêtre est revalidé dans le cœur, jamais utilisé comme chemin brut : pas de sortie de `Vidéos\Wouzz`) ; S8 (aucune nouvelle bibliothèque) ; S11 (messages sans chemin système ni erreur brute) ; règle propre au projet : la fenêtre de fin n'apparaît jamais dans une vidéo

### Arbitrages

- **Ce que ce changement peut casser** : la fin de l'enregistrement de US-004 (ouverture de la fenêtre à l'arrêt).
- **Autre façon envisagée** : laisser l'Explorateur renommer ; écartée : la spec demande le renommage dans la fenêtre de fin.

### Fichiers

Organisation générale : voir « Organisation des fichiers » dans `docs/technical.md`.

| Fichier | À créer / à modifier | Rôle |
|---|---|---|
| `src-tauri/src/features/recording/domain/video_rename.rs` | à créer | règles du nom : vide, caractères interdits, noms réservés, déjà pris |
| `src-tauri/src/features/recording/finish.rs` | à créer | commandes : ouvrir, afficher dans le dossier, renommer ; état « prête » ou « introuvable » |
| `src-tauri/tests/video_finish.rs` | à créer | tests d'intégration (dossier temporaire) |
| `src-tauri/src/lib.rs` | à modifier | fenêtre `finish` ouverte à l'arrêt, commandes |
| `src/app/finish/finish.tsx` | à créer | la fenêtre de fin |
| `src/main.tsx` | à modifier | fenêtre `finish` |
| `src-tauri/tauri.conf.json` | à modifier | métadonnées de l'installeur (T22) |

Classes et patrons de conception : `VideoName` (objet de valeur : un nom accepté ou la raison du refus) · `FinishedVideo` (chemin, durée, état) · `VideoFolder` (trait du dossier, doublé par un dossier temporaire dans les tests).

### Cas limites et états à couvrir

| Cas | Ce que vit la personne | Tâche | Preuve |
|---|---|---|---|
| Vidéo encore en finalisation | « Finalisation de la vidéo… », champ et boutons inactifs | T20 | @manuel |
| Vidéo supprimée entre-temps | « Ouvrir » explique qu'elle est introuvable dans `Vidéos\Wouzz` | T20 | test d'intégration « Vidéo supprimée entre-temps : « Ouvrir » le dit clairement » |
| Nom déjà pris (y compris casse différente) | message, ancien nom gardé | T21 | test d'intégration « Nom déjà pris : refusé, la vidéo garde son ancien nom » |
| Caractère interdit | message, ancien nom gardé | T21 | test d'intégration « Nom avec un caractère interdit : refusé, ancien nom gardé » |
| Nom vide | message, ancien nom gardé | T21 | test d'intégration « Nom vide : refusé, ancien nom gardé » |
| Nom réservé (`CON`) ou `..` | refusé, ancien nom gardé | T21 | test d'intégration |
| Vidéo ouverte dans le lecteur pendant le renommage | message clair, ancien nom gardé | T21 | @manuel |
| Deux arrêts de suite | une fenêtre de fin par vidéo, la plus récente devant | T20 | @manuel |

## Tâches

> US terminée quand : à l'arrêt, le créateur voit le nom et la durée de sa vidéo, la renomme au clavier, l'ouvre ou la retrouve dans son dossier en un clic, sans jamais perdre ni écraser une vidéo ; puis la première version s'installe sur un PC Windows 11.

- [x] **T20 – Voir sa vidéo à l'arrêt, l'ouvrir ou la retrouver dans son dossier** · US-006
  - Objectif : à l'arrêt d'un enregistrement, la fenêtre de fin s'ouvre en haut au centre : « Finalisation de la vidéo… » tant que le fichier s'écrit, puis le nom, la durée, « Ouvrir », « Afficher dans le dossier » ; « Fermer » ou Échap la ferment ; une vidéo supprimée entre-temps est signalée
  - Dépend de : T10, T11
  - Fichiers : à créer : `src-tauri/src/features/recording/finish.rs`, `src-tauri/src/features/recording/domain/finished_video.rs`, `src-tauri/src/features/recording/infrastructure/finish_window.rs`, `src/app/finish/finish.tsx`, `src/features/recording/ui/` (containers `finish`, `use-finished-video`, composites `finish-*`, elements), `src/shared/lib/finish-api.ts`, `src-tauri/tests/video_finish.rs` · à modifier : `src-tauri/src/lib.rs`, `src/main.tsx`, `src-tauri/src/features/recording/mod.rs`, `src-tauri/src/features/recording/session.rs`, `src-tauri/src/features/recording/recording_service.rs`, `src-tauri/src/features/recording/infrastructure/control_windows.rs`, `src-tauri/src/features/recording/infrastructure/mic_warning_window.rs`, `src-tauri/src/features/settings/infrastructure/onboarding_window.rs`, `src-tauri/capabilities/default.json`, `src/features/recording/ui/recording.css`
  - Vérification : US-006 critère 1 – arrêter un enregistrement de 4 min 12 s : « 2026-12-06 14-32.mp4 · 4 min 12 s » ; « Ouvrir » lit la vidéo dans le lecteur de Windows ; « Afficher dans le dossier » ouvre l'Explorateur sur `Vidéos\Wouzz`, la vidéo sélectionnée ; reproduit `docs/design/maquettes/US-006-retrouver-la-video-a-la-fin/retenue/` : états prête, finalisation, introuvable, sur 1366 × 768 à 150 %
  - Tests : US-006-1, « Vidéo supprimée entre-temps : « Ouvrir » le dit clairement » (intégration) ; « Arrêt d'un enregistrement de 4 min 12 s… », « « Ouvrir » : la vidéo se lit dans le lecteur de Windows », « « Afficher dans le dossier »… », « Vidéo encore en finalisation : boutons inactifs » sont `@manuel`
  - Attention : la fenêtre est protégée de la capture avant d'être montrée ; elle ne vole pas le focus pendant un nouvel enregistrement

- [x] **T21 – Renommer sa vidéo au clavier, sans jamais la perdre ni en écraser une autre** · US-006
  - Objectif : le nom est un champ, sélectionné à l'ouverture ; Entrée, « Renommer » ou la perte du focus renomment ; un nom vide, déjà pris ou interdit est refusé avec la raison sous le champ, la vidéo garde son ancien nom
  - Dépend de : T20
  - Fichiers : à créer : `src-tauri/src/features/recording/domain/video_rename.rs`, `src-tauri/src/features/recording/infrastructure/video_move.rs`, `src/features/recording/ui/composites/rename-field.tsx` · à modifier : `src-tauri/src/features/recording/finish.rs`, `src-tauri/src/features/recording/domain/finished_video.rs`, `src-tauri/src/features/recording/infrastructure/finish_window.rs`, `src-tauri/src/features/recording/mod.rs`, `src-tauri/src/lib.rs`, `src-tauri/tests/video_finish.rs`, `src/shared/lib/finish-api.ts`, `src/features/recording/ui/` (containers, composites, elements ; `elements/video-name.tsx` supprimé)
  - Vérification : US-006 critère 2 – taper « TCD – épisode 1 », Entrée : le fichier s'appelle « TCD – épisode 1.mp4 » ; US-006 critère 3 – « TCD : épisode 1 », « Ventes/2026 », un nom déjà pris, un nom vide : message, ancien nom gardé ; reproduit les états d'erreur et « renommée » de la maquette retenue
  - Tests : US-006-2, US-006-3, « Renommer en « TCD – épisode 1 » : le fichier porte le nouveau nom », « Nom déjà pris : refusé, la vidéo garde son ancien nom », « Nom avec un caractère interdit : refusé, ancien nom gardé », « Nom vide : refusé, ancien nom gardé » (intégration)
  - Attention : jamais de vérification « existe ? » suivie d'un renommage qui écrase : le renommage lui-même doit échouer si la cible existe

- [x] **T22 – Mettre en ligne la première version** · US-006
  - Objectif : construire l'installeur `Wouzz_0.1.0_x64-setup.exe` et l'installer sur un PC Windows 11 : de l'installation au premier enregistrement en moins de 2 minutes (définition de la première version du PRD)
  - Dépend de : T1 à T21, et toutes les autres US du projet : **à faire en tout dernier**, quand toutes les US seront réalisées (décision de la personne, 2026-12-07)
  - Fichiers : à modifier : `src-tauri/tauri.conf.json`
  - Vérification : US-006 critère 1 – sur le PC, installer, choisir « Tutoriel », lancer un enregistrement d'un clic, l'arrêter : la fenêtre de fin montre la vidéo, qui contient l'anneau, les clics, les touches et la voix ; chronomètre : moins de 2 minutes
  - Tests : aucun (vérification manuelle de la première version)
  - Attention : installeur non signé, avertissement SmartScreen attendu (« Pile retenue ») ; garder chaque `setup.exe` pour pouvoir revenir en arrière

## Ajouts proposés par Pulse

| Détail | Proposition | Pourquoi ça compte | Tâche | Décision |
|---|---|---|---|---|
| aucun | — | — | — | — |

## Choix faits par Pulse

- T21 · noms comparés sans tenir compte de la casse · Autre possibilité : comparaison exacte · Raison : Windows ne distingue pas « Ventes.mp4 » de « ventes.mp4 » ; sinon le renommage écraserait.
- T20 · une fenêtre de fin par vidéo, la plus récente devant · Autre possibilité : remplacer la précédente · Raison : ne jamais faire disparaître une vidéo pas encore renommée.

- T21 · nom réservé de Windows (`CON`…) refusé avec son propre message, plutôt que celui des caractères interdits · Autre possibilité : le message des caractères interdits (plan) · Raison : message exact pour le créateur.
- T21 · « .mp4 » tapé par le créateur retiré une fois avant d'ajouter celui de Wouzz · Autre possibilité : « x.mp4.mp4 » · Raison : nom attendu par le créateur.
- T21 · renommage par `MoveFileExW` sans remplacement · Autre possibilité : lien dur puis suppression · Raison : une seule opération du système, aucune course, aucune double entrée.

## Points d'attention

| Risque | Tâche | Ce qu'on prévoit |
|---|---|---|
| Renommer une vidéo ouverte dans le lecteur (fichier verrouillé) | T21 | message clair, ancien nom gardé |
| Un nom saisi détourné en chemin (`..\`) | T21 | revalidation dans le cœur, test d'intégration |
| SmartScreen bloque l'installeur non signé | T22 | « Informations complémentaires », puis « Exécuter quand même » ; signature plus tard (licence et vente en attente) |

## Journal

> Une ligne par événement (règles de réalisation) : tâche enregistrée, plan validé ou modifié, correction, annulation, test groupé. La remarque est obligatoire pour un mode autonome, un test reporté ou non concluant, une relecture absente ou un constat laissé sans correction.

| Date | Tâche | Commit | Remarque (écart, limite connue, idée pour plus tard) |
|---|---|---|---|
| 2026-12-06 | — | — | plan validé |
| 2026-12-07 | T20 | (ce commit) | mode autonome · test reporté au test groupé · rythme rapide · relecture de l'US à la fin ; 5 tests d'intégration `video_finish`, 2 tests de durée et 4 vitest verts ; écarts de fichiers : domaine `finished_video.rs`, adaptateur `finish_window.rs`, label de fenêtre en `Cow` (une fenêtre `finish-<n>` par vidéo), capability `finish` limitée à l'écoute ; petits choix : fenêtre ouverte dès l'arrêt en « Finalisation… », non activable pendant un nouvel enregistrement (Échap inopérant alors), commandes sans chemin reçu de la page, fenêtre de 512 × 480 px (marge pour l'ombre) ; contrôle de la maquette à l'écran reporté à l'examen de l'US ; limite : texte « introuvable » à vérifier à 150 % (hauteur fixe) |
| 2026-12-07 | T21 | (ce commit) | mode autonome · test reporté au test groupé · rythme rapide · relecture de l'US à la fin ; 8 tests d'intégration de renommage, 8 tests unitaires et 5 vitest verts ; écarts de fichiers : `video_move.rs` (déplacement sans remplacement), champ `rename-field.tsx` à la place de `video-name.tsx` ; petits choix notés dans « Choix faits par Pulse » ; limite : `tests/video_finish.rs` à 394 lignes (au-delà de 300), message « déjà pris » sans exemple de nom ; contrôle de la maquette à l'écran reporté à l'examen de l'US |
| 2026-12-07 | US-006 | (ce commit) | correction de l'examen de l'US : 6 Moyenne et 5 Basse corrigés (rapport `revues/PLAN-SPEC-US-006-retrouver-la-video-a-la-fin/US-2026-12-07.md`) ; fenêtre ajustée à la carte, nom libre proposé, actions qui attendent le renommage ; limite : le verrou de 30 s à 1 min après l'arrêt vient d'un autre programme (Wouzz relâche la vidéo en moins d'1 ms) |
| 2026-12-07 | — | 016e13d, f688e4a | audit de sécurité de fin de série : 🟠, 0 bloquant, 2 corrigés (S12 CSP, S9 avertissement sur la frappe) · aidd_docs/securite/2026-12-07-US-001-US-002-US-003-US-004-US-005-US-007-US-006.md ; mention de confidentialité avant T22 |
| 2026-12-07 | — | (ce commit) | test groupé concluant (fiche SMOKE-TEST de l'US, app en développement) |
| 2026-12-07 | T22 | (ce commit) | reportée par la personne : à faire en tout dernier, quand toutes les US seront réalisées ; avant elle, mention de confidentialité (README) et `cargo audit` |
| 2026-12-09 | T22 | (ce commit) | première version validée par la personne : installeur du 2026-12-09 (14:57, commit 832e992, T78 comprise) installé, de l'installation au premier enregistrement en moins de 2 minutes, vidéo avec anneau, clics, touches et voix ; avant elle : mention de confidentialité ajoutée au README, `npm audit` 0 vulnérabilité, `cargo audit` 0 vulnérabilité et 4 avertissements « non maintenu » (chrono, zbus_names, zvariant, zvariant_derive ; aucune version corrigée) ; installeur non signé (SmartScreen) ; installeur précédent gardé (12:41, e435355) |
