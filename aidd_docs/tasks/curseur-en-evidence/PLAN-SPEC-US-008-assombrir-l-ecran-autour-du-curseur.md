# Plan – Wouzz – US-008 Assombrir l'écran autour du curseur (projecteur)

> Produit par `/pulse:plan` le 2026-12-07 à partir de `SPEC-US-008-assombrir-l-ecran-autour-du-curseur.md` (même dossier, verrouillée) et de `docs/technical.md`.
> La spec dit **ce que** l'utilisateur obtient ; ce plan décide **comment** le construire (« Conception technique »), puis le découpe en tâches.
> Un plan par spec, donc par user story. Numéros de tâche uniques dans tout le projet : ce plan reprend après le plus grand `Tn` des autres plans de `aidd_docs/tasks/`.
> La tâche « Mettre en ligne la première version » figure uniquement dans le plan de la **dernière US Indispensable du parcours** (`docs/user-stories.md`).
> Statuts : `[ ]` à faire · `[~]` en cours · `[x]` terminé : c'est le tableau de suivi des tâches.
> Une tâche qui attend une décision de la personne porte la sous-ligne facultative `En pause : Q<n> (votre décision)`.
> Chaque tâche est petite (une seule chose visible à tester) et livre de la valeur (découpage vertical).

## Vue d'ensemble

- **US** : US-008 – Assombrir l'écran autour du curseur (projecteur) · **Groupe** : Mettre le curseur en évidence · **Priorité** : Essentiel
- **Tâches** : 2 (T23 à T24)
- **S'appuie sur** : US-001 (calque d'effets, état des effets, tous les écrans), US-004 (raccourci global Ctrl + Maj + R, notification « raccourci déjà pris »)
- **Statut** : validé le 2026-12-07
- **Envoi** : local
- **En parallèle avec** : aucune

## Ordre des tâches

```mermaid
flowchart LR
    T23[T23 – Projecteur par Ctrl + Maj + S] --> T24[T24 – Tous les écrans, fondu, état des effets]
```

## Avant de commencer

- rien

## Conception technique

> D'après « Pile retenue », « Organisation des fichiers », « Données et contrôle d'accès » et « Secrets et variables d'environnement » de `docs/technical.md` : y renvoyer plutôt que les recopier.

### Pile et services

| Élément | Choix | Pourquoi (en une phrase) |
|---|---|---|
| Pile | Cœur Rust ; le projecteur est une couche de plus du calque Win32 de US-001 (`windows` 0.101), pilotée par la boucle du calque ; raccourci global par `RegisterHotKey`, comme Ctrl + Maj + R | Hors WebView, le calque est déjà capturé dans la vidéo et laisse passer les clics. |
| Données | aucune donnée gardée : l'état allumé ou éteint vit en mémoire (éteint au lancement) | — |
| Services externes | aucun | 100 % local. |

### Écrans

| Écran de la spec | Adresse | Public ou réservé | Référencement (écran public) |
|---|---|---|---|
| Le projecteur | dans le calque d'effets (présentation : sans objet) | réservé (PC du créateur) | sans objet |

