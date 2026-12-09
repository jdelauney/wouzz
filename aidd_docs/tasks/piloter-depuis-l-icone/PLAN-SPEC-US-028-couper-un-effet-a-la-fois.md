# Plan – Wouzz – US-028 Couper un effet à la fois depuis le panneau

> Produit par `/pulse:plan` le 2026-12-07 à partir de `SPEC-US-028-couper-un-effet-a-la-fois.md` (même dossier, verrouillée) et de `docs/technical.md`.
> La spec dit **ce que** l'utilisateur obtient ; ce plan décide **comment** le construire (« Conception technique »), puis le découpe en tâches.
> Un plan par spec, donc par user story. Numéros de tâche uniques dans tout le projet : ce plan reprend après le plus grand `Tn` des autres plans de `aidd_docs/tasks/`.
> La tâche « Mettre en ligne la première version » figure uniquement dans le plan de la **dernière US Indispensable du parcours** (`docs/user-stories.md`).
> Statuts : `[ ]` à faire · `[~]` en cours · `[x]` terminé : c'est le tableau de suivi des tâches.
> Une tâche qui attend une décision de la personne porte la sous-ligne facultative `En pause : Q<n> (votre décision)`.
> Chaque tâche est petite (une seule chose visible à tester) et livre de la valeur (découpage vertical).

## Vue d'ensemble

- **US** : US-028 – Couper un effet à la fois depuis le panneau · **Groupe** : Piloter depuis l'icône · **Priorité** : Essentiel
- **Tâches** : 2 (T48 à T49)
- **S'appuie sur** : US-027 (panneau, instantané, actions), US-007 (préréglage au lancement), US-008 (projecteur et Ctrl + Maj + S), US-011 (bulle caméra)
- **Statut** : validé le 2026-12-07
- **Envoi** : local
- **En parallèle avec** : aucune

## Ordre des tâches

```mermaid
flowchart LR
    T48[T48 – Anneau, clics, touches un à un] --> T49[T49 – Projecteur et bulle dans le panneau]
```

## Avant de commencer

- rien

## Conception technique

> D'après « Pile retenue », « Organisation des fichiers », « Données et contrôle d'accès » et « Secrets et variables d'environnement » de `docs/technical.md` : y renvoyer plutôt que les recopier.

### Pile et services

| Élément | Choix | Pourquoi (en une phrase) |
|---|---|---|
| Pile | Cœur Rust : `EffectsState` garde, à côté de l'interrupteur général, un interrupteur par effet (valeurs atomiques, comme aujourd'hui) ; chaque couche du calque (anneau, ondes, bandeau des touches, projecteur) et la bulle caméra demandent « cet effet est-il montré ? » = général **et** son interrupteur ; le panneau de US-027 reçoit ces états dans son instantané et envoie de nouvelles actions de sa liste fermée | Un seul état partagé, lu à chaque image : le changement se voit aussitôt, vidéo comprise. |
| Données | en mémoire seulement ; au lancement, anneau, effets de clic et affichage des touches selon le préréglage actif, projecteur et bulle coupés | — |
| Services externes | aucun | 100 % local. |

### Écrans

| Écran de la spec | Adresse | Public ou réservé | Référencement (écran public) |
|---|---|---|---|
| Le panneau de l'icône | fenêtre `panel` de US-027 (présentation : une ligne par effet, interrupteur à droite, comme l'interrupteur général ; grisés quand le général est coupé) | réservé (PC du créateur) | sans objet |

Maquette : aucune · Design : `docs/design.md`

### Données

#### Interrupteurs des effets

**Stockée** : en mémoire (`EffectsState`)

| Champ | Type | Obligatoire | Contrainte |
|---|---|---|---|
| `general` | booléen | oui | interrupteur général |
| `ring`, `clicks`, `keys`, `spotlight`, `camera` | booléens | oui | gardés tels quels quand le général change |

**Contrôle d'accès vérifié** : sans objet (données sur le PC du créateur seulement)

### Où chaque règle est vérifiée

