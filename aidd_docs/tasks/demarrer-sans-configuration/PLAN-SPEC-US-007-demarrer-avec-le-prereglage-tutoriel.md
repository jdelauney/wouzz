# Plan – Wouzz – US-007 Démarrer avec le préréglage « Tutoriel »

> Produit par `/pulse:plan` le 2026-12-06 à partir de `SPEC-US-007-demarrer-avec-le-prereglage-tutoriel.md` (même dossier, verrouillée) et de `docs/technical.md`.
> La spec dit **ce que** l'utilisateur obtient ; ce plan décide **comment** le construire (« Conception technique »), puis le découpe en tâches.
> Un plan par spec, donc par user story. Numéros de tâche uniques dans tout le projet : ce plan reprend après le plus grand `Tn` des autres plans de `aidd_docs/tasks/`.
> La tâche « Mettre en ligne la première version » figure uniquement dans le plan de la **dernière US Indispensable du parcours** (`docs/user-stories.md`).
> Statuts : `[ ]` à faire · `[~]` en cours · `[x]` terminé : c'est le tableau de suivi des tâches.
> Une tâche qui attend une décision de la personne porte la sous-ligne facultative `En pause : Q<n> (votre décision)`.
> Chaque tâche est petite (une seule chose visible à tester) et livre de la valeur (découpage vertical).

## Vue d'ensemble

- **US** : US-007 – Démarrer avec le préréglage « Tutoriel » · **Groupe** : Démarrer sans configuration · **Priorité** : Indispensable
- **Tâches** : 3 (T17 à T19)
- **S'appuie sur** : US-001 à US-003 (effets, icône), US-004 (enregistrement 1080p, T10), US-005 (micro, T14 et T15)
- **Statut** : validé
- **Envoi** : local
- **En parallèle avec** : aucune

## Ordre des tâches

```mermaid
flowchart LR
    T17[T17 – Réglages mémorisés, Tutoriel actif] --> T18[T18 – Accueil en 2 étapes]
    T18 --> T19[T19 – Jauge et états du micro]
```

## Avant de commencer

- rien

## Conception technique

> D'après « Pile retenue », « Organisation des fichiers », « Données et contrôle d'accès » et « Secrets et variables d'environnement » de `docs/technical.md` : y renvoyer plutôt que les recopier.

### Pile et services

| Élément | Choix | Pourquoi (en une phrase) |
|---|---|---|
| Réglages mémorisés | fichier JSON `%APPDATA%\Wouzz\settings.json`, lu et écrit par `serde` / `serde_json` (déjà dans `Cargo.toml`) | « Données et contrôle d'accès » de `docs/technical.md` ; aucune bibliothèque en plus. |
| Écriture sûre | écriture dans un fichier temporaire, puis remplacement | Un arrêt brutal ne laisse jamais un fichier à moitié écrit. |
| Accueil | fenêtre de contrôle React `onboarding` (`src/app/onboarding/`), protégée de la capture | « Organisation des fichiers » ; maquette retenue. |
| Jauge du micro | niveau de crête lu sur le `Microphone` de T14, envoyé à l'accueil par événement Tauri, 20 fois par seconde | Même micro et même code que l'enregistrement ; rien n'est gardé. |
| Paramètres du micro | `ms-settings:privacy-microphone` (T15) | Déjà prévu dans US-005. |
| Services externes | aucun | 100 % local. |

### Écrans

| Écran de la spec | Adresse | Public ou réservé | Référencement (écran public) |
|---|---|---|---|
| Accueil – étape 1 : le préréglage | fenêtre Tauri `onboarding`, étape 1 (sans objet) | réservé | sans objet |
| Accueil – étape 2 : le micro | fenêtre Tauri `onboarding`, étape 2 (sans objet) | réservé | sans objet |

Maquette : `docs/design/maquettes/US-007-demarrer-avec-le-prereglage-tutoriel/retenue/` (v1 « Assistant pas à pas ») · Design : `docs/design.md`

Motifs (`ui/motifs.md`) : assistant en étapes (indicateur « 1 / 2 », bouton principal à droite, « Précédent » en bouton texte) ; états vide, chargement, erreur.

### Données

#### Réglages

**Stockée** : `%APPDATA%\Wouzz\settings.json`

