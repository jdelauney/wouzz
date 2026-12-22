# Plan – Wouzz – US-041 Savoir qu'une nouvelle version existe

> Produit par `/pulse:plan` (dans `/pulse:spirc`) le 2026-12-22 à partir de `SPEC-US-041-savoir-qu-une-nouvelle-version-existe.md` (même dossier, verrouillée) et de `docs/technical.md`.
> La spec dit **ce que** l'utilisateur obtient ; ce plan décide **comment** le construire (« Conception technique »), puis le découpe en tâches.
> Un plan par spec, donc par user story. Numéros de tâche uniques dans tout le projet : ce plan reprend après T103 (US-040).
> Statuts : `[ ]` à faire · `[~]` en cours · `[x]` terminé : c'est le tableau de suivi des tâches.
> Une tâche qui attend une décision de la personne porte la sous-ligne facultative `En pause : Q<n> (votre décision)`.

## Vue d'ensemble

- **US** : US-041 – Savoir qu'une nouvelle version existe · **Groupe** : Régler et mémoriser · **Priorité** : Essentiel
- **Tâches** : 3 (T104 à T106)
- **S'appuie sur** : US-016 et US-027 (terminées)
- **Statut** : validé le 2026-12-22
- **Envoi** : branche principale (choisi le 2026-12-22 ; dossier à part, rassemblé après le test groupé)
- **En parallèle avec** : aucune au sens strict : US-039 et US-040 modifient aussi `lib.rs`, `settings.rs` et `docs/technical.md`. Réalisée quand même dans un dossier à part, à votre demande ; ces fichiers se rapprochent à la fusion.

## Ordre des tâches

```mermaid
flowchart LR
    T104[T104 – Annonce dans le panneau] --> T105[T105 – Rubrique « À propos »]
    T105 --> T106[T106 – Désactiver au lancement]
```

## Avant de commencer

- Rien à créer ni à obtenir : l'adresse publique de GitHub répond sans compte ni jeton (essayée le 2026-12-22 : code 200, 4 Ko, `tag_name` « v0.2.0 »).
- Une seule compilation à la fois sur ce disque : attendre que la session de US-039 ne compile pas.

## Conception technique

> D'après « Pile retenue », « Organisation des fichiers », « Données et contrôle d'accès » et « Secrets et variables d'environnement » de `docs/technical.md`.

### Pile et services

| Élément | Choix | Pourquoi (en une phrase) |
|---|---|---|
| Pile | Rust + Tauri 2 (cœur), React (panneau, Réglages) ; aucune bibliothèque ajoutée | Tout est déjà là : `WinHttpSource` (HTTPS), `serde_json`, `tauri-plugin-opener` (`open_url`). |
| Comparaison des versions | petit type `AppVersion` (trois nombres), dans `domain/` | Wouzz publie toujours « vX.Y.Z » ; `semver` serait une dépendance directe de plus. |
| Données | un choix ajouté aux réglages (`settings.json`) ; le résultat reste en mémoire | Même mécanisme que `captions_enabled`. |
| Services externes | API publique de GitHub, en lecture : `GET https://api.github.com/repos/jdelauney/wouzz/releases/latest` | Elle ne renvoie ni brouillon ni préversion ; 60 demandes par heure et par adresse IP suffisent. |

La demande part du cœur, sur un fil à part : la CSP interdit toute adresse extérieure aux pages, et WinHTTP peut attendre 30 s.

### Écrans

| Écran de la spec | Adresse | Public ou réservé | Référencement (écran public) |
|---|---|---|---|
| Le panneau de l'icône | fenêtre `panel` | réservé (créateur, exclu de la capture) | sans objet |
| La rubrique « À propos » | fenêtre `settings`, 13e et dernière rubrique | réservé (créateur, exclue de la capture) | sans objet |

- **Panneau** : une ligne discrète avec un lien, en bas du panneau, juste au-dessus de « Prompteur », « Réglages » et « Quitter » ; la fenêtre grandit d'elle-même (`useFitHeight`).
- **« À propos »** : une rubrique simple, comme les autres ; `SwitchField` et `Button` existants ; résultat annoncé par `role="status"`, échec par `role="alert"`.

Maquette : aucune · Design : `docs/design.md`

### Données

#### Mise à jour

**Stockée** : le choix dans `%APPDATA%\Wouzz\settings.json` ; le reste en mémoire

| Champ | Type | Obligatoire | Contrainte |
|---|---|---|---|
| `check_updates_at_startup` | booléen | non | absent d'un ancien fichier : `true` ; la version du format reste 1 |
| Version installée | `AppVersion` | oui | `package_info().version` |
| État | énumération | oui | `Idle` · `Checking` · `UpToDate` · `Available(version)` · `Failed` |

