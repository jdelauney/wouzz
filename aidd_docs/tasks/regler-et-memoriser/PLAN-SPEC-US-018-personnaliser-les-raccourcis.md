# Plan – Wouzz – US-018 Personnaliser les raccourcis

> Produit par `/pulse:plan` le 2026-12-07 à partir de `SPEC-US-018-personnaliser-les-raccourcis.md` (même dossier, verrouillée) et de `docs/technical.md`.
> La spec dit **ce que** l'utilisateur obtient ; ce plan décide **comment** le construire (« Conception technique »), puis le découpe en tâches.
> Un plan par spec, donc par user story. Numéros de tâche uniques dans tout le projet : ce plan reprend après le plus grand `Tn` des autres plans de `aidd_docs/tasks/`.
> La tâche « Mettre en ligne la première version » figure uniquement dans le plan de la **dernière US Indispensable du parcours** (`docs/user-stories.md`).
> Statuts : `[ ]` à faire · `[~]` en cours · `[x]` terminé : c'est le tableau de suivi des tâches.
> Une tâche qui attend une décision de la personne porte la sous-ligne facultative `En pause : Q<n> (votre décision)`.
> Chaque tâche est petite (une seule chose visible à tester) et livre de la valeur (découpage vertical).

## Vue d'ensemble

- **US** : US-018 – Personnaliser les raccourcis · **Groupe** : Régler et mémoriser · **Priorité** : Essentiel
- **Tâches** : 3 (T60 à T62)
- **S'appuie sur** : US-004 (fil du raccourci Ctrl + Maj + R), US-008 (Ctrl + Maj + S), US-009 (Ctrl + Maj + G et molette), US-010 (Ctrl + Maj + D maintenu), US-016 (fenêtre Réglages, `settings.json` versionné)
- **Statut** : validé le 2026-12-07
- **Envoi** : local
- **En parallèle avec** : aucune

## Ordre des tâches

```mermaid
flowchart LR
    T60[T60 – Attribuer un raccourci] --> T61[T61 – Refuser un raccourci pris, Rétablir]
    T62[T62 – Icône de Wouzz]
```

## Avant de commencer

- rien

## Conception technique

> D'après « Pile retenue », « Organisation des fichiers », « Données et contrôle d'accès » et « Secrets et variables d'environnement » de `docs/technical.md` : y renvoyer plutôt que les recopier.

### Pile et services

| Élément | Choix | Pourquoi (en une phrase) |
|---|---|---|
| Pile | Cœur Rust : un `Shortcut` (modificateurs + code de touche virtuel) validé par le domaine ; une table `ShortcutMap` action → raccourci ; le fil des raccourcis (`RegisterHotKey`, US-004 et US-008) pose la table entière, la reposera à la demande et la suspend pendant une capture ; la page Réglages capte les touches pressées (`keydown`) et envoie le code de touche au cœur | Un seul fil, une seule table : les actions et leur raccourci ne sont écrits qu'à un endroit. |
| Données | `settings.json`, champ `shortcuts` (facultatif) ; un raccourci absent ou invalide ⇒ celui d'origine pour cette action seule | Un réglage abîmé ne fait perdre qu'un raccourci. |
| Services externes | aucun | 100 % local. |

### Écrans

| Écran de la spec | Adresse | Public ou réservé | Référencement (écran public) |
|---|---|---|---|
| La rubrique « Raccourcis » | rubrique « Raccourcis » de la fenêtre `settings` (présentation : liste simple, une capsule « Enregistrer un raccourci » par action, « Rétablir » par action, message sous la capsule) | réservé (PC du créateur) | sans objet |

Maquette : aucune · Design : `docs/design.md`

Motifs : capture d'une touche (état « Pressez votre raccourci… », Échap pour annuler) ; message d'erreur sous le champ ; bouton secondaire « Rétablir ».

### Données

#### Raccourci d'une action

