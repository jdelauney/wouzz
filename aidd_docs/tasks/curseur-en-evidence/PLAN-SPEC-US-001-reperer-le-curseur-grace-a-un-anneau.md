# Plan – Wouzz – US-001 Repérer le curseur grâce à un anneau

> Produit par `/pulse:plan` le 2026-12-06 à partir de `SPEC-US-001-reperer-le-curseur-grace-a-un-anneau.md` (même dossier, verrouillée) et de `docs/technical.md`.
> La spec dit **ce que** l'utilisateur obtient ; ce plan décide **comment** le construire (« Conception technique »), puis le découpe en tâches.
> Un plan par spec, donc par user story. Numéros de tâche uniques dans tout le projet : ce plan reprend après le plus grand `Tn` des autres plans de `aidd_docs/tasks/`.
> La tâche « Mettre en ligne la première version » figure uniquement dans le plan de la **dernière US Indispensable du parcours** (`docs/user-stories.md`).
> Statuts : `[ ]` à faire · `[~]` en cours · `[x]` terminé : c'est le tableau de suivi des tâches.
> Une tâche qui attend une décision de la personne porte la sous-ligne facultative `En pause : Q<n> (votre décision)`.
> Chaque tâche est petite (une seule chose visible à tester) et livre de la valeur (découpage vertical).

## Vue d'ensemble

- **US** : US-001 – Repérer le curseur grâce à un anneau · **Groupe** : Mettre le curseur en évidence · **Priorité** : Indispensable
- **Tâches** : 3 (T1 à T3)
- **S'appuie sur** : aucun
- **Statut** : validé le 2026-12-06
- **Envoi** : local
- **En parallèle avec** : aucune

## Ordre des tâches

```mermaid
flowchart LR
    T1[T1 – Anneau autour du curseur] --> T2[T2 – Icône et son menu]
    T1 --> T3[T3 – Tous les écrans, au-dessus de tout]
```

## Avant de commencer

- rien (mise en place du squelette faite le 2026-12-06)

## Conception technique

> D'après « Pile retenue », « Organisation des fichiers », « Données et contrôle d'accès » et « Secrets et variables d'environnement » de `docs/technical.md` : y renvoyer plutôt que les recopier.

### Pile et services

| Élément | Choix | Pourquoi (en une phrase) |
|---|---|---|
| Pile | Cœur Rust + Tauri 2 ; calque d'effets en fenêtre Win32 + Direct2D via `windows` 0.101 (« Pile retenue ») | Le calque hors WebView reste fluide et laisse passer les clics de façon fiable (décision technique du 2026-12-06). |
| Icône près de l'horloge | Icône de zone de notification de Tauri 2 (`TrayIconBuilder`, fonction `tray-icon` de la crate `tauri`) | Déjà fournie par Tauri : aucune bibliothèque en plus. |
| Données | État des effets en mémoire dans le cœur Rust | La mémorisation entre deux lancements arrive avec US-007. |
| Services externes | aucun | 100 % local. |

### Écrans

| Écran de la spec | Adresse | Public ou réservé | Référencement (écran public) |
|---|---|---|---|
| L'anneau autour du curseur | calque Win32 transparent, hors WebView (présentation : sans objet) | réservé (PC du créateur) | sans objet |
| L'icône près de l'horloge et son menu | menu natif de la zone de notification (présentation : sans objet) | réservé (PC du créateur) | sans objet |

Maquette : aucune · Design : `docs/design.md` (§ 9 « Effets à l'écran » : anneau violet `--violet-500` bordé d'un liseré sombre, lisible sur fond clair et sombre)

Motifs (`ui/motifs.md`) : aucun (pas de fenêtre de contrôle React dans cette US).

### Données

#### État des effets

**Stockée** : en mémoire, dans le cœur Rust (aucun fichier dans cette US)

| Champ | Type | Obligatoire | Contrainte |
|---|---|---|---|
| effets_actifs | booléen | oui | `true` au lancement (ajout accepté de la spec) |

**Contrôle d'accès vérifié** : sans objet (données sur le PC d'une seule personne)

### Où chaque règle est vérifiée

