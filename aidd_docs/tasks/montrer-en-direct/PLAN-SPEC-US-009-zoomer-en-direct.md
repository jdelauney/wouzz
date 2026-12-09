# Plan – Wouzz – US-009 Zoomer en direct

> Produit par `/pulse:plan` le 2026-12-07 à partir de `SPEC-US-009-zoomer-en-direct.md` (même dossier, verrouillée) et de `docs/technical.md`.
> La spec dit **ce que** l'utilisateur obtient ; ce plan décide **comment** le construire (« Conception technique »), puis le découpe en tâches.
> Un plan par spec, donc par user story. Numéros de tâche uniques dans tout le projet : ce plan reprend après le plus grand `Tn` des autres plans de `aidd_docs/tasks/`.
> La tâche « Mettre en ligne la première version » figure uniquement dans le plan de la **dernière US Indispensable du parcours** (`docs/user-stories.md`).
> Statuts : `[ ]` à faire · `[~]` en cours · `[x]` terminé : c'est le tableau de suivi des tâches.
> Une tâche qui attend une décision de la personne porte la sous-ligne facultative `En pause : Q<n> (votre décision)`.
> Chaque tâche est petite (une seule chose visible à tester) et livre de la valeur (découpage vertical).

## Vue d'ensemble

- **US** : US-009 – Zoomer en direct · **Groupe** : Montrer en direct · **Priorité** : Essentiel
- **Tâches** : 3 (T25 à T27)
- **S'appuie sur** : US-008 (T23 : fil des raccourcis à plusieurs combinaisons), US-004 (capture de l'écran du curseur, image réduite par Wouzz)
- **Statut** : validé le 2026-12-07
- **Envoi** : local
- **En parallèle avec** : aucune

## Ordre des tâches

```mermaid
flowchart LR
    T25[T25 – Zoom par Ctrl + Maj + G, clic = retour] --> T26[T26 – Molette 1,5 à 4 fois]
    T26 --> T27[T27 – Zoom dans la vidéo, écrans, effets]
```

## Avant de commencer

- rien

## Conception technique

> D'après « Pile retenue », « Organisation des fichiers », « Données et contrôle d'accès » et « Secrets et variables d'environnement » de `docs/technical.md` : y renvoyer plutôt que les recopier.

### Pile et services

| Élément | Choix | Pourquoi (en une phrase) |
|---|---|---|
| Pile | Cœur Rust ; grossissement de l'écran par l'API Magnification de Windows (`windows` 0.101, plein écran : `MagSetFullscreenTransform`), piloté par un fil à 60 i/s ; molette lue par le hook souris existant ; raccourci par le fil des raccourcis de T23 | L'API grossit tout l'affichage (applications, anneau, effets), sans bibliothèque de plus. |
| Vidéo | Wouzz applique lui-même le même recadrage à chaque image capturée (centre et grossissement lus dans l'état partagé du zoom), avant la réduction à 1080 px qu'il fait déjà | La vidéo montre le zoom tel qu'à l'écran, que la capture voie ou non le grossissement de Windows. |
| Données | aucune donnée gardée : l'état du zoom vit en mémoire (dernier grossissement gardé jusqu'à la fermeture) | — |
| Services externes | aucun | 100 % local. |

### Écrans

| Écran de la spec | Adresse | Public ou réservé | Référencement (écran public) |
|---|---|---|---|
| Le zoom en direct | tout l'écran du curseur (présentation : sans objet) | réservé (PC du créateur) | sans objet |

