# Plan – Wouzz – US-040 Enregistrer ses profils d'export

> Produit par `/pulse:plan` (dans `/pulse:spirc`) le 2026-12-22 à partir de `SPEC-US-040-enregistrer-ses-profils-d-export.md` (même dossier, verrouillée) et de `docs/technical.md`.
> La spec dit **ce que** l'utilisateur obtient ; ce plan décide **comment** le construire (« Conception technique »), puis le découpe en tâches.
> Un plan par spec, donc par user story. Numéros de tâche uniques dans tout le projet : ce plan reprend après le plus grand `Tn` des autres plans de `aidd_docs/tasks/`.
> Statuts : `[ ]` à faire · `[~]` en cours · `[x]` terminé : c'est le tableau de suivi des tâches.
> Une tâche qui attend une décision de la personne porte la sous-ligne facultative `En pause : Q<n> (votre décision)`.
> Chaque tâche est petite (une seule chose visible à tester) et livre de la valeur (découpage vertical).

## Vue d'ensemble

- **US** : US-040 – Enregistrer ses profils d'export · **Groupe** : Enregistrer une vidéo · **Priorité** : Essentiel
- **Tâches** : 3 (T101 à T103)
- **S'appuie sur** : US-039 (T97 à T100, à réaliser avant), US-017 (règles des préréglages, terminée)
- **Statut** : validé le 2026-12-22
- **Envoi** : branche principale
- **En parallèle avec** : aucune (dépend de US-039 et touche les mêmes fichiers)

## Ordre des tâches

```mermaid
flowchart LR
    T100[US-039 terminée] --> T101[T101 – Personnaliser et enregistrer] --> T102[T102 – Mettre à jour, renommer, supprimer] --> T103[T103 – Taille maximale]
```

## Avant de commencer

- US-039 réalisée (T97 à T100).

## Conception technique

> D'après « Pile retenue », « Organisation des fichiers » et « Données et contrôle d'accès » de `docs/technical.md` : y renvoyer plutôt que les recopier.

### Pile et services