| Règle de la spec | Où (base / serveur ; navigateur en plus) |
|---|---|
| Un effet coupé disparaît aussitôt | cœur Rust (chaque couche lit `EffectsState::shows(effet)` à chaque image) |
| Le général garde les choix effet par effet | cœur Rust (le général ne réécrit jamais les interrupteurs par effet) |
| Relance : le préréglage décide | cœur Rust (`EffectsState` construit au lancement depuis le préréglage actif) |
| Raccourci du projecteur et interrupteur d'accord | cœur Rust (Ctrl + Maj + S change le même interrupteur, puis l'instantané part) |
| Grisés quand le général est coupé | panneau (affichage de l'instantané) |

### Sécurité

- **Secrets** : aucun
- **Formulaires** : aucun ; nouvelles actions ajoutées à l'énumération fermée de US-027
- **Checklist** : S5 (liste blanche des actions) ; S9 (bulle coupée ⇒ webcam éteinte, règle de US-011)

### Arbitrages

- **Ce que ce changement peut casser** : chaque couche du calque (une condition de plus à chaque image) ; le raccourci du projecteur ; la bulle caméra qui suivait l'interrupteur général. Les tests existants des couches et du raccourci restent verts ; un test unitaire couvre « montré = général et interrupteur ».
- **Autre façon envisagée** : un état séparé dans chaque module d'effet ; écartée : l'interrupteur général devrait alors connaître chaque module, et le panneau lirait cinq sources.

### Fichiers

Organisation générale : voir « Organisation des fichiers » dans `docs/technical.md`.

| Fichier | À créer / à modifier | Rôle |
|---|---|---|
| `src-tauri/src/features/overlay/mod.rs` | à modifier | `EffectsState` : interrupteur par effet, `shows(effet)` |
| `src-tauri/src/features/overlay/infrastructure/overlay_window.rs` | à modifier | anneau, ondes et bandeau des touches selon `shows` |
| `src-tauri/src/startup.rs` | à modifier | interrupteurs de départ selon le préréglage actif |
| `src-tauri/src/features/tray/panel_state.rs` | à modifier | états et actions des cinq interrupteurs |
| `src/features/panel/ui/containers/panel.tsx` | à modifier | cinq lignes, grisées quand le général est coupé |
| `src-tauri/src/features/overlay/infrastructure/spotlight_layer.rs` | à modifier | projecteur selon `shows` ; Ctrl + Maj + S change l'interrupteur |
| `src-tauri/src/features/input/infrastructure/hotkey.rs` | à modifier | Ctrl + Maj + S passe par `EffectsState` et prévient le panneau |
| `src-tauri/src/features/camera/mod.rs` | à modifier | bulle selon `shows(camera)` ; la case de US-027 devient l'interrupteur |

Classes et patrons de conception : `Effect` (énumération : anneau, effets de clic, affichage des touches, projecteur, bulle caméra) · `EffectsState` (état partagé, étendu)

### Cas limites et états à couvrir

| Cas | Ce que vit la personne | Tâche | Preuve |
|---|---|---|---|
| Les cinq interrupteurs coupés, général actif | aucun effet ; le général reste actif | T48 | test « montré = général et interrupteur » |
| Général coupé, Ctrl + Maj + S | l'interrupteur « Projecteur » change, le projecteur reste caché tant que le général est coupé | T49 | test unitaire · @manuel |
| Bulle activée sans webcam | message de US-011, l'interrupteur revient sur coupé | T49 | @manuel |
| Relance après tout coupé | effets du préréglage, projecteur et bulle coupés | T48 | test « départ selon le préréglage » |

## Tâches

> US terminée quand : dans le panneau, chacun des cinq effets se coupe et se rétablit seul, aussitôt, vidéo en cours comprise ; le général garde ces choix ; à la relance, le préréglage actif décide.

- [x] **T48 – Couper l'anneau, les effets de clic ou l'affichage des touches un à un dans le panneau** · US-028
  - Objectif : sous l'interrupteur général, « Anneau », « Effets de clic », « Affichage des touches » ; chacun coupe ou rétablit son effet aussitôt, vidéo comprise ; le général coupé les grise sans changer leur position, et rétabli rend les mêmes effets ; à la relance, le préréglage actif décide
  - Dépend de : T47
  - Fichiers : à modifier : `src-tauri/src/features/overlay/mod.rs`, `src-tauri/src/features/overlay/infrastructure/overlay_window.rs`, `src-tauri/src/startup.rs`, `src-tauri/src/features/tray/panel_state.rs`, `src/features/panel/ui/containers/panel.tsx`
  - Vérification : US-028 critère 1 – « Effets de clic » coupé : plus d'onde, anneau et touches visibles ; US-028 critère 2 – général coupé puis rétabli : effets de clic toujours coupés, lignes grisées entre-temps ; US-028 critère 3 – anneau coupé en enregistrant : absent de la vidéo dès cet instant ; US-028 critère 4 – relance : effets du « Tutoriel »
  - Tests : unitaire : « montré = général et interrupteur », « le général ne change pas les interrupteurs », « départ selon le préréglage » ; vitest : lignes grisées quand le général est coupé

- [x] **T49 – Allumer le projecteur et la bulle caméra depuis le panneau, d'accord avec leur raccourci** · US-028
  - Objectif : « Projecteur » et « Bulle caméra » dans le panneau, coupés au lancement ; Ctrl + Maj + S et l'interrupteur « Projecteur » montrent toujours le même état ; « Bulle caméra » remplace la case de US-027, avec les messages de US-011
  - Dépend de : T48
  - Fichiers : à modifier : `src-tauri/src/features/overlay/infrastructure/spotlight_layer.rs`, `src-tauri/src/features/input/infrastructure/hotkey.rs`, `src-tauri/src/features/camera/mod.rs`, `src-tauri/src/features/tray/panel_state.rs`, `src/features/panel/ui/containers/panel.tsx`
  - Vérification : US-028 critère 1 – Ctrl + Maj + S puis panneau : « Projecteur » sur actif ; coupé dans le panneau : le projecteur disparaît ; « Bulle caméra » activée : visage dans la bulle ; US-028 critère 4 – relance : projecteur et bulle coupés
  - Tests : unitaire : « Ctrl + Maj + S change l'interrupteur du projecteur », « projecteur caché quand le général est coupé » ; les tests du raccourci restent verts

## Points d'attention

| Risque | Tâche | Ce qu'on prévoit |
|---|---|---|
| Ralentir le calque à 60 i/s | T48 | lecture atomique, sans verrou, comme l'interrupteur général actuel |
| La bulle caméra suivait l'interrupteur général seul (US-011) | T49 | `shows(camera)` remplace ce test ; scénario « effets coupés » de US-011 rejoué |

## Journal

> Une ligne par événement (règles de réalisation) : tâche enregistrée, plan validé ou modifié, correction, annulation, test groupé. La remarque est obligatoire pour un mode autonome, un test reporté ou non concluant, une relecture absente ou un constat laissé sans correction.

| Date | Tâche | Commit | Remarque (écart, limite connue, idée pour plus tard) |
|---|---|---|---|
| 2026-12-07 | — | — | plan validé ; avertissements gardés : T48 (5 fichiers, 4 critères), T49 (5 fichiers) |
| 2026-12-07 | T48 | feat(T48): coupe l'anneau, les clics et les touches un à un dans le panneau | mode autonome · test reporté · rythme rapide · relecture de l'US à la fin ; écarts : `startup.rs` et `panel.tsx` inchangés (départ réglé dans `lib.rs`, lignes dans `sections/panel-toggles.tsx`), modifiés en plus `panel_toggles.rs`, `panel_tests.rs`, `panel-api.ts`, `lib.rs` (réorganisation de l'US-027) ; `overlay/mod.rs` importe `Preset` ; choix à confirmer : « Affichage des touches » (bandeau) cohabite avec « Afficher la frappe » (texte tapé, visible seulement si les deux sont actifs), pendant l'accueil les trois interrupteurs partent selon le préréglage, seul le général reste coupé ; limite : calque jamais essayé à l'écran ; Rust +5 tests, vitest +2, suites vertes (lib 207, vitest 79) |
| 2026-12-07 | T49 | feat(T49): allume le projecteur et la bulle depuis le panneau | mode autonome · test reporté · rythme rapide · relecture de l'US à la fin ; écarts : `spotlight_layer.rs` et `panel.tsx` inchangés (lecture dans `overlay_window.rs`, lignes dans `panel-toggles.tsx`), modifiés en plus `tray/mod.rs` (ré-export de la publication), `startup.rs`, `overlay_window.rs`, `panel_toggles.rs`, `panel_tests.rs`, `panel-api.ts` ; `SpotlightState` supprimé, l'interrupteur « Projecteur » d'`EffectsState` fait foi ; la case de la bulle remplacée par l'interrupteur `Effect::Camera` ; changement voulu par ce plan : Ctrl + Maj + S, effets coupés, change l'interrupteur sans rien montrer (US-008 disait « rien ne s'allume ») ; limite : l'interrupteur de la bulle change avant l'ouverture de la webcam (ligne grisée, revient sur coupé en cas d'échec), rien d'essayé à l'écran ; Rust +3 tests, vitest +1, suites vertes (lib 208, vitest 80) |
| 2026-12-07 | US-028 | fix(US-028): range la frappe sous les touches et allège le calque | examen : relecture ⚠️ (aucun gel), vérification ❓ sans ❌ ; 3 lots : « Afficher la frappe » sous « Affichage des touches » et grisée, double grisé, renommages de la bulle (interrupteur), `effects_state.rs` et `ring_frame.rs` extraits (choix Pulse : nouveau fichier pour la taille), `Preset` ré-exporté ; libellé « frappe » à confirmer ; fiche SMOKE-TEST écrite ; suite verte (43 s) |
| 2026-12-07 | US-028 | fix(US-028): garde « Afficher la frappe » toujours cliquable | relecture de contrôle ✅ ; écart de besoin corrigé par choix Pulse (à confirmer) : « Afficher la frappe » toujours cliquable (grisée, elle ne pouvait plus être coupée avant une saisie de mot de passe) ; aide grisée avec sa ligne, `raise_if_due` revenu dans `overlay_window.rs`, vocabulaire « interrupteurs » / « Coupez » ; laissé : visibilité `pub(super)` des champs du calque ; suite verte (53 s) |
| 2026-12-09 | US-028 | e435355 | test groupé conforme sur l'installeur du 2026-12-09 (12:41) ; 4 choix faits par Pulse gardés (libellé « Afficher la frappe » compris) ; général « Effets » coupé au lancement (décision du test groupé), interrupteurs par effet selon le préréglage |