**Contrôle d'accès vérifié** : sans objet (données d'une seule personne, sur son PC) ; chaque commande vérifie la fenêtre appelante

### Où chaque règle est vérifiée

| Règle de la spec | Où (base / serveur ; navigateur en plus) |
|---|---|
| Rien n'est téléchargé ni installé | cœur : seule la page de la version s'ouvre, dans le navigateur |
| Annoncer seulement une version plus récente | cœur : `AppVersion`, comparaison nombre par nombre |
| Vérifier au lancement sauf si désactivé | cœur : lecture du réglage avant toute demande |
| Échec au lancement silencieux | cœur : l'échec d'une vérification de lancement remet l'état à `Idle` |
| Aucune donnée du créateur envoyée | cœur : adresse fixe du code, aucun en-tête ajouté, agent « Wouzz » seul |
| Jamais dans une vidéo | fenêtres déjà exclues de la capture |

### Sécurité

- **Secrets** : aucun
- **Formulaires** : aucun
- **Checklist** : S5 (adresse appelée fixe ; adresse ouverte construite par le cœur à partir des trois nombres lus, jamais reprise de la réponse, car `open_url` accepte n'importe quelle chaîne), S8 (aucune dépendance ajoutée), S9 (aucune donnée envoyée), S11 (message simple, détail au journal)
- Réponse limitée à 256 Ko par la lecture bloc à bloc, au-delà : échec.

### Arbitrages

- **Ce que ce changement peut casser** : la hauteur des Réglages (680 → 728 px, pour garder tout le menu visible sans défilement, décision du 2026-12-19) ; sur un écran moins haut, le menu défile comme aujourd'hui. Les anciens `settings.json` doivent rester lisibles (test). Le lancement ne doit pas attendre le réseau.
- **Autre façon envisagée** : le module de mise à jour de Tauri, qui installe tout seul ; écarté avec vous (clé de signature à garder, fichier à publier à chaque version), noté « En attente » dans le PRD.
- **Client HTTPS** : `WinHttpSource` est repris depuis `captions` sans être déplacé, car T99 (US-039) prévoit de le partager ; seul l'import s'ajustera à la fusion.

### Fichiers

| Fichier | À créer / à modifier | Rôle |
|---|---|---|
| `src-tauri/src/features/updates/mod.rs` | à créer | Module et service : état, une seule vérification à la fois |
| `src-tauri/src/features/updates/domain/app_version.rs` | à créer | Lire « v0.3.0 », comparer |
| `src-tauri/src/features/updates/domain/update_status.rs` | à créer | Les états et leur calcul |
| `src-tauri/src/features/updates/infrastructure/github_release.rs` | à créer | Lire la dernière version (corps borné, `tag_name` seul) |
| `src-tauri/src/features/updates/infrastructure/update_commands.rs` | à créer | Commandes et événement, fenêtre appelante vérifiée |
| `src-tauri/tests/update_check.rs` | à créer | Scénarios contre un serveur local |
| `src-tauri/src/lib.rs` | à modifier | Module, vérification au lancement, commandes |
| `src-tauri/src/features/settings/domain/settings.rs` | à modifier | `check_updates_at_startup` |
| `src-tauri/src/features/settings/mod.rs` | à modifier | Lire et écrire ce choix |
| `src-tauri/src/features/settings/infrastructure/settings_window.rs` | à modifier | Hauteur 728 et son test |
| `src/shared/lib/updates-api.ts` | à créer | Appels au cœur et écoute |
| `src/features/panel/ui/containers/update-notice.tsx` | à créer | La ligne du panneau |
| `src/features/panel/ui/containers/panel.tsx` | à modifier | Placer la ligne |
| `src/features/settings/ui/containers/about-pane.tsx` | à créer | La rubrique « À propos » |
| `src/features/settings/ui/categories.ts` | à modifier | 13e rubrique |
| `src/features/settings/ui/containers/settings.tsx` | à modifier | Rendu de la rubrique |
| `src/features/settings/ui/containers/settings.test.tsx` | à modifier | Treize rubriques |
| `README.md`, `docs/technical.md`, `docs/prd.md`, `aidd_docs/memory/project.md` | à modifier | L'accès à GitHub noté comme exception |

Classes et patrons de conception : `AppVersion` (valeur) · `UpdateStatus` (états) · `UpdateService` (cas d'usage, reçoit sa source de version par le constructeur) · `GithubRelease` (adaptateur, au-dessus de `ModelSource`)

### Cas limites et états à couvrir

| Cas | Ce que vit la personne | Tâche | Preuve |
|---|---|---|---|
| Version 0.10.0 publiée, 0.9.0 installée | « Version 0.10.0 disponible » | T104 | @integration US-041-2 |
| Version installée plus récente que la publiée | « Wouzz est à jour » | T104 | @integration US-041-2 |
| Réponse illisible, trop grosse, ou refus de GitHub (limite atteinte) | au lancement : rien ; à la demande : le message d'échec | T104, T105 | @integration US-041-3 |
| Lancement sans connexion | rien de changé, aucun retard | T104 | @manuel |
| Deux clics rapides sur « Vérifier », ou clic pendant la vérification du lancement | une seule vérification ; « Vérification… », bouton inactif | T105 | test du service |
| Panneau ouvert avant la fin de la vérification | la ligne apparaît dès le résultat | T104 | @manuel |
| Échec d'une demande après une annonce | le message d'échec s'affiche dans « À propos » ; l'annonce revient à la prochaine vérification réussie | T105 | @manuel |
| Réglages écrits par une version précédente | rien de perdu, vérification active | T106 | test de `settings.rs` |

## Tâches

> US terminée quand : après un lancement, le créateur voit dans le panneau qu'une version plus récente existe et ouvre sa page d'un clic ; dans « À propos », il lit sa version, vérifie à la demande et peut couper la vérification au lancement.

- [x] **T104 – Annoncer la nouvelle version dans le panneau** · US-041
  - Objectif : au lancement, Wouzz vérifie sans rien retarder ; si une version plus récente existe, le panneau montre « Version 0.3.0 disponible » et ouvre sa page de téléchargement.
  - Dépend de : —
  - Fichiers : à créer : `src-tauri/src/features/updates/mod.rs`, `src-tauri/src/features/updates/domain/app_version.rs`, `src-tauri/src/features/updates/domain/update_status.rs`, `src-tauri/src/features/updates/infrastructure/github_release.rs`, `src-tauri/src/features/updates/infrastructure/update_commands.rs`, `src-tauri/tests/update_check.rs`, `src/shared/lib/updates-api.ts`, `src/features/panel/ui/containers/update-notice.tsx` · à modifier : `src-tauri/src/lib.rs`, `src/features/panel/ui/containers/panel.tsx`, `src/features/panel/ui/containers/panel.test.tsx` · écart justifié : plus de 3 fichiers, car c'est la première tranche visible d'un module neuf ; `panel.test.tsx` reçoit le faux cœur des mises à jour
  - Vérification : US-041 critères 1 et 3 – `WOUZZ_DEV_INSTALLED_VERSION=0.1.0` puis lancement : le panneau annonce la version publiée (0.2.0) et le clic ouvre sa page ; sans connexion : aucun message.
  - Tests : « Version plus récente publiée : elle est annoncée avec sa page de téléchargement » (integration, US-041-1) ; « Comparaison de la version installée et de la version publiée » (integration, US-041-2) ; « Réponse illisible : la vérification échoue proprement » (integration, US-041-3).
  - Attention : adresse ouverte construite par le cœur ; corps borné ; l'événement s'écoute avant la lecture de l'état ; la variable de développement est compilée en debug seulement.

- [x] **T105 – Vérifier à la demande dans « À propos »** · US-041
  - Objectif : une rubrique « À propos » montre la version installée, vérifie à la demande et répond toujours clairement, avec le lien si une version existe.
  - Dépend de : T104
  - Fichiers : à créer : `src/features/settings/ui/containers/about-pane.tsx`, `src/features/settings/ui/sections/about-section.tsx` (présentation séparée, comme les autres rubriques) · à modifier : `src-tauri/tests/update_check.rs`, `src/features/settings/ui/categories.ts`, `src/features/settings/ui/containers/settings.tsx`, `src/features/settings/ui/containers/settings.test.tsx`, `src-tauri/src/features/settings/infrastructure/settings_window.rs`, `src-tauri/src/features/updates/mod.rs`, `src-tauri/src/features/updates/infrastructure/update_commands.rs`, `src-tauri/src/lib.rs`, `src/shared/lib/updates-api.ts`
  - Vérification : US-041 critères 1, 2 et 3 – « Vérifier les mises à jour » donne « Wouzz est à jour », la version disponible avec son lien, ou « Impossible de vérifier les mises à jour. Vérifiez votre connexion, puis réessayez. » ; les treize rubriques se voient sans défilement.
  - Tests : treize rubriques (`settings.test.tsx`) ; hauteur 728 (`settings_window.rs`) ; une seule vérification à la fois (service) ; le reste est `@manuel`.
  - Attention : commande `async` ; pendant un enregistrement, la rubrique suit la règle des autres (aucun réglage proposé).

- [x] **T106 – Désactiver la vérification au lancement** · US-041
  - Objectif : un interrupteur « Vérifier les mises à jour au lancement », actif au départ et gardé d'un lancement à l'autre, avec sa phrase sur l'accès à Internet ; les documents du projet disent la même chose.
  - Dépend de : T105
  - Fichiers : à créer : `src/features/settings/ui/containers/use-startup-check.ts` · à modifier : `src-tauri/tests/settings_store.rs`, `src-tauri/src/features/settings/infrastructure/appearance_commands.rs` (contrôle de la fenêtre partagé), `src/features/settings/ui/composites/switch-field.tsx` (phrase sous l'interrupteur), `src/features/settings/ui/sections/about-section.tsx`, `src/features/settings/ui/containers/settings.test.tsx`, `src-tauri/src/features/settings/domain/settings.rs`, `src-tauri/src/features/settings/mod.rs`, `src-tauri/src/features/updates/infrastructure/update_commands.rs`, `src-tauri/src/lib.rs`, `src/shared/lib/updates-api.ts`, `src/features/settings/ui/containers/about-pane.tsx`, `README.md`, `docs/technical.md`, `docs/prd.md`, `aidd_docs/memory/project.md`
  - Vérification : US-041 critère 4 – interrupteur coupé, Wouzz relancé avec une ancienne version simulée : le panneau n'annonce rien ; « Vérifier les mises à jour » marche toujours.
  - Tests : ancien fichier de réglages sans ce choix : vérification active ; choix coupé relu après relance (`settings.rs`, `src-tauri/tests/settings_store.rs`).
  - Attention : premier réglage actif par défaut du projet : `#[serde(default = "…")]` obligatoire, sinon un ancien fichier le lirait coupé.

## Ajouts proposés par Pulse

| Détail | Proposition | Pourquoi ça compte | Tâche | Décision |
|---|---|---|---|---|
| Simuler une ancienne version | variable `WOUZZ_DEV_INSTALLED_VERSION`, en développement seulement, absente de l'installeur | sans elle, l'annonce ne peut pas se tester avant la prochaine publication | T104 | accepté |
| Hauteur des Réglages | 728 px au lieu de 680 | garder tout le menu visible, comme vous l'avez demandé le 2026-12-19 | T105 | accepté |
| Adresse ouverte | construite par Wouzz, jamais reprise de la réponse de GitHub | une réponse falsifiée ne peut pas faire ouvrir autre chose | T104 | exigé par la sécurité |

## Choix faits par Pulse

- T105 · libellé « Version installée » devant le numéro · Autre possibilité : « Wouzz 0.2.0 » seul · Raison : la spec ne fixe pas le libellé, celui-ci suit les autres rubriques.
- T106 · message « Ce réglage n'a pas pu être enregistré. » si le fichier ne s'écrit pas · Autre possibilité : le message des autres rubriques (« Le réglage est appliqué, mais… ») · Raison : ici, l'interrupteur revient à sa vraie valeur, donc rien n'est appliqué.

## Points d'attention

| Risque | Tâche | Ce qu'on prévoit |
|---|---|---|
| Conflits avec US-039 et US-040 (`lib.rs`, `settings.rs`, `docs/technical.md`, client HTTPS déplacé par T99) | toutes | dossier à part ; fusion après le test groupé, puis suite complète relancée |
| Deux compilations en même temps (disque SATA) | toutes | vérifier les `cargo.exe` en cours avant chaque lancement ; `-j 3`, `--test-threads=3` |
| Les versions déjà installées (0.2.0 et avant) n'ont pas cette fonction | — | elles n'annonceront rien : l'annonce servira à partir de la version qui la contient |

## Journal

> Une ligne par événement (règles de réalisation).

| Date | Tâche | Commit | Remarque (écart, limite connue, idée pour plus tard) |
|---|---|---|---|
| 2026-12-22 | — | — | plan validé |
| 2026-12-22 | T104 | feat(T104): annonce une nouvelle version dans le panneau | rythme rapide · relecture de l'US à la fin · mode autonome · test reporté · compilé et testé avec T105 et T106 ensemble |
| 2026-12-22 | T105 | feat(T105): vérifie les mises à jour depuis « À propos » | rythme rapide · relecture de l'US à la fin · mode autonome · test reporté · écart : `about-section.tsx` créé, présentation séparée |
| 2026-12-22 | T106 | feat(T106): permet de couper la vérification au lancement | rythme rapide · relecture de l'US à la fin · mode autonome · test reporté · écart : `CLAUDE.md` mis à jour à la demande de la personne ; tests et commentaire issus de la relecture inclus |
| 2026-12-22 | — | — | audit de sécurité de fin : bon, 0 bloquant, 0 corrigé · `aidd_docs/securite/2026-12-22-US-041.md` |
| 2026-12-22 | — | — | test groupé déclaré concluant avant l'ouverture de Wouzz, critère 3 à confirmer · limite connue : test instable « Échap pendant la capture » (`shortcuts-pane.test.tsx`), hors de cette US |