| Élément | Choix | Pourquoi (en une phrase) |
|---|---|---|
| Pile | Rust + Tauri 2 (cœur), React + Tailwind (fenêtre d'export) | Celle du projet. |
| Données | `export-profiles.json` dans `%APPDATA%\Wouzz\` ; dernière limite dans `settings.json` | Même méthode que `presets.json` ; un fichier abîmé ne touche pas les Réglages. |
| Limite de poids | `ffmpeg` en deux passes, puis poids mesuré avant publication | Deux passes visent un poids sans le garantir : seule la mesure du fichier le prouve. |
| Services externes | aucun | 100 % local. |

### Écrans

| Écran de la spec | Adresse | Public ou réservé | Référencement (écran public) |
|---|---|---|---|
| Le choix du profil | fenêtre `export-choice` (US-039) | fenêtre de contrôle (protégée de la capture) | sans objet |
| Les réglages du profil | même fenêtre, sous la liste | fenêtre de contrôle (protégée de la capture) | sans objet |

Présentation (spec) : « liste simple, comme US-039 ; renommage directement dans la liste ; suppression avec confirmation qui nomme le profil » ; réglages « dans la fenêtre d'export, sous la liste ». Motifs : boutons d'option, curseur avec valeur (`value-slider`), confirmation destructive.

Maquette : aucune · Design : `docs/design.md`

### Données

#### Profil d'export personnel

**Stocké** : `export-profiles.json` (version 1), lecture bornée et tolérante, écriture par remplacement (`write_replacing`)

| Champ | Type | Obligatoire | Contrainte |
|---|---|---|---|
| `name` | texte | oui | 1 à 40 caractères, sans espace autour, sans `\ / : * ? " < > \|` ni caractère de contrôle, unique sans tenir compte des majuscules, noms fournis compris |
| `base` | choix fermé | oui | profil fourni de départ ; garde ses réglages propres (cadence des images clés de « YouTube », plafond de débit) |
| `definition` | choix fermé | oui | d'origine, 1080p, 720p |
| `quality` | entier | sans limite | 0 à 7, de « plus léger » (`crf 30`) à « plus net » (`crf 16`) |
| `max_megabytes` | entier | avec limite | 1 au moins ; remplace `quality` |
| `sound` | choix fermé | oui | légère (AAC 64 kbit/s), normale (son recopié), élevée (AAC 384 kbit/s) |

#### Dernière limite

**Stockée** : `settings.json`, champ facultatif `last_export_limit` ; absent → champ vide.

**Contrôle d'accès vérifié** : sans objet (données sur le PC du créateur) ; chaque valeur reçue de la page est contrôlée par le cœur.

### Où chaque règle est vérifiée

| Règle de la spec | Où (base / serveur ; navigateur en plus) |
|---|---|
| Nom valide et unique, 20 profils personnels au plus | cœur Rust (`ExportProfileBook`) |
| Profils fournis ni modifiés, ni renommés, ni supprimés | cœur Rust ; la page ne montre pas ces actions |
| Limite entière, 1 Mo au moins | cœur Rust ; page pour le message immédiat |
| 🔒 Poids jamais au-dessus de la limite (1 Mo = 1 000 000 octets) | cœur Rust : fichier mesuré avant d'être publié, sinon nouvel essai puis refus |
| Limite trop basse refusée avant l'export | cœur Rust : débit calculé d'après la durée, comparé à un plancher par définition |
| Dernier profil supprimé → « YouTube » | cœur Rust, à la lecture |

### Sécurité

- **Secrets** : aucun
- **Formulaires** : nom et limite contrôlés par le cœur ; refus → message à côté du champ, rien n'est enregistré, la saisie reste
- **Checklist** : S5 (valeurs bornées, nom sans caractère de chemin), S6 (nom affiché comme du texte), S11 (messages sans détail technique) ; autres points non concernés

### Arbitrages

- **Ce que ce changement peut casser** : les cinq profils de US-039 et leur présélection. Les tests d'intégration de `export_video` s'en assurent. Les préréglages de US-017 ne sont pas modifiés.
- **Autre façon envisagée** : réutiliser le carnet des préréglages (`preset_book`) ; écarté, ses règles diffèrent (19 personnels au plus, caractères de chemin acceptés, « Tutoriel »).

### Fichiers

Organisation générale : voir « Organisation des fichiers » dans `docs/technical.md`.

| Fichier | À créer / à modifier | Rôle |
|---|---|---|
| `src-tauri/src/features/export/domain/export_profile_book.rs` | à créer | noms, nombre, ajout, mise à jour, renommage, suppression |
| `src-tauri/src/features/export/domain/weight_limit.rs` | à créer | débit d'après la limite et la durée, plancher |
| `src-tauri/src/features/export/infrastructure/export_profiles_store.rs` | à créer | `export-profiles.json` |
| `src-tauri/src/features/export/domain/export_profile.rs`, `ffmpeg_arguments.rs`, `src-tauri/src/features/export/infrastructure/export_video.rs`, `export_commands.rs` | à modifier (créés par US-039) | profils personnels, deux passes, commandes |
| `src-tauri/src/features/settings/domain/settings.rs`, `src-tauri/src/lib.rs` | à modifier | dernière limite, commandes |
| `src/features/export/ui/composites/profile-settings.tsx`, `src/features/export/ui/composites/profile-row.tsx` | à créer | réglages sous la liste ; ligne d'un profil personnel |
| `src/features/export/ui/containers/export-choice.tsx`, `src/features/export/ui/composites/profile-list.tsx`, `src/shared/lib/export-api.ts` | à modifier (créés par US-039) | assemblage |
| `src-tauri/tests/export_profiles.rs`, `src-tauri/tests/export_weight_limit.rs` | à créer | tests d'intégration |
| `docs/technical.md` | à modifier | nouveau fichier de données |

Classes et patrons de conception : `ExportProfileBook` (carnet, porte les règles de nom et de nombre) · `ExportProfileName` (valeur) · `WeightLimit` (valeur) · `ExportProfilesStore` (Repository).

### Cas limites et états à couvrir

| Cas | Ce que vit la personne | Tâche | Preuve |
|---|---|---|---|
| `export-profiles.json` abîmé ou modifié à la main | fichier mis de côté, profils fournis toujours là ; une entrée invalide est ignorée seule | T101 | test d'intégration |
| Nom réservé de Windows (« CON ») | accepté : il n'est qu'une partie du nom de la vidéo | T101 | test d'intégration |
| Double clic sur « Enregistrer ce profil » | un seul profil ; le second essai dit que le nom est déjà pris | T101 | règle d'unicité |
| 20 profils personnels | la liste défile, « Exporter » reste visible | T101 | @manuel |
| Profil supprimé pendant son export | l'export continue avec les réglages déjà lus | T102 | @manuel |
| Export au-dessus de la limite après la seconde passe | nouvel essai plus léger, 3 au plus, puis message ; aucun fichier livré | T103 | test d'intégration US-040-4 |
| Vidéo déjà plus légère que la limite | exportée sous la limite, sans être gonflée | T103 | test d'intégration |
| Annulation pendant la première passe | export et journaux de passe effacés | T103 | test d'intégration |

## Tâches

> US terminée quand : le créateur enregistre, retrouve, met à jour, renomme et supprime ses profils dans la fenêtre d'export, et une limite de poids est toujours respectée ou refusée.

- [x] **T101 – Personnaliser un profil et l'enregistrer** · US-040
  - Objectif : « Personnaliser » ouvre les réglages sous la liste ; le créateur exporte une fois avec, ou les enregistre sous un nom et les retrouve aux exports suivants.
  - Dépend de : T100
  - Fichiers : à créer : `src-tauri/src/features/export/domain/export_profile_book.rs`, `src-tauri/src/features/export/domain/profile_settings.rs`, `src-tauri/src/features/export/infrastructure/export_profiles_store.rs`, `src-tauri/src/features/export/infrastructure/export_profile_commands.rs`, `src/features/export/ui/containers/use-profile-editor.ts`, `src/features/export/ui/composites/profile-settings.tsx`, `src-tauri/tests/export_profiles.rs` · à modifier : `src-tauri/src/features/export/domain/export_profile.rs`, `src-tauri/src/features/export/domain/ffmpeg_arguments.rs`, `src-tauri/src/features/export/infrastructure/export_commands.rs`, `src-tauri/src/lib.rs`, `src/features/export/ui/containers/export-choice.tsx`, `src/features/export/ui/composites/profile-list.tsx`, `src/shared/lib/export-api.ts`, `docs/technical.md`
  - Vérification : US-040 critère 1 – « YouTube » passé en 720p, enregistré sous « Formation interne », proposé après une relance · critère 2 – nom vide ou déjà pris : message, rien d'écrasé
  - Tests : « Nom refusé : un message, rien d'écrasé », « 20 profils personnels : le 21e est refusé » (intégration) ; "« YouTube » réduit à 720p et enregistré : « Formation interne » est proposé", « Wouzz relancé : le profil est toujours là », « Export avec un profil personnel : la vidéo porte son nom », « Réglages non enregistrés : ils servent une seule fois » (@manuel)
  - Attention : 20 profils **personnels**, contre 19 pour les préréglages. Regarder l'écran dans un navigateur avec un faux cœur Tauri avant de rendre la main.

- [x] **T102 – Mettre à jour, renommer et supprimer un profil personnel** · US-040
  - Objectif : un profil personnel se met à jour, se renomme dans la liste et se supprime après confirmation ; un profil fourni ne propose rien de tout cela.
  - Dépend de : T101
  - Fichiers : à créer : `src/features/export/ui/composites/profile-row.tsx`, `src/features/export/ui/containers/use-profiles.ts` · à modifier : `src-tauri/src/features/export/domain/export_profile_book.rs`, `src-tauri/src/features/export/infrastructure/export_commands.rs`, `src-tauri/src/lib.rs`, `src/features/export/ui/composites/profile-list.tsx`, `src/features/export/ui/containers/export-choice.tsx`, `src/shared/lib/export-api.ts`, `src-tauri/tests/export_profiles.rs`
  - Vérification : US-040 critère 3 – « YouTube » ne se renomme ni ne se supprime ; « Intranet » supprimé après confirmation, ses vidéos restent
  - Tests : "« YouTube » : ni suppression ni modification", "Dernier profil utilisé supprimé : « YouTube » est présélectionné" (US-040-3, intégration) ; "« Mettre à jour » : le profil garde les nouveaux réglages", "« Formation interne » renommé « Intranet » : la liste suit", « Suppression confirmée : le profil disparaît, les vidéos restent » (@manuel)
  - Attention : renommer le dernier profil utilisé garde sa présélection.

- [x] **T103 – Exporter sous une limite de poids** · US-040
  - Objectif : « Taille maximale » exporte sous la limite saisie en Mo, préremplie la fois suivante ; un profil personnel peut porter une limite.
  - Dépend de : T102
  - Fichiers : à créer : `src-tauri/src/features/export/domain/weight_limit.rs`, `src-tauri/src/features/export/infrastructure/limited_export.rs`, `src-tauri/src/features/export/infrastructure/encode_run.rs`, `src-tauri/src/features/export/infrastructure/pass_logs.rs`, `src/features/export/ui/composites/weight-limit-input.tsx`, `src/features/export/ui/containers/use-weight-limit.ts`, `src/features/export/ui/containers/use-choice-window.ts`, `src-tauri/tests/export_weight_limit.rs` · à modifier : `src-tauri/src/features/export/domain/export_profile.rs`, `src-tauri/src/features/export/domain/ffmpeg_arguments.rs`, `src-tauri/src/features/export/infrastructure/export_video.rs`, `src-tauri/src/features/export/infrastructure/export_commands.rs`, `src-tauri/src/features/settings/domain/settings.rs`, `src/features/export/ui/composites/profile-settings.tsx`, `src/features/export/ui/composites/profile-list.tsx`, `src/features/export/ui/containers/export-choice.tsx`, `src/shared/lib/export-api.ts`
  - Vérification : US-040 critère 4 – 25 Mo : le fichier pèse 25 000 000 octets au plus ; 1 Mo pour une longue vidéo : refus avant l'export, aucun fichier
  - Tests : « Limite de 25 Mo : le fichier pèse 25 Mo au plus », « Limite trop basse : refusée avant l'export » (intégration) ; « Limite mal saisie : un message, l'export ne part pas », « Dernière limite de 25 Mo : elle est préremplie » (@manuel)
  - Attention : ne pas employer `-fs`, qui coupe la vidéo et peut dépasser la limite. L'avancement couvre les deux passes (0 à 50 %, puis 50 à 99 %) ; un nouvel essai ne le fait pas reculer. Journaux de passe propres à chaque export, effacés à la fin.

## Ajouts proposés par Pulse

| Détail | Proposition | Pourquoi ça compte | Tâche | Décision |
|---|---|---|---|---|
| Profil de départ | Un profil personnel garde les réglages propres au profil fourni dont il part | Une copie de « YouTube » reste conforme aux conseils de YouTube | T101 | accepté |

## Choix faits par Pulse

- T101 · Des réglages ajustés mais non enregistrés donnent une vidéo au nom du profil choisi (« (Léger) ») · Autre possibilité : ajouter « personnalisé » au nom · Raison : la spec n'en dit rien, et le nom reste court · ✅ gardé par la personne (2026-12-22)
- T101 · « Réseaux sociaux » personnalisé passe au cran de qualité juste au-dessus du sien · Autre possibilité : une jauge à 15 crans · Raison : huit crans restent lisibles, et l'écart va vers plus de netteté · ✅ gardé par la personne (2026-12-22)
- T101 · Un profil peut s'appeler « sous-titres » · Autre possibilité : refuser ce nom · Raison : Wouzz retrouve la version sous-titrée par son emplacement, pas par son nom ; aucun fichier n'est écrasé · ✅ gardé par la personne (2026-12-22)
- T101 · La fenêtre d'export passe de 580 à 800 px de haut (860 avec le choix de la vidéo), bornée à l'écran · Autre possibilité : garder la hauteur, avec défilement · Raison : les réglages se voient sous la liste · ✅ gardé par la personne (2026-12-22)
- T102 · « Mettre à jour » n'apparaît que si les réglages d'un profil personnel ont changé · Autre possibilité : le montrer toujours · Raison : même règle que pour les préréglages · ✅ gardé par la personne (2026-12-22)
- T102 · Supprimer le dernier profil utilisé redonne « YouTube », même si un profil du même nom est recréé ensuite · Autre possibilité : reprendre le profil recréé · Raison : ce n'est plus le même profil · ✅ gardé par la personne (2026-12-22)
- T103 · Une limite de poids s'enregistre dans un profil personnel en partant de « Taille maximale », pas en personnalisant un autre profil · Autre possibilité : proposer « qualité » ou « limite » pour chaque profil · Raison : un réglage de moins à comprendre dans la fenêtre · ✅ gardé par la personne (2026-12-22)
- T103 · Une vidéo déjà légère n'est pas alourdie jusqu'à la limite · Autre possibilité : employer toute la place permise · Raison : le poids en plus n'améliorerait pas l'image · ✅ gardé par la personne (2026-12-22)

## Points d'attention

| Risque | Tâche | Ce qu'on prévoit |
|---|---|---|
| Le son « élevée » ne s'entend pas : la voix est enregistrée à 96 kbit/s | T101 | limite connue ; prendra son sens avec l'US du son plus riche, notée au PRD |
| Un export avec limite dure à peu près deux fois plus longtemps | T103 | deux passes nécessaires ; l'avancement le montre |
| Plancher de débit mal choisi (vidéo illisible acceptée, ou refus trop strict) | T103 | le mesurer sur de vrais enregistrements et noter la valeur retenue |

## Journal

> Une ligne par événement (règles de réalisation) : tâche enregistrée, plan validé ou modifié, correction, annulation, test groupé. La remarque est obligatoire pour un mode autonome, un test reporté ou non concluant, une relecture absente ou un constat laissé sans correction.

| Date | Tâche | Commit | Remarque (écart, limite connue, idée pour plus tard) |
|---|---|---|---|
| 2026-12-22 | — | — | plan validé |
| 2026-12-22 | T101 | feat(T101): permet de personnaliser un profil d'export et de l'enregistrer | mode autonome · test reporté · rythme rapide · relecture de l'US à la fin · aucun test n'exporte réellement avec un profil personnel ; hauteur de la fenêtre à voir sur un petit écran |
| 2026-12-22 | T102 | feat(T102): permet de mettre à jour, renommer et supprimer un profil d'export | mode autonome · test reporté · rythme rapide · relecture de l'US à la fin · suppression pendant un export vérifiée à la lecture du code seulement |
| 2026-12-22 | T103 | feat(T103): exporte sous une limite de poids choisie | mode autonome · test reporté · rythme rapide · relecture de l'US à la fin · à corriger avec la relecture : limite trop basse refusée dans la fenêtre de fin, sans garder la saisie · limites : planchers de débit jamais mesurés sur un vrai enregistrement ; avancement figé à 99 % pendant un nouvel essai |
| 2026-12-22 | US-040 | fix(US-040): garde la saisie quand la limite est refusée | corrections de la relecture et de l'audit · mode autonome · test reporté · limite : nouveau choix après refus jamais essayé dans l'app réelle |
| 2026-12-22 | US-040 | docs: résultat du test groupé de US-039 et US-040 | test groupé concluant |