| Champ | Type | Obligatoire | Contrainte |
|---|---|---|---|
| `version` | entier | oui | 1 |
| `onboarding_done` | booléen | oui | faux par défaut ; vrai après « Terminer » seulement |
| `active_preset` | texte | oui | « Tutoriel » (seule valeur de cette version) |

#### Préréglage « Tutoriel »

**Stockée** : dans le code (fourni avec Wouzz, jamais supprimé)

| Champ | Type | Obligatoire | Contrainte |
|---|---|---|---|
| anneau, effets de clic, affichage des touches, micro | booléens | oui | tous actifs |
| qualité | 1080p, 30 i/s | oui | celle de T10 |

**Contrôle d'accès vérifié** : sans objet (dossier de réglages du compte Windows du créateur)

### Où chaque règle est vérifiée

| Règle de la spec | Où (base / serveur ; navigateur en plus) |
|---|---|
| « Tutoriel » active anneau, clics, touches, micro, en 1080p | cœur Rust, domaine `presets` : appliqué au démarrage |
| L'accueil ne s'affiche qu'une fois | cœur Rust : `onboarding_done` lu au lancement, écrit seulement par « Terminer » |
| Réglages illisibles : repartir sur « Tutoriel » sans planter | cœur Rust, domaine `settings` : tout fichier absent ou invalide donne les réglages par défaut (accueil compris) |
| Fermer l'accueil avant « Terminer » ferme Wouzz | cœur Rust (fermeture de la fenêtre `onboarding` = quitter, sans écrire `onboarding_done`) |
| Accès au micro refusé : Wouzz fonctionne sans voix | cœur Rust (état du micro de T15) |

### Sécurité