Maquette : aucune · Design : `docs/design.md` (§ 10 : durées d'animation)

### Données

#### Zoom en direct

**Stockée** : en mémoire seulement

| Champ | Type | Obligatoire | Contrainte |
|---|---|---|---|
| actif | booléen partagé | oui | inactif au lancement |
| grossissement visé | nombre | oui | de 1,5 à 4, par pas de 0,5 ; 2 au premier usage |
| grossissement affiché | nombre | oui | rejoint le visé en douceur (environ 0,3 s) ; 1 quand le zoom s'arrête |
| centre | point de l'écran du curseur | oui | ramené pour que la zone grossie reste dans l'écran (aucune bande noire) |

**Contrôle d'accès vérifié** : sans objet (données sur le PC du créateur seulement)

### Où chaque règle est vérifiée

| Règle de la spec | Où (base / serveur ; navigateur en plus) |
|---|---|
| Grossissement entre 1,5 et 4, par pas de 0,5 | cœur Rust (domaine `LiveZoom`) |
| Zone grossie dans l'écran, sans bande noire | cœur Rust (domaine `LiveZoom`, centre ramené dans les limites de l'écran) |
| Clic pendant le zoom : retour à la normale, clic non transmis (Q1) | cœur Rust (hook souris : l'appui et son relâchement sont retenus, zoom actif seulement) |
| Molette avec Ctrl + Maj non transmise, seulement zoom actif | cœur Rust (hook souris : l'événement est retenu) |
| Effets coupés : zoom arrêté, raccourci sans effet | cœur Rust (lit `EffectsState`) |
| Vidéo identique à l'écran | cœur Rust (recadrage des images capturées) |

### Sécurité

- **Secrets** : aucun
- **Formulaires** : aucun
- **Checklist** : S8 (aucune nouvelle bibliothèque) ; S9 (la position du curseur n'est pas gardée) ; S11 (notification sans code d'erreur)

### Arbitrages

- **Ce que ce changement peut casser** : le hook souris (il retient désormais un événement : seulement la molette avec Ctrl + Maj, seulement zoom actif) ; la capture et la réduction des images (recadrage ajouté avant la réduction) ; Ctrl + Maj + R et Ctrl + Maj + S (même fil de raccourcis). T26 vérifie que la molette seule fait défiler ; T27 qu'une vidéo sans zoom reste identique.
- **Autre façon envisagée** : une fenêtre plein écran qui affiche une copie grossie de l'écran ; écartée : il faudrait capturer l'écran en permanence, et les clics tomberaient sous la copie, à côté de ce que le créateur vise.

### Fichiers

Organisation générale : voir « Organisation des fichiers » dans `docs/technical.md`.

| Fichier | À créer / à modifier | Rôle |
|---|---|---|
| `src-tauri/src/features/zoom/domain/live_zoom.rs` | à créer | règles du zoom : grossissement borné par pas, douceur, centre ramené dans l'écran, rectangle visible |
| `src-tauri/src/features/zoom/infrastructure/magnifier.rs` | à créer | fil du grossissement : `MagInitialize`, transformation plein écran à chaque image, transformation des entrées, remise à 1 à l'arrêt |
| `src-tauri/src/features/zoom/mod.rs` | à créer | état partagé du zoom (`LiveZoomState`), lu par le fil du grossissement, le hook souris et l'enregistrement |
| `src-tauri/src/lib.rs` | à modifier | déclare la fonctionnalité `zoom` ; arrêt du fil à la sortie |
| `src-tauri/src/startup.rs` | à modifier | raccourci Ctrl + Maj + G ; notification s'il est pris |
| `src-tauri/src/features/input/infrastructure/mouse_hook.rs` | à modifier | molette avec Ctrl + Maj, zoom actif : change le grossissement et n'est pas transmise |
| `src-tauri/src/features/recording/infrastructure/screen_recorder.rs` | à modifier | recadre chaque image selon l'état du zoom avant la réduction |
| `src-tauri/src/features/recording/infrastructure/frame_scaler.rs` | à modifier | réduction depuis un rectangle de l'image (recadrage) |
| `src-tauri/src/features/recording/domain/notice.rs` | à modifier | texte « raccourci du zoom déjà pris » |

Classes et patrons de conception : `LiveZoom` (domaine, valeurs pures : niveau, centre, rectangle visible à un instant) · `LiveZoomState` (état partagé, comme `EffectsState`) · `Magnifier` (infrastructure, son propre fil)

### Cas limites et états à couvrir

| Cas | Ce que vit la personne | Tâche | Preuve |
|---|---|---|---|
| Clic pendant le zoom | l'écran revient à la normale ; l'application ne reçoit rien | T25 | @manuel |
| Curseur dans un coin, zoom à 3 fois | pas de bande noire | T25 | @manuel |
| Ctrl + Maj + G pressé deux fois très vite | le zoom repart dans l'autre sens, sans à-coup | T25 | @manuel |
| Molette à 4 fois vers l'avant, à 1,5 vers l'arrière | rien ne change | T26 | @manuel |
| Molette sans Ctrl + Maj pendant le zoom | la page défile normalement | T26 | @manuel |
| Molette avec Ctrl + Maj, zoom inactif | l'application la reçoit (Wouzz ne retient rien) | T26 | @manuel |
| Zoom pendant un enregistrement | la vidéo montre le zoom comme à l'écran | T27 | @manuel |
| Curseur passé sur un autre écran | le zoom suit le curseur | T27 | @manuel |
| Effets coupés zoom actif | retour à la normale ; Ctrl + Maj + G sans effet | T27 | @manuel |
| Wouzz quitté zoom actif | l'écran revient à la normale | T25 | @manuel |
| Raccourci déjà pris | notification au lancement | T27 | @manuel |

## Tâches

> US terminée quand : Ctrl + Maj + G grossit l'écran du curseur en douceur, la zone grossie suit la souris, un clic ramène à la normale, la molette règle le grossissement de 1,5 à 4 fois, et la vidéo montre le zoom comme à l'écran.

- [x] **T25 – Zoomer par Ctrl + Maj + G autour du curseur ; un clic ramène à la normale** · US-009
  - Objectif : Ctrl + Maj + G grossit l'écran 2 fois autour du curseur, en douceur ; la zone suit la souris sans bande noire aux bords ; pendant le zoom, un clic ramène l'écran à la normale sans atteindre l'application (Q1) ; un second appui revient aussi à la normale
  - Dépend de : T23
  - Fichiers : à créer : `src-tauri/src/features/zoom/domain/live_zoom.rs`, `src-tauri/src/features/zoom/infrastructure/magnifier.rs`, `src-tauri/src/features/zoom/mod.rs` · à modifier : `src-tauri/src/lib.rs`, `src-tauri/src/startup.rs`, `src-tauri/src/features/input/infrastructure/mouse_hook.rs` · écarts : `hotkey.rs` (Ctrl + Maj + G), `Cargo.toml` (feature `Win32_UI_Magnification` du crate `windows` déjà présent)
  - Vérification : US-009 critère 1 – Ctrl + Maj + G dans les options de Word : l'écran grossit 2 fois autour du curseur, suit la souris ; un clic sur une case grossie : l'écran revient à la normale, la case n'est pas cochée ; coin de l'écran : pas de bande noire ; nouvel appui : retour en douceur ; Wouzz quitté pendant le zoom : écran normal
  - Tests : aucun (rythme rapide : comportement visible, scénarios `@manuel`)
  - Attention : pas de `MagSetInputTransform` (exige `uiAccess`, Q1) ; le hook souris retient l'appui et le relâchement du clic qui arrête le zoom, seulement zoom actif, sans délai ni verrou ; toujours remettre la transformation à 1 à l'arrêt, à la sortie et au lancement suivant

- [x] **T26 – Régler le grossissement à la molette, Ctrl + Maj maintenus** · US-009
  - Objectif : zoom actif, la molette avec Ctrl + Maj fait passer de 1,5 à 4 fois par pas de 0,5, sans faire défiler l'application ; le dernier grossissement est repris au zoom suivant
  - Dépend de : T25
  - Fichiers : à modifier : `src-tauri/src/features/input/infrastructure/mouse_hook.rs`, `src-tauri/src/features/zoom/domain/live_zoom.rs`, `src-tauri/src/features/zoom/mod.rs`
  - Vérification : US-009 critère 2 – un cran vers l'avant à 2 fois : 2,5 fois ; à 4 fois : reste 4 ; à 1,5 vers l'arrière : reste 1,5 ; page web : ne défile pas ; molette seule : la page défile ; zoom relancé : même grossissement
  - Tests : aucun (rythme rapide : comportement visible, scénarios `@manuel`)
  - Attention : le hook retient seulement la molette avec Ctrl + Maj enfoncés **et** zoom actif ; tout le reste passe par `CallNextHookEx`, sans délai (le hook bas niveau a un délai maximal imposé par Windows)

- [x] **T27 – Voir le zoom dans la vidéo, sur l'écran du curseur, selon l'état des effets** · US-009
  - Objectif : pendant un enregistrement, la vidéo montre le zoom comme à l'écran ; le zoom suit le curseur d'un écran à l'autre ; effets coupés, il s'arrête et Ctrl + Maj + G n'a pas d'effet ; notification si le raccourci est pris
  - Dépend de : T26
  - Fichiers : à modifier : `src-tauri/src/features/recording/infrastructure/screen_recorder.rs`, `src-tauri/src/features/recording/infrastructure/frame_scaler.rs`, `src-tauri/src/features/recording/domain/notice.rs`, `src-tauri/src/features/zoom/infrastructure/magnifier.rs`
  - Vérification : US-009 critère 3 – enregistrer en zoomant sur une case, arrêter le zoom : la vidéo montre la case grossie puis l'écran normal, sans double grossissement ; deux écrans : le zoom suit le curseur ; effets coupés : retour à la normale, raccourci sans effet
  - Tests : aucun (rythme rapide : comportement visible, scénarios `@manuel`)
  - Attention : si la capture voit déjà le grossissement de Windows, ne pas recadrer une seconde fois (vérifier sur une vidéo, et le noter dans la mémoire technique) ; une vidéo enregistrée sans zoom doit rester identique

## Points d'attention

| Risque | Tâche | Ce qu'on prévoit |
|---|---|---|
| Clics sur l'écran grossi impossibles sans signature (`uiAccess`) | T25 | tranché (Q1) : un clic ramène d'abord l'écran à la normale |
| Écran laissé grossi après un arrêt brutal de Wouzz | T25 | remise à 1 à l'arrêt, à la sortie et au lancement suivant |
| Double grossissement dans la vidéo | T27 | vérifié sur une vidéo, recadrage seulement si la capture ne voit pas le zoom |

## Questions en attente

- [x] Q1 · T25 · Windows ne laisse un clic atteindre l'élément grossi que si Wouzz est signé avec un certificat de code et installé dans Program Files (privilège `uiAccess`, doc Microsoft de `MagSetInputTransform`) ; sans cela, le clic part à l'endroit non grossi. Que faire du clic pendant le zoom ? · Options : un clic ramène d'abord l'écran à la normale (spec et plan modifiés, sans signature) / signer Wouzz avec uiAccess (certificat payant, installeur modifié, ne marche pas en `tauri dev`) / essayer d'abord un prototype où Wouzz replace le pointeur réel sous l'élément visé (non prouvé, le pointeur peut sauter) · Recommandé : un clic ramène d'abord l'écran à la normale · Rien mis de côté (aucun code écrit) · Réponse : un clic ramène d'abord l'écran à la normale (2026-12-07)

## Ajouts proposés par Pulse

- Q1 (2026-12-07, décidé par vous) : pendant le zoom, un clic ramène d'abord l'écran à la normale ; T25 réécrite (objectif, vérification, `mouse_hook.rs` ajouté) ; règle de la spec et de l'US mise à jour.

## Choix faits par Pulse

- T25 · le clic qui arrête le zoom est retenu (ni gauche, ni droit, ni milieu n'atteignent l'application), seulement l'appui qui arrête le zoom et son relâchement · Autre possibilité : transmettre le clic après le retour à la normale · Raison : après le retour, le pointeur réel n'est pas forcément sur ce que le créateur visait à l'écran grossi ; un clic à côté serait pire qu'un clic retenu
- T27 · Wouzz recadre lui-même chaque image de la vidéo selon le zoom affiché (`CAPTURE_SEES_MAGNIFIER = false`) · Autre possibilité : laisser la capture voir le grossissement de Windows · Raison : aucune source fiable pour Windows Graphics Capture ; les témoignages (OBS) disent que la capture ne voit pas le grossisseur ; une vidéo au test groupé tranche

## Journal

> Une ligne par événement (règles de réalisation) : tâche enregistrée, plan validé ou modifié, correction, annulation, test groupé. La remarque est obligatoire pour un mode autonome, un test reporté ou non concluant, une relecture absente ou un constat laissé sans correction.

| Date | Tâche | Commit | Remarque (écart, limite connue, idée pour plus tard) |
|---|---|---|---|
| 2026-12-07 | — | — | plan validé ; avertissements gardés : T25 (5 fichiers) et T27 (4 fichiers) |
| 2026-12-07 | T25 | — | plan modifié : Q1 tranchée par vous, un clic pendant le zoom ramène l'écran à la normale (pas de `uiAccess`) ; `mouse_hook.rs` ajouté à T25 |
| 2026-12-07 | T25 | feat(T25): grossit l'écran par ctrl + maj + g, un clic le ramène | mode autonome · test reporté · rythme rapide · relecture de l'US à la fin ; écarts : `hotkey.rs`, `Cargo.toml` (feature du crate `windows`) ; 14 tests unitaires, suite lib verte (114) |
| 2026-12-07 | T26 | feat(T26): règle le zoom à la molette avec ctrl + maj | mode autonome · test reporté · rythme rapide · relecture de l'US à la fin ; 9 tests unitaires, suite lib verte (123) ; `live_zoom.rs` à 307 lignes, à revoir à l'examen |
| 2026-12-07 | T27 | feat(T27): montre le zoom dans la vidéo et suit l'état des effets | mode autonome · test reporté · rythme rapide · relecture de l'US à la fin ; écarts : `wheel.rs` et `visible_area.rs` créés, `zoom/mod.rs`, `startup.rs`, `lib.rs`, `shared_recording.rs` ; limite connue : la capture voit-elle le grossissement de Windows ? pari « non » (`CAPTURE_SEES_MAGNIFIER = false`), à trancher sur une vidéo au test groupé ; suite lib verte (135) |
| 2026-12-07 | US-009 | fix(US-009): retient les clics pendant le fondu et cale le zoom multi-écran | correction : 6 constats de la relecture de l'US (4 Moyenne, 2 Basse) ; 2 Basse écartés (lissage de la vidéo, Ctrl + Maj + D pendant le zoom : à observer au test) ; suite lib verte (138) |
| 2026-12-07 | US-009 | fix(US-009): cale le zoom sur l'écran du curseur | relecture de contrôle : décalages corrigés à tort (origine du bureau virtuel) ; 2e cycle : origine de l'écran du curseur, tests écran à gauche, principal, à droite ; suite verte (lib 138), clippy et fmt propres ; à confirmer au test groupé avec deux écrans |
| 2026-12-09 | US-009 | e435355 | test groupé conforme sur l'installeur du 2026-12-09 (12:41) : vidéo grossie une seule fois (pari `CAPTURE_SEES_MAGNIFIER = false` confirmé), deux écrans, clic qui ramène à la normale gardé ; ajout T77 (bulle compensée pendant le zoom) conforme |