| Règle de la spec | Où (base / serveur ; navigateur en plus) |
|---|---|
| L'anneau suit le curseur sur tous les écrans | cœur Rust (calque, position du curseur lue à chaque image) |
| L'anneau ne gêne jamais les clics ni la saisie | cœur Rust (fenêtre du calque transparente aux clics, jamais active) |
| Couper / activer les effets, quitter | cœur Rust (menu de l'icône) |
| Effets actifs au lancement | cœur Rust (état initial) |
| Au-dessus de tout, masqué avec le curseur | cœur Rust (calque toujours au premier plan ; état du curseur lu dans Windows) |

### Sécurité

- **Secrets** : aucun
- **Formulaires** : aucun
- **Checklist** : S1 (aucun secret, vérifié par `pulse-aidd verifier`), S8 (crate `windows` 0.101 version fixée, `Cargo.lock` versionné), S9 (aucune donnée personnelle gardée : la position du curseur n'est jamais enregistrée) ; S2 à S7, S10 à S13 non concernés (ni serveur, ni comptes, ni formulaire)

### Arbitrages

- **Ce que ce changement peut casser** : la fenêtre provisoire du squelette (`src/app/app.tsx`) ne s'ouvre plus au lancement (Wouzz démarre en arrière-plan, avec son icône) ; les tests front existants (`src/app/app.test.tsx`) restent valables, la fenêtre restant dans le code pour les écrans à venir.
- **Autre façon envisagée** : dessiner l'anneau dans une fenêtre Tauri transparente (WebView) ; écartée pour sa fluidité et le bug Tauri #15947 sur le clic-à-travers.

### Fichiers

Organisation générale : voir « Organisation des fichiers » dans `docs/technical.md`.

| Fichier | À créer / à modifier | Rôle |
|---|---|---|
| `src-tauri/Cargo.toml` | à modifier | ajoute `windows` 0.101 (fonctions Win32 et Direct2D nécessaires) et la fonction `tray-icon` de `tauri` |
| `src-tauri/tauri.conf.json` | à modifier | plus de fenêtre ouverte au lancement |
| `src-tauri/src/lib.rs` | à modifier | démarre le calque et l'icône, garde l'état des effets |
| `src-tauri/src/features/overlay/mod.rs` | à créer | module du calque d'effets |
| `src-tauri/src/features/overlay/domain/ring.rs` | à créer | géométrie et couleurs de l'anneau (sans Windows) |
| `src-tauri/src/features/overlay/infrastructure/overlay_window.rs` | à créer | fenêtre Win32 transparente, toujours au-dessus, qui laisse passer les clics ; dessin Direct2D ; suivi du curseur |
| `src-tauri/src/features/tray/mod.rs` | à créer | icône près de l'horloge et son menu (« Couper / Activer les effets », « Quitter Wouzz ») |

Classes et patrons de conception : `Ring` (valeur du domaine : rayon, épaisseur, couleurs tirées de `docs/design.md`, calcul du rectangle à dessiner autour d'un point) · `OverlayWindow` (adaptateur Win32 + Direct2D, possède son fil et sa boucle de messages) · `EffectsState` (état partagé `effets_actifs`, lu par le calque, modifié par le menu) · le menu de l'icône envoie des commandes au calque, sans le connaître en détail.

### Cas limites et états à couvrir

| Cas | Ce que vit la personne | Tâche | Preuve |
|---|---|---|---|
| Clic ou saisie sous l'anneau | le clic et la saisie atteignent l'application, le calque ne prend jamais le focus | T1 | @manuel (US-001-2) |
| Session verrouillée (Win + L) puis déverrouillée, ou PC en veille | l'anneau est de nouveau là au retour | T1 | @manuel |
| « Couper les effets » choisi deux fois de suite rapidement | un seul état final cohérent : l'anneau et le libellé du menu concordent | T2 | @manuel (US-001-4) |
| Second lancement de Wouzz alors qu'il tourne déjà | un seul anneau, une seule icône (voir « Ajouts proposés par Pulse ») | T2 | @manuel |
| Deux écrans d'échelles différentes (100 % et 150 %) | l'anneau garde la même taille apparente sur chaque écran | T3 | @manuel (US-001-3) |
| Second écran débranché pendant que Wouzz tourne | l'anneau reste sur l'écran restant | T3 | @manuel |
| Menu Démarrer ou barre des tâches au premier plan | l'anneau reste visible par-dessus | T3 | @manuel (US-001-1) |
| Curseur masqué par Windows (vidéo plein écran) | l'anneau disparaît, puis revient avec le curseur | T3 | @manuel (US-001-1) |

## Tâches

> US terminée quand : le créateur lance Wouzz, voit l'anneau suivre son curseur sur tous ses écrans sans gêner ses clics, et le coupe, le réactive ou quitte Wouzz depuis l'icône près de l'horloge.

- [x] **T1 – Voir un anneau autour du curseur, qui laisse passer les clics** · US-001
  - Objectif : au lancement de Wouzz, un anneau violet bordé d'un liseré sombre entoure le curseur sur l'écran principal, le suit sans retard visible, et laisse passer clics et saisie
  - Dépend de : —
  - Fichiers : à créer : `src-tauri/src/features/overlay/mod.rs`, `src-tauri/src/features/overlay/domain/ring.rs`, `src-tauri/src/features/overlay/infrastructure/overlay_window.rs` · à modifier : `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock`, `src-tauri/tauri.conf.json`, `src-tauri/src/lib.rs`
  - Vérification : US-001 critère 1 – lancer `npm run tauri dev`, déplacer la souris sur Excel (fond blanc) puis VS Code (fond sombre) : l'anneau suit, lisible sur les deux ; US-001 critère 2 – cliquer sur un bouton et taper dans une cellule sous l'anneau : tout fonctionne comme sans lui
  - Tests : aucun (rythme rapide : « Claire déplace la souris… », « Clic sur un bouton sous l'anneau… », « Saisie dans une cellule sous l'anneau… », « Lancement de Wouzz… » sont `@manuel`)
  - Attention : la fenêtre du calque ne doit jamais devenir active ni recevoir un clic (styles « transparente aux clics », « sans activation », « fenêtre outil » absente de la barre des tâches) ; elle n'est **pas** protégée de la capture (mémoire technique)

- [x] **T2 – Couper, réactiver les effets et quitter depuis l'icône près de l'horloge** · US-001
  - Objectif : l'icône de Wouzz apparaît près de l'horloge ; son menu propose « Couper les effets » ou « Activer les effets » selon l'état, et « Quitter Wouzz »
  - Dépend de : T1
  - Fichiers : à créer : `src-tauri/src/features/tray/mod.rs` · à modifier : `src-tauri/src/lib.rs`, `src-tauri/Cargo.toml`, `src-tauri/src/features/overlay/mod.rs`
  - Vérification : US-001 critère 4 – « Couper les effets » : l'anneau disparaît et le menu propose « Activer les effets » ; « Activer les effets » : il revient ; « Quitter Wouzz » : l'icône et l'anneau disparaissent ; relancer Wouzz deux fois : une seule icône, un seul anneau
  - Tests : aucun (rythme rapide : « Couper les effets… », « Réactiver les effets… », « Quitter Wouzz… » sont `@manuel`)

- [x] **T3 – Garder l'anneau sur tous les écrans, au-dessus de tout, masqué avec le curseur** · US-001
  - Objectif : l'anneau suit le curseur d'un écran à l'autre (même taille apparente quelle que soit l'échelle de l'écran), reste visible par-dessus le menu Démarrer et la barre des tâches, et disparaît quand Windows masque le curseur
  - Dépend de : T1
  - Fichiers : à modifier : `src-tauri/src/features/overlay/infrastructure/overlay_window.rs`, `src-tauri/src/features/overlay/domain/ring.rs`
  - Vérification : US-001 critère 3 – glisser le curseur vers le second écran : l'anneau suit ; US-001 critère 1 – ouvrir le menu Démarrer : l'anneau reste visible ; lire une vidéo en plein écran et attendre que le curseur se masque : l'anneau disparaît puis revient au premier mouvement
  - Tests : aucun (rythme rapide : « Deux écrans… », « Menu Démarrer ouvert… », « Curseur masqué par Windows… » sont `@manuel`)
  - Attention : le menu Démarrer de Windows 11 peut passer devant une fenêtre « toujours au-dessus » ; remettre le calque au premier plan quand il est recouvert, et si cela ne suffit pas, le noter en question en attente plutôt que de recourir à un mécanisme qui exige un programme signé

## Ajouts proposés par Pulse

| Détail | Proposition | Pourquoi ça compte | Tâche | Décision |
|---|---|---|---|---|
| Un seul Wouzz à la fois | Un second lancement de Wouzz, alors qu'il tourne déjà, ne crée ni une deuxième icône ni un deuxième anneau | Deux anneaux décalés autour du curseur rendraient la vidéo illisible | T2 | accepté |

## Points d'attention

| Risque | Tâche | Ce qu'on prévoit |
|---|---|---|
| Le menu Démarrer de Windows 11 recouvre le calque | T3 | remettre le calque au premier plan ; sinon question en attente (pas de programme signé pour l'instant) |
| Écrans d'échelles différentes : anneau déformé ou mal placé | T3 | calque conscient de l'échelle de chaque écran (« per-monitor DPI ») ; vérifié à la main sur deux échelles |
| Fluidité : l'anneau en retard sur le curseur | T1 | dessin calé sur le rafraîchissement de l'écran, position lue à chaque image |

## Journal

> Une ligne par événement (règles de réalisation) : tâche enregistrée, plan validé ou modifié, correction, annulation, test groupé. La remarque est obligatoire pour un mode autonome, un test reporté ou non concluant, une relecture absente ou un constat laissé sans correction.

| Date | Tâche | Commit | Remarque (écart, limite connue, idée pour plus tard) |
|---|---|---|---|
| 2026-12-06 | — | — | plan validé (T1 garde 6 fichiers, dont 3 de branchement : avertissement accepté) |
| 2026-12-06 | T1 | feat(T1): entoure le curseur d'un anneau qui laisse passer les clics | mode autonome · test reporté · rythme rapide · relecture de l'US à la fin ; écart : `Cargo.lock` mis à jour par l'ajout de `windows` 0.101.0 |
| 2026-12-06 | T2 | feat(T2): coupe, réactive les effets et quitte depuis l'icône | mode autonome · test reporté · rythme rapide · relecture de l'US à la fin ; écart : `overlay/mod.rs` reçoit `EffectsState::set_active` ; instance unique par mutex nommé Win32, sans bibliothèque |
| 2026-12-06 | T3 | feat(T3): garde l'anneau sur tous les écrans et au premier plan | mode autonome · test reporté · rythme rapide · relecture de l'US à la fin ; réalisée en même temps que T2 (fichiers distincts) ; premier plan face au menu Démarrer de Windows 11 à vérifier au test groupé (remise au premier plan toutes les 100 ms) |
| 2026-12-07 | — | (ce commit) | test groupé concluant (fiche SMOKE-TEST de l'US, app en développement) |