- **Secrets** : aucun
- **Formulaires** : aucun (choix seulement)
- **Checklist** : S1 ; S8 (aucune nouvelle bibliothèque) ; S9 (les réglages ne gardent rien de la personne ; le nom du micro est affiché, jamais écrit ; la jauge n'enregistre rien) ; S10 (fichier de réglages lu sans confiance : valeur inconnue = défaut) ; règle propre au projet : l'accueil n'apparaît jamais dans une vidéo

### Arbitrages

- **Ce que ce changement peut casser** : le démarrage de Wouzz (lecture des réglages avant les effets) ; vérifié par les tests d'intégration de T17.
- **Autre façon envisagée** : `tauri-plugin-store` pour les réglages ; écartée : une bibliothèque de plus pour trois champs, et la règle « fichier abîmé = Tutoriel » se contrôle mieux à la main.

### Fichiers

Organisation générale : voir « Organisation des fichiers » dans `docs/technical.md`.

| Fichier | À créer / à modifier | Rôle |
|---|---|---|
| `src-tauri/src/features/settings/mod.rs` | à créer | module des réglages |
| `src-tauri/src/features/settings/domain/presets.rs` | à créer | le préréglage « Tutoriel » |
| `src-tauri/src/features/settings/infrastructure/settings_store.rs` | à créer | lecture tolérante, écriture sûre de `settings.json` |
| `src-tauri/tests/settings_store.rs` | à créer | tests d'intégration |
| `src-tauri/src/lib.rs` | à modifier | au lancement : accueil ou effets directement ; commandes de l'accueil |
| `src/app/onboarding/onboarding.tsx` | à créer | les deux étapes, « Suivant », « Précédent », « Terminer » |
| `src/app/onboarding/mic-check.tsx` | à créer | l'étape 2 : jauge, aucun micro, vérification, accès refusé |
| `src/main.tsx` | à modifier | fenêtre `onboarding` |
| `src-tauri/src/features/recording/infrastructure/microphone.rs` | à modifier | niveau de crête pour la jauge, hors enregistrement |

Classes et patrons de conception : `Settings` (domaine, valeurs par défaut) · `SettingsStore` (trait ; fichier JSON, doublé par un dossier temporaire dans les tests) · `Preset` (le préréglage appliqué aux effets et à l'enregistrement).

### Cas limites et états à couvrir

| Cas | Ce que vit la personne | Tâche | Preuve |
|---|---|---|---|
| Fichier de réglages abîmé | Wouzz démarre avec « Tutoriel », sans planter | T17 | test d'intégration « Réglages illisibles : Wouzz repart sur « Tutoriel » sans planter » |
| Fichier de réglages absent | premier lancement : l'accueil s'affiche | T17 | test d'intégration |
| Accueil fermé à l'étape 2 | Wouzz se ferme, l'accueil revient au lancement suivant | T18 | test d'intégration « Accueil fermé avant « Terminer »… » |
| Vérification du micro en cours | roue, « Terminer » inactif quelques instants | T19 | @manuel |
| Aucun micro branché | « Aucun micro trouvé, vous pourrez enregistrer sans voix », « Terminer » actif | T19 | @manuel |
| Accès au micro refusé | explication, « Ouvrir les paramètres du micro », « Terminer » actif | T19 | @manuel |

## Tâches

> US terminée quand : au premier lancement, le créateur termine l'accueil en 2 étapes et peut enregistrer aussitôt ; aux lancements suivants, Wouzz démarre directement, « Tutoriel » actif ; avec un micro bloqué, il termine quand même et sait comment l'autoriser.

- [x] **T17 – Retrouver « Tutoriel » actif à chaque lancement, même avec des réglages abîmés** · US-007
  - Objectif : les réglages sont gardés dans `%APPDATA%\Wouzz\settings.json` ; au lancement, le préréglage « Tutoriel » est appliqué (anneau, clics, touches, micro, 1080p) ; un fichier absent ou abîmé redonne les réglages par défaut sans planter
  - Dépend de : T3, T5, T8, T10
  - Fichiers : à créer : `src-tauri/src/features/settings/mod.rs`, `src-tauri/src/features/settings/domain/presets.rs`, `src-tauri/src/features/settings/infrastructure/settings_store.rs`, `src-tauri/tests/settings_store.rs` · à modifier : `src-tauri/src/lib.rs`, `src-tauri/src/features/overlay/mod.rs`
  - Vérification : US-007 critère 2 – avec `onboarding_done` à vrai, relancer : pas d'accueil, anneau, clics et touches actifs ; remplacer le fichier par du texte quelconque : Wouzz démarre avec « Tutoriel »
  - Tests : US-007-2, « Relance après l'accueil : pas d'accueil, « Tutoriel » toujours actif », « Réglages illisibles : Wouzz repart sur « Tutoriel » sans planter » (intégration, dossier temporaire)
  - Attention : écriture par fichier temporaire puis remplacement ; jamais de `unwrap` sur la lecture du fichier

- [x] **T18 – Être accueilli en 2 étapes au premier lancement** · US-007
  - Objectif : au premier lancement, la fenêtre d'accueil montre l'étape 1 (carte « Tutoriel » déjà choisie, ce qu'elle active), « Suivant », puis l'étape 2 avec le rappel « Démarrez un enregistrement depuis l'icône près de l'horloge, ou avec Ctrl + Maj + R » et « Terminer » ; « Terminer » mémorise l'accueil et montre l'icône ; fermer l'accueil avant ferme Wouzz
  - Dépend de : T17
  - Fichiers : à créer : `src/app/onboarding/onboarding.tsx`, `src/features/onboarding/ui/` (composites, containers, sections, elements, `onboarding.css`, `step-ids.ts`), `src/shared/lib/onboarding-api.ts`, `src-tauri/src/features/settings/domain/onboarding_session.rs`, `src-tauri/src/features/settings/infrastructure/onboarding_window.rs`, `src-tauri/tests/onboarding.rs` · à modifier : `src/main.tsx`, `src-tauri/src/lib.rs`, `src-tauri/src/features/settings/mod.rs`, `src-tauri/src/features/overlay/mod.rs`, `src-tauri/src/features/recording/infrastructure/control_windows.rs`, `src-tauri/capabilities/default.json`
  - Vérification : US-007 critère 1 – supprimer `settings.json`, lancer : accueil ; « Suivant », « Terminer » : icône près de l'horloge, anneau, clics et touches actifs ; fermer l'accueil à l'étape 2 puis relancer : l'accueil revient ; reproduit `docs/design/maquettes/US-007-demarrer-avec-le-prereglage-tutoriel/retenue/` : étapes 1 et 2, indicateur « 1 / 2 », « Précédent », focus de la carte, sur 1366 × 768 à 150 % et 1920 × 1080 à 150 %
  - Tests : « Accueil fermé avant « Terminer » : Wouzz se ferme, l'accueil revient au lancement suivant » (intégration) ; « Premier lancement, « Tutoriel » choisi : prêt à enregistrer » est `@manuel`
  - Attention : la fenêtre est protégée de la capture avant d'être montrée ; la croix porte un nom accessible qui dit qu'elle ferme Wouzz

- [x] **T19 – Vérifier son micro à l'étape 2, ou savoir comment l'autoriser** · US-007
  - Objectif : à l'étape 2, le nom du micro par défaut et une jauge qui bouge quand le créateur parle ; pendant la vérification, une roue et « Terminer » inactif ; sans micro : « Aucun micro trouvé, vous pourrez enregistrer sans voix » ; accès refusé : l'explication et « Ouvrir les paramètres du micro » ; dans les deux cas, « Terminer » reste possible et Wouzz fonctionne sans voix
  - Dépend de : T18, T14, T15
  - Fichiers : à créer : `src/features/onboarding/ui/` (`sections/mic-check.tsx`, composites `mic-*`, `containers/use-mic-check.ts`, `mic-check-state.ts` et son test, `elements/action-button.tsx`), `src-tauri/src/features/recording/infrastructure/mic_level.rs`, `src-tauri/src/features/recording/infrastructure/microphone_open_error.rs`, `src-tauri/src/features/settings/infrastructure/mic_check.rs` · à modifier : `src-tauri/src/features/recording/infrastructure/microphone.rs`, `src-tauri/src/lib.rs`, `src-tauri/src/features/recording/mod.rs`, `src-tauri/src/features/recording/infrastructure/mic_warning_window.rs`, `src-tauri/src/features/settings/mod.rs`, `src-tauri/src/features/settings/infrastructure/onboarding_window.rs`, `src/shared/lib/onboarding-api.ts`, `src/features/onboarding/ui/` (accueil, pied, pictogrammes, CSS, test)
  - Vérification : US-007 critère 1 – dire « Bonjour » à l'étape 2 : la jauge bouge ; US-007 critère 3 – micro bloqué dans les paramètres de confidentialité : explication, le bouton ouvre la page du micro, « Terminer » : icône près de l'horloge, enregistrement sans voix ; reproduit les quatre états du micro de la maquette retenue (normal, vide, chargement, erreur)
  - Tests : aucun (rythme rapide : « Étape 2 : la jauge bouge quand Claire parle, et le raccourci est rappelé », « Micro bloqué par Windows pendant l'accueil : on termine quand même » sont `@manuel`)
  - Attention : le micro est fermé dès qu'on quitte l'étape 2 ; la jauge ne garde aucun son

## Ajouts proposés par Pulse

| Détail | Proposition | Pourquoi ça compte | Tâche | Décision |
|---|---|---|---|---|
| Variable de développement `WOUZZ_DEV_CAPTURE_CONTROLS=1` | lever la protection contre la capture des fenêtres de contrôle, dans les versions de debug seulement (`cfg(debug_assertions)`), pour faire des captures d'écran | les fenêtres protégées sont invisibles aux outils de capture : impossible de montrer un défaut d'affichage | examen US-007 | acceptée par la personne (2026-12-06) |

## Choix faits par Pulse

- T17 · réglages en JSON écrits à la main, sans `tauri-plugin-store` · Autre possibilité : le plugin officiel · Raison : aucune bibliothèque en plus, et contrôle exact du fichier abîmé.
- T19 · jauge rafraîchie 20 fois par seconde · Autre possibilité : 60 · Raison : assez fluide pour une voix, moins d'événements entre le cœur et la fenêtre.

## Points d'attention

| Risque | Tâche | Ce qu'on prévoit |
|---|---|---|
| Un lancement qui plante à cause d'un fichier de réglages abîmé | T17 | lecture tolérante, test d'intégration |
| Objectif « moins de 2 minutes » de l'installation au premier enregistrement (PRD) | T18 | mesuré dans la fiche de test, chronomètre en main |
| Micro gardé ouvert après l'accueil (voyant de confidentialité de Windows allumé) | T19 | fermeture du micro en quittant l'étape 2, vérifiée dans la fiche de test |

## Journal

> Une ligne par événement (règles de réalisation) : tâche enregistrée, plan validé ou modifié, correction, annulation, test groupé. La remarque est obligatoire pour un mode autonome, un test reporté ou non concluant, une relecture absente ou un constat laissé sans correction.

| Date | Tâche | Commit | Remarque (écart, limite connue, idée pour plus tard) |
|---|---|---|---|
| 2026-12-06 | — | — | plan validé |
| 2026-12-06 | T17 | (ce commit) | mode autonome · test reporté au test groupé · rythme rapide · relecture de l'US à la fin ; 5 tests d'intégration `settings_store` et 2 tests du préréglage verts ; écart de fichiers : `EffectsState::with_active` dans `overlay/mod.rs` pour appliquer le préréglage au démarrage ; petits choix : fichier de plus de 64 Kio ignoré (défaut), repli sur le dossier temporaire si `APPDATA` manque ; limite : micro et 1080p 30 i/s sont déjà ceux de « Tutoriel » dans l'enregistrement, les champs `has_microphone`, `video_height`, `frame_rate` du préréglage ne sont pas encore lus par l'enregistrement |
| 2026-12-06 | T18 | (ce commit) | mode autonome · test reporté au test groupé · rythme rapide · relecture de l'US à la fin ; 2 tests d'intégration `onboarding` et 5 vitest verts ; écarts de fichiers : rangement du front (`features/onboarding/ui`, `shared/lib/onboarding-api.ts`), règle `OnboardingSession`, création de fenêtre protégée de `control_windows.rs` partagée (`pub(crate)`), capability `onboarding` limitée au déplacement de la fenêtre ; petits choix : fenêtre de 480 px (maquette desktop : 544 px), bordure au lieu de l'ombre, accueil sur l'écran principal, Échap ne ferme pas l'accueil, écriture impossible de `settings.json` = Wouzz démarre quand même et l'accueil revient ; contrôle de la maquette à l'écran reporté à l'examen de l'US (app non lancée) ; limite : si la page de l'accueil ne se charge jamais, la fenêtre reste cachée sans icône |
| 2026-12-06 | T19 | (ce commit) | mode autonome · test reporté au test groupé · rythme rapide · relecture de l'US à la fin ; 4 tests Rust (crête) et 10 vitest (états du micro) verts ; écarts de fichiers : `src/app/onboarding/mic-check.tsx` non créé (rangement du front : code dans `features/onboarding/ui`), erreurs d'ouverture du micro déplacées dans `microphone_open_error.rs` (`microphone.rs` ramené de 304 à 255 lignes), commandes de la jauge dans `settings/infrastructure/mic_check.rs` ; petits choix : micro sans réponse en 6 s = « Aucun micro trouvé » (« Terminer » jamais bloqué), crête en dB (-50 à 0), jauge toujours vivante avec « Réduire les animations » (information, pas décoration ; seuls lissage et glissements coupés) ; contrôle de la maquette à l'écran reporté à l'examen de l'US ; limite : voyant de confidentialité éteint en quittant l'étape 2 à vérifier au test groupé |
| 2026-12-06 | — | (ce commit) | examen de l'US : constats 1 à 10 corrigés (capability `onboarding` sans écoute des événements = micro jamais trouvé ; flèche de « Suivant » sans taille et fenêtre portée à 544 px, retour du créateur ; scénarios cités ; délai de 10 s si la page ne s'affiche pas ; démarrage déplacé dans `startup.rs` ; `sync_all` ; `TempFolder` commun) ; ajout accepté : `WOUZZ_DEV_CAPTURE_CONTROLS=1` en debug seulement ; essai du créateur concluant ; un échec non reproduit (micro introuvable, accueil resté ouvert) à surveiller au test groupé |
| 2026-12-07 | — | (ce commit) | relecture de contrôle : second cycle (« Terminer » ferme toujours l'accueil, échec de fermeture journalisé et fenêtre cachée, commandes `async` ; filet de 10 s qui démarre l'icône sans sauter l'accueil ; état « Vérification du micro impossible » distinct, écoute reposée par « Vérifier de nouveau » ; centrage sur la zone de travail ; test de la protection sans `set_var`) ; tests verts |
| 2026-12-07 | — | (ce commit) | relecture de contrôle validée ; deux constats Basse corrigés (commentaire de `close_window`, micro fermé si l'étape 2 est quittée pendant « Vérifier de nouveau ») ; essai réel du créateur concluant |
| 2026-12-07 | — | (ce commit) | test groupé concluant (fiche SMOKE-TEST de l'US, app en développement) |