Maquette : aucune · Design : `docs/design.md` (§ 9 « Effets à l'écran »)

### Données

#### État du projecteur

**Stockée** : en mémoire seulement ; éteint à chaque lancement

| Champ | Type | Obligatoire | Contrainte |
|---|---|---|---|
| allumé | booléen partagé entre le fil du raccourci et le fil du calque | oui | éteint au lancement |
| opacité courante | nombre de 0 à 1 | oui | va vers 1 ou 0 en environ 0,2 s (fondu) |

**Contrôle d'accès vérifié** : sans objet (données sur le PC du créateur seulement)

### Où chaque règle est vérifiée

| Règle de la spec | Où (base / serveur ; navigateur en plus) |
|---|---|
| Ctrl + Maj + S allume et éteint | cœur Rust (fil du raccourci, état partagé) |
| Le cercle suit le curseur ; le reste est assombri, tous les écrans | cœur Rust (boucle du calque, une fenêtre sombre par écran) |
| Les clics traversent | fenêtres du projecteur transparentes aux clics (`WS_EX_TRANSPARENT`, comme l'anneau) |
| Effets coupés : projecteur éteint, raccourci sans effet | cœur Rust (la boucle du calque lit `EffectsState`) |
| Raccourci déjà pris : notification une fois | cœur Rust (démarrage, `Notifier` existant) |

### Sécurité

- **Secrets** : aucun
- **Formulaires** : aucun
- **Checklist** : S8 (aucune nouvelle bibliothèque) ; S9 (la position du curseur n'est pas gardée) ; S11 (notification sans code d'erreur)

### Arbitrages

- **Ce que ce changement peut casser** : le raccourci Ctrl + Maj + R (le fil du raccourci est élargi à deux combinaisons) ; la fluidité de l'anneau (une fenêtre par écran en plus). T23 vérifie que Ctrl + Maj + R démarre toujours l'enregistrement ; le test groupé vérifie la fluidité.
- **Autre façon envisagée** : redessiner une image plein écran avec un trou à chaque image (`UpdateLayeredWindow`) ; écartée : trop lourde en 4K à 60 i/s. Retenu : une fenêtre sombre à opacité uniforme par écran, percée d'une région ronde (`SetWindowRgn`) déplacée à chaque image, sans redessin.

### Fichiers

Organisation générale : voir « Organisation des fichiers » dans `docs/technical.md`.

| Fichier | À créer / à modifier | Rôle |
|---|---|---|
| `src-tauri/src/features/overlay/domain/spotlight.rs` | à créer | état du projecteur : allumé, rayon, opacité visée, fondu (calcul de l'opacité à un instant) |
| `src-tauri/src/features/overlay/infrastructure/spotlight_layer.rs` | à créer | une fenêtre sombre par écran, percée d'un cercle autour du curseur, transparente aux clics |
| `src-tauri/src/features/overlay/infrastructure/overlay_window.rs` | à modifier | la boucle du calque place et montre le projecteur ; le cache quand les effets sont coupés |
| `src-tauri/src/features/overlay/mod.rs` | à modifier | état partagé du projecteur (`SpotlightState`) |
| `src-tauri/src/features/input/infrastructure/hotkey.rs` | à modifier | le fil des raccourcis pose Ctrl + Maj + R et Ctrl + Maj + S, chacun avec son action, et dit lequel est pris |
| `src-tauri/src/startup.rs` | à modifier | démarre le raccourci du projecteur ; notification s'il est pris |
| `src-tauri/src/features/recording/domain/notice.rs` | à modifier | texte de la notification « raccourci du projecteur déjà pris » |

Classes et patrons de conception : `Spotlight` (domaine : allumé, fondu, opacité à un instant) · `SpotlightState` (état partagé, comme `EffectsState`) · `SpotlightLayer` (infrastructure, une fenêtre par écran)

### Cas limites et états à couvrir

| Cas | Ce que vit la personne | Tâche | Preuve |
|---|---|---|---|
| Ctrl + Maj + S pressé pendant un enregistrement | le projecteur s'allume, l'enregistrement continue, la vidéo le montre | T23 | @manuel |
| Clic dans la zone assombrie | l'application reçoit le clic | T23 | @manuel |
| Curseur masqué par Windows (vidéo plein écran, saisie) | le projecteur reste allumé, le cercle reste au dernier endroit | T23 | @manuel |
| Deux écrans d'échelles différentes | les deux écrans assombris, cercle de même taille apparente | T24 | @manuel |
| Écran branché ou débranché, projecteur allumé | les écrans présents sont assombris dès l'image suivante | T24 | @manuel |
| Effets coupés pendant que le projecteur est allumé | fondu vers l'écran normal ; Ctrl + Maj + S sans effet | T24 | @manuel |
| Ctrl + Maj + S pressé deux fois très vite | le fondu repart dans l'autre sens, sans clignotement | T24 | @manuel |
| Ctrl + Maj + S déjà pris par une autre application | une notification au lancement ; Ctrl + Maj + R marche toujours | T24 | @manuel |
| Wouzz relancé | projecteur éteint | T24 | @manuel |

## Tâches

> US terminée quand : Ctrl + Maj + S assombrit tous les écrans sauf un cercle autour du curseur, qui le suit, avec un fondu bref ; les clics traversent ; un enregistrement continue et montre le projecteur.

- [x] **T23 – Allumer le projecteur par Ctrl + Maj + S, le cercle suit le curseur** · US-008
  - Objectif : sur l'écran du curseur, Ctrl + Maj + S assombrit tout sauf un cercle autour du curseur, qui le suit ; une seconde pression rend l'écran normal ; les clics atteignent l'application
  - Dépend de : — (T1 à T12 terminées)
  - Fichiers : à créer : `src-tauri/src/features/overlay/domain/spotlight.rs`, `src-tauri/src/features/overlay/infrastructure/spotlight_layer.rs` · à modifier : `src-tauri/src/features/overlay/infrastructure/overlay_window.rs`, `src-tauri/src/features/overlay/mod.rs`, `src-tauri/src/features/input/infrastructure/hotkey.rs`, `src-tauri/src/startup.rs`, `src-tauri/src/features/overlay/infrastructure/screen.rs` (écart : bornes complètes de l'écran)
  - Vérification : US-008 critère 1 – Ctrl + Maj + S : l'écran s'assombrit sauf un cercle qui suit la souris ; US-008 critère 2 – nouvel appui : écran normal ; US-008 critère 3 – clic sur l'onglet « Données » d'Excel dans la zone sombre : il s'ouvre ; Ctrl + Maj + R démarre toujours l'enregistrement
  - Tests : aucun (rythme rapide : comportement visible, scénarios `@manuel`)
  - Attention : la fenêtre du projecteur reste sous l'anneau, les ondes et le bandeau des touches ; transparente aux clics comme l'anneau (`WS_EX_TRANSPARENT`, `WS_EX_NOACTIVATE`) ; jamais protégée de la capture

- [x] **T24 – Assombrir tous les écrans, en fondu, selon l'état des effets** · US-008
  - Objectif : tous les écrans sont assombris ; le projecteur apparaît et disparaît en fondu (environ 0,2 s) ; couper les effets l'éteint et rend Ctrl + Maj + S sans effet ; éteint au lancement ; une notification si Ctrl + Maj + S est déjà pris
  - Dépend de : T23
  - Fichiers : à modifier : `src-tauri/src/features/overlay/infrastructure/spotlight_layer.rs`, `src-tauri/src/features/overlay/domain/spotlight.rs`, `src-tauri/src/features/recording/domain/notice.rs`, `src-tauri/src/startup.rs`, `src-tauri/src/features/overlay/infrastructure/screen.rs` (écart : liste des écrans), `src-tauri/src/features/overlay/infrastructure/overlay_window.rs` (écart : fondu à la coupure des effets)
  - Vérification : US-008 critère 1 – deux écrans : les deux assombris ; enregistrement : la vidéo montre le projecteur et l'enregistrement continue ; US-008 critère 2 – effets coupés depuis l'icône : écran normal, Ctrl + Maj + S sans effet ; Wouzz relancé : éteint
  - Tests : aucun (rythme rapide : comportement visible, scénarios `@manuel`)

## Points d'attention

| Risque | Tâche | Ce qu'on prévoit |
|---|---|---|
| Fluidité : une fenêtre de la taille de l'écran, déplacée à chaque image | T23 | opacité uniforme et région percée, sans redessin de pixels ; région recalculée seulement quand le curseur bouge |
| Ctrl + Maj + S pris par un logiciel (« Enregistrer sous ») : Wouzz le masque tant qu'il tourne | T24 | modifiable avec US-018 ; notification au lancement s'il est déjà pris |

## Choix faits par Pulse

- T23 · projecteur : cercle de 160 px de rayon (à 100 %), reste de l'écran en graphite-950 à 60 % · Autre possibilité : un rayon plus petit (120 px) ou un voile plus léger (40 %) · Raison : ni la spec ni `docs/design.md` § 9 ne fixent ces valeurs ; ce sont deux constantes de `spotlight.rs`, faciles à changer · **Gardé par la personne (2026-12-09)**
- T23 · bord du cercle à pixels francs (région Windows), sans lissage · Autre possibilité : bord lissé par une image redessinée à chaque mouvement · Raison : l'approche retenue par le plan (fluidité en 4K) · **Gardé par la personne (2026-12-09)**
- T24 · écrans branchés ou débranchés relevés toutes les 0,5 s tant que le projecteur est visible · Autre possibilité : écouter le message Windows de changement d'affichage · Raison : plus simple, sans fenêtre de messages en plus ; délai de 0,5 s au plus · **Gardé par la personne (2026-12-09)**

## Journal

> Une ligne par événement (règles de réalisation) : tâche enregistrée, plan validé ou modifié, correction, annulation, test groupé. La remarque est obligatoire pour un mode autonome, un test reporté ou non concluant, une relecture absente ou un constat laissé sans correction.

| Date | Tâche | Commit | Remarque (écart, limite connue, idée pour plus tard) |
|---|---|---|---|
| 2026-12-07 | — | — | plan validé ; avertissements gardés : T23 (6 fichiers) et T24 (4 fichiers), un découpage plus fin laisserait une tâche sans rien de visible |
| 2026-12-07 | T23 | feat(T23): allume le projecteur par ctrl + maj + s | mode autonome · test reporté · rythme rapide · relecture de l'US à la fin ; écart : `screen.rs` (bornes complètes de l'écran) |
| 2026-12-07 | T24 | feat(T24): assombrit tous les écrans en fondu | mode autonome · test reporté · rythme rapide · relecture de l'US à la fin ; écarts : `screen.rs` (liste des écrans), `overlay_window.rs` (fondu à la coupure des effets) |
| 2026-12-07 | US-008 | fix(US-008): garde le projecteur sous le bandeau et chaque raccourci à part | correction : 6 constats de la relecture de l'US (3 Haute, 1 Moyenne, 2 Basse) ; relecture de contrôle validée ; test groupé à venir |
| 2026-12-09 | US-008 | 2863011…e435355 | test groupé conforme sur l'installeur du 2026-12-09 (12:41) ; 3 choix faits par Pulse gardés ; corrections du test groupé : Réglages plus hauts, effets coupés au lancement, raccourcis de Wouzz masqués dans le bandeau |