**Stockée** : `settings.json`, champ `shortcuts` : action → `{ modifiers, key }`

| Champ | Type | Obligatoire | Contrainte |
|---|---|---|---|
| action | énumération fermée | oui | `record`, `spotlight`, `zoom`, `annotate` |
| `modifiers` | ensemble | oui | Ctrl, Alt, Maj, Win ; au moins Ctrl ou Alt, sauf touche F5 à F11 seule (F12 réservée par Windows) |
| `key` | code de touche virtuel | oui | lettre, chiffre ou F1 à F24 ; Échap, Entrée, Tab, Suppr refusés |

**Contrôle d'accès vérifié** : sans objet (PC du créateur) ; seule la fenêtre `settings` envoie ces actions, le cœur valide chaque raccourci

### Où chaque règle est vérifiée

| Règle de la spec | Où (base / serveur ; navigateur en plus) |
|---|---|
| 🔒 Combinaisons acceptées (Ctrl/Alt + touche, ou F5 à F11 seule) | cœur Rust (domaine `Shortcut`) ; la page répète le message |
| Un raccourci pour une seule action | cœur Rust (`ShortcutMap`) |
| Réservé par Windows | cœur Rust (liste des combinaisons réservées connues, puis échec de `RegisterHotKey`) |
| Pris par une autre application | cœur Rust (échec de `RegisterHotKey` ; l'ancien raccourci est reposé) |
| Raccourcis suspendus pendant la capture | cœur Rust (fil des raccourcis : tout retiré au début, tout reposé à la fin, à la perte du focus et à la fermeture de la fenêtre) |
| « Rétablir » | cœur Rust (raccourci d'origine écrit dans le code) |

### Sécurité

- **Secrets** : aucun
- **Formulaires** : seul un code de touche et des modificateurs passent ; le cœur les contrôle (liste blanche) ; une capture jamais close (fenêtre perdue) repose les raccourcis
- **Checklist** : S5 (valeurs contrôlées côté cœur, actions d'une énumération fermée) ; S11 (messages sans détail technique)

### Arbitrages

- **Ce que ce changement peut casser** : Ctrl + Maj + R, S, G et D (le fil devient une table) ; le maintien des annotations (la boucle du calque lit les touches du raccourci réglé, plus Ctrl + Maj + D écrit dans le code) ; les libellés qui citent « Ctrl + Maj + R » (barre d'enregistrement, accueil, info-bulle de l'icône) suivent le raccourci réglé. Les tests existants restent verts ; de nouveaux tests couvrent la table.
- **Autre façon envisagée** : un hook clavier bas niveau à la place de `RegisterHotKey` ; écarté : il voit toutes les frappes et ne dit pas qu'une autre application détient le raccourci.

### Fichiers

Organisation générale : voir « Organisation des fichiers » dans `docs/technical.md`.

| Fichier | À créer / à modifier | Rôle |
|---|---|---|
| `src-tauri/src/features/input/domain/shortcut.rs` | à créer | `Shortcut` (validation, libellé « Ctrl + Alt + Z »), `ShortcutAction`, `ShortcutMap` (conflits, origine), combinaisons réservées par Windows |
| `src-tauri/src/features/input/infrastructure/hotkey.rs` | à modifier | le fil pose la table, la repose à la demande (ancien gardé en cas d'échec), suspend et reprend |
| `src-tauri/src/features/settings/mod.rs` | à modifier | champ `shortcuts` de `settings.json` |
| `src-tauri/src/features/settings/infrastructure/settings_window.rs` | à modifier | commandes : lire, attribuer, rétablir, début et fin de capture |
| `src-tauri/src/features/overlay/infrastructure/overlay_window.rs` | à modifier | maintien des annotations selon le raccourci réglé |
| `src-tauri/src/startup.rs` | à modifier | pose de la table lue au lancement |
| `src/features/settings/ui/sections/shortcuts-section.tsx` | à créer | liste, capsules, capture, messages, « Rétablir » |
| `src/shared/lib/settings-api.ts` | à modifier | actions des raccourcis |
| `src/features/recording/ui/composites/recording-pill.tsx` | à modifier | libellé du raccourci réglé |
| `src-tauri/tests/shortcuts.rs` | à créer | combinaisons, conflits, origine, lecture sans confiance |
| `src-tauri/icons/*`, `src-tauri/tauri.conf.json` | à modifier | icône de Wouzz (T62) |

Classes et patrons de conception : `Shortcut` (valeur validée) · `ShortcutMap` (agrégat : un raccourci par action, pas de doublon) · fil des raccourcis (adaptateur Win32 derrière une commande « poser cette table »)

### Cas limites et états à couvrir

| Cas | Ce que vit la personne | Tâche | Preuve |
|---|---|---|---|
| Z seul, Maj + Z, Échap, Entrée | refusé, message, ancien gardé | T60 | test « combinaisons refusées » |
| F8 seule, Ctrl + Alt + Z, Ctrl + Maj + F2 | accepté | T60 | test « combinaisons acceptées » |
| Échap pendant la capture | rien ne change | T60 | vitest |
| Ctrl + Maj + R pressé pendant la capture | aucun enregistrement ; message « déjà pris » | T60 / T61 | @manuel |
| Fenêtre Réglages fermée pendant la capture | raccourcis reposés | T60 | @manuel |
| `shortcuts` abîmé dans `settings.json` | origine pour l'action concernée | T60 | test « lecture sans confiance » |
| Ctrl + Maj + S demandé pour le zoom | « déjà pris par Projecteur » | T61 | test « conflit Wouzz » |
| Win + L, Alt + Tab, Ctrl + Alt + Suppr, F12 | « réservé par Windows » | T61 | test « combinaisons réservées » |
| Raccourci pris par une autre application | « déjà pris par une autre application » ; l'ancien reste actif | T61 | @manuel |
| « Rétablir » alors que l'origine est prise ailleurs | message, raccourci actuel gardé | T61 | test « rétablir en conflit » |

## Tâches

> US terminée quand : le créateur attribue un raccourci à une action en le pressant dans la rubrique « Raccourcis » ; il marche dans toute application et reste à la relance ; un raccourci refusé (combinaison, Wouzz, Windows, autre application) donne un message et garde l'ancien ; « Rétablir » ramène celui d'origine.

- [x] **T60 – Attribuer un raccourci à une action en le pressant** · US-018
  - Objectif : rubrique « Raccourcis » des Réglages : une ligne par action avec sa capsule ; clic sur la capsule : « Pressez votre raccourci… », les raccourcis de Wouzz suspendus ; le raccourci pressé est attribué, marche dans toute application et reste à la relance ; Échap annule ; une combinaison non acceptée (lettre seule) : message, ancien gardé ; les libellés de Wouzz suivent
  - Dépend de : T59, T23, T25, T28
  - Fichiers : à créer : `src-tauri/src/features/input/domain/shortcut.rs`, `src/features/settings/ui/sections/shortcuts-section.tsx`, `src-tauri/tests/shortcuts.rs` · à modifier : `src-tauri/src/features/input/infrastructure/hotkey.rs`, `src-tauri/src/features/settings/mod.rs`, `src-tauri/src/features/settings/infrastructure/settings_window.rs`, `src-tauri/src/features/overlay/infrastructure/overlay_window.rs`, `src-tauri/src/startup.rs`, `src/shared/lib/settings-api.ts`, `src/features/recording/ui/composites/recording-pill.tsx`
  - Vérification : US-018 critère 1 – Ctrl + Alt + Z attribué au zoom : le zoom répond dans le Bloc-notes, Ctrl + Maj + G ne fait plus rien ; relance : toujours Ctrl + Alt + Z ; Z seul : message, ancien gardé ; Échap : rien ne change ; Ctrl + Maj + R pendant la capture : aucun enregistrement
  - Tests : intégration : « combinaisons acceptées », « combinaisons refusées », « libellé », « lecture sans confiance » ; vitest : Échap annule

- [x] **T61 – Refuser un raccourci déjà pris et rétablir celui d'origine** · US-018
  - Objectif : un raccourci déjà pris par une autre action de Wouzz (en le nommant), réservé par Windows ou pris par une autre application est refusé avec un message, l'ancien reste actif ; « Rétablir » ramène le raccourci d'origine
  - Dépend de : T60
  - Fichiers : à modifier : `src-tauri/src/features/input/domain/shortcut.rs`, `src-tauri/src/features/input/infrastructure/hotkey.rs`, `src-tauri/src/features/settings/infrastructure/settings_window.rs`, `src/features/settings/ui/sections/shortcuts-section.tsx`, `src-tauri/tests/shortcuts.rs`
  - Vérification : US-018 critère 2 – Ctrl + Maj + S pour le zoom : « déjà pris par Projecteur » ; Win + L : « réservé par Windows » ; zoom inchangé ; US-018 critère 3 – « Rétablir » : Ctrl + Maj + G revient
  - Tests : intégration : « conflit Wouzz », « combinaisons réservées », « rétablir », « rétablir en conflit »

- [x] **T62 – Mettre en place l'icône de Wouzz** · demande du 2026-12-07
  - Objectif : l'icône fournie (`src-tauri/icons/wouzz-source.png`, W dans un anneau avec un curseur) remplace l'icône actuelle près de l'horloge, dans l'installeur, la barre des tâches et les fenêtres ; les coins hors du carré arrondi sont transparents
  - Dépend de : aucune
  - Fichiers : à modifier : `src-tauri/icons/*`, `src-tauri/tauri.conf.json` (si besoin)
  - Vérification : demande du 2026-12-07 – icône près de l'horloge, fenêtre Réglages, installeur : la nouvelle icône, sans coins noirs ; lisible en 16 px
  - Tests : aucun (vérification visuelle)

## Choix faits par Pulse

- T60 · la molette du zoom garde Ctrl + Maj · Autre possibilité : suivre les modificateurs du raccourci du zoom · Raison : la spec règle les raccourcis des actions ; la molette n'en fait pas partie.
- T62 · icône ajoutée à ce plan, dernière US de la série en préparation · Autre possibilité : une US à part · Raison : une seule chose visible, sans règle métier.

## Points d'attention

| Risque | Tâche | Ce qu'on prévoit |
|---|---|---|
| Une capture jamais close laisse Wouzz sans raccourci | T60 | reprise à la perte du focus et à la fermeture de la fenêtre |
| La WebView ne voit pas certaines combinaisons (Win + L, Ctrl + Alt + Suppr) | T61 | elles sont refusées d'office par la liste des réservées ; le scénario Win + L se vérifie par le test d'intégration |
| Les raccourcis de la bulle (US-031) s'ajoutent à la table | T60 | `ShortcutAction` est une énumération extensible ; US-031 y ajoute ses actions |

## Journal

> Une ligne par événement (règles de réalisation) : tâche enregistrée, plan validé ou modifié, correction, annulation, test groupé. La remarque est obligatoire pour un mode autonome, un test reporté ou non concluant, une relecture absente ou un constat laissé sans correction.

| Date | Tâche | Commit | Remarque (écart, limite connue, idée pour plus tard) |
|---|---|---|---|
| 2026-12-07 | — | — | plan validé ; avertissements gardés : T60 (10 fichiers), T61 (5) ; T62 ajoutée à la demande de la personne (icône) |
| 2026-12-07 | T60 | feat(T60): attribue un raccourci à une action en le pressant | mode autonome · test reporté · rythme rapide · relecture de l'US à la fin ; écarts : créés `hotkey_table.rs` (limite de 300 lignes), `shortcut_commands.rs` (à la place de `settings_window.rs`), `shortcut-capture.ts`, `shortcuts-pane.tsx`, `use-shortcut-label.ts` ; modifiés en plus `physical_input.rs`, `annotation_layer.rs`, `overlay/mod.rs`, `notice.rs` (`ShortcutTaken { action, shortcut }`), `tray/mod.rs`, `recording_actions.rs`, `start-reminder.tsx`, `categories.ts`, `settings.tsx` ; fil des raccourcis piloté par boîte aux lettres + `PostThreadMessageW`, jamais attendu par le fil principal ; capture : tous les raccourcis retirés puis reposés à la fin, au `blur`, à la perte du focus et à la fermeture des Réglages, minuteur de secours 120 s ; conflit entre actions de Wouzz et « déjà pris par une autre application » faits dès T60 (avancés de T61) ; bornes : lettres, chiffres, F1–F24, Ctrl ou Alt obligatoire sauf F5–F12 seule ; choix à confirmer : rubrique « Raccourcis » en dernier, textes des messages, ordre « Ctrl + Alt + Maj + Win », commande `shortcut_label` lisible par toute fenêtre (libellé seul), barre et accueil lisent le libellé à l'ouverture ; limites : reprise après capture qui échoue journalisée sans avertir, `lib.rs` > 300 lignes (déjà 400), rien vu à l'écran ; Rust +11 tests d'intégration et unitaires, vitest +6, suites vertes (lib 296, shortcuts 11, vitest 137) |
| 2026-12-07 | T61 | feat(T61): refuse un raccourci réservé par Windows et rétablit celui d'origine | mode autonome · test reporté · rythme rapide · relecture de l'US à la fin ; écarts : créés `reserved_shortcuts.rs`, `held_shortcut.rs` (sorti de `shortcut.rs`), `tests/shortcut_conflicts.rs` (`shortcuts.rs` près de 300 lignes) ; commande async `restore_shortcut` dans `shortcut_commands.rs`, même chemin que l'attribution ; conflit Wouzz et « autre application » déjà faits en T60 ; choix à confirmer : liste des réservées (Alt+Tab, Alt+Échap, Alt+F4, Ctrl+Alt+Suppr, Ctrl+Échap, Ctrl+Maj+Échap, Win+Tab, F12 seule, Win+A/D/E/I/L/M/P/R/S/V/X), F12 seule désormais refusée (texte d'aide « F5 à F12 » à corriger), « Rétablir » désactivé à l'origine, libellé « Ce raccourci est réservé par Windows. » ; limites : pose réelle dans Windows non essayée, rien vu à l'écran ; Rust +6 tests d'intégration, vitest +2, suites vertes (lib 296, shortcuts 11, shortcut_conflicts 6, vitest 139) |
| 2026-12-08 | T62 | feat(T62): met en place l'icône de Wouzz | mode autonome · test visuel reporté · rythme rapide · relecture de l'US à la fin ; écarts : dossiers android/ et ios/ et 64x64.png générés par la CLI, supprimés (inutiles sous Windows) ; rendu réel dans la zone de notification à voir après recompilation |
| 2026-12-08 | US-018 | fix(US-018): corrige les constats de la relecture | mode autonome · rythme rapide · relecture de l'US ; 7 constats corrigés (échange de raccourcis à la relance, raccourci bloqué au lancement, composites sans lecture, F5 à F11, infobulle de l'icône, fonction et fichier trop longs) ; 2 laissés ; choix F12 refusée à confirmer ; fiche SMOKE-TEST écrite ; suite verte |
| 2026-12-09 | US-018 | e435355 | test groupé conforme sur l'installeur du 2026-12-09 (12:41) ; choix faits par Pulse gardés (F12 seule refusée, F5 à F11 acceptées) ; rubrique Raccourcis enrichie depuis (bulle caméra et ses places) |
