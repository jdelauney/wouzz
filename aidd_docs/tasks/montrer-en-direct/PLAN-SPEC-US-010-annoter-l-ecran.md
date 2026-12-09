# Plan – Wouzz – US-010 Annoter l'écran

> Produit par `/pulse:plan` le 2026-12-07 à partir de `SPEC-US-010-annoter-l-ecran.md` (même dossier, verrouillée) et de `docs/technical.md`.
> La spec dit **ce que** l'utilisateur obtient ; ce plan décide **comment** le construire (« Conception technique »), puis le découpe en tâches.
> Un plan par spec, donc par user story. Numéros de tâche uniques dans tout le projet : ce plan reprend après le plus grand `Tn` des autres plans de `aidd_docs/tasks/`.
> La tâche « Mettre en ligne la première version » figure uniquement dans le plan de la **dernière US Indispensable du parcours** (`docs/user-stories.md`).
> Statuts : `[ ]` à faire · `[~]` en cours · `[x]` terminé : c'est le tableau de suivi des tâches.
> Une tâche qui attend une décision de la personne porte la sous-ligne facultative `En pause : Q<n> (votre décision)`.
> Chaque tâche est petite (une seule chose visible à tester) et livre de la valeur (découpage vertical).

## Vue d'ensemble

- **US** : US-010 – Annoter l'écran · **Groupe** : Montrer en direct · **Priorité** : Essentiel
- **Tâches** : 2 (T28 à T29)
- **S'appuie sur** : US-008 (T23 : fil des raccourcis à plusieurs combinaisons), US-001 (calque d'effets, tous les écrans)
- **Statut** : validé le 2026-12-07
- **Envoi** : local
- **En parallèle avec** : aucune

## Ordre des tâches

```mermaid
flowchart LR
    T28[T28 – Dessiner en maintenant Ctrl + Maj + D] --> T29[T29 – Échap, écrans, état des effets]
```

## Avant de commencer

- rien

## Conception technique

> D'après « Pile retenue », « Organisation des fichiers », « Données et contrôle d'accès » et « Secrets et variables d'environnement » de `docs/technical.md` : y renvoyer plutôt que les recopier.

### Pile et services

| Élément | Choix | Pourquoi (en une phrase) |
|---|---|---|
| Pile | Cœur Rust ; une couche « annotations » du calque Win32 + Direct2D de US-001 : une fenêtre en couches par écran, redessinée seulement quand un trait change ; appui de Ctrl + Maj + D par le fil des raccourcis de T23, relâchement lu par l'état des touches à chaque image | Le calque est capturé dans la vidéo, et le redessin à la demande reste léger. |
| Données | aucune donnée gardée : les traits vivent en mémoire jusqu'à Échap | — |
| Services externes | aucun | 100 % local. |

### Écrans

| Écran de la spec | Adresse | Public ou réservé | Référencement (écran public) |
|---|---|---|---|
| Les annotations | dans le calque d'effets (présentation : sans objet) | réservé (PC du créateur) | sans objet |

Maquette : aucune · Design : `docs/design.md` (§ 9 « Effets à l'écran » ; `--rouge-500`, liseré sombre)

### Données

#### Annotation

**Stockée** : en mémoire seulement, jusqu'à Échap ou aux effets coupés

| Champ | Type | Obligatoire | Contrainte |
|---|---|---|---|
| points | liste de points de l'écran virtuel | oui | au moins 2 points pour être dessiné ; points trop proches regroupés |
| écran | écran où le trait a commencé | oui | le trait reste sur cet écran |
| couleur, épaisseur | rouge corail, 4 px à 96 ppp (mis à l'échelle de l'écran) | oui | — |

**Contrôle d'accès vérifié** : sans objet (données sur le PC du créateur seulement)

### Où chaque règle est vérifiée

| Règle de la spec | Où (base / serveur ; navigateur en plus) |
|---|---|
| Raccourci maintenu : la souris dessine et ne clique pas | cœur Rust (fenêtre d'annotation qui prend la souris seulement pendant le maintien) |
| Raccourci relâché : les clics traversent | cœur Rust (fenêtre redevenue transparente aux clics) |
| Échap efface tout, retenu seulement s'il y a des annotations | cœur Rust (hook clavier : retient Échap seulement si des traits existent) |
| Effets coupés : traits effacés, raccourci sans effet | cœur Rust (boucle du calque, `EffectsState`) |
| Raccourci déjà pris : notification | cœur Rust (démarrage, `Notifier` existant) |

### Sécurité

- **Secrets** : aucun
- **Formulaires** : aucun
- **Checklist** : S8 (aucune nouvelle bibliothèque) ; S9 (traits non gardés) ; S11 (notification sans code d'erreur) ; règle propre au projet : le hook clavier ne journalise jamais une touche

### Arbitrages

- **Ce que ce changement peut casser** : le hook clavier (il retient désormais Échap, seulement avec des traits à l'écran ; l'affichage des touches et le masquage des mots de passe ne changent pas) ; les clics (la fenêtre d'annotation ne prend la souris que pendant le maintien). T28 vérifie qu'un clic ordinaire atteint Excel ; les tests d'intégration existants du masquage restent verts.
- **Autre façon envisagée** : retenir les clics dans le hook souris pendant le maintien ; écartée : le curseur ne pourrait pas devenir un crayon, et un appui retenu sans son relâchement peut bloquer certaines applications.

### Fichiers

Organisation générale : voir « Organisation des fichiers » dans `docs/technical.md`.

| Fichier | À créer / à modifier | Rôle |
|---|---|---|
| `src-tauri/src/features/overlay/domain/annotation.rs` | à créer | traits : ajout de points, regroupement des points trop proches, écran d'origine, tout effacer |
| `src-tauri/src/features/overlay/infrastructure/annotation_layer.rs` | à créer | une fenêtre par écran : dessin des traits, prise de la souris pendant le maintien (curseur crayon), transparente aux clics sinon |
| `src-tauri/src/features/overlay/infrastructure/overlay_window.rs` | à modifier | la boucle du calque lit le maintien de Ctrl + Maj + D, l'état des effets, et pilote la couche |
| `src-tauri/src/features/overlay/mod.rs` | à modifier | état partagé des annotations (des traits existent ou non), lu par le hook clavier |
| `src-tauri/src/startup.rs` | à modifier | raccourci Ctrl + Maj + D ; notification s'il est pris |
| `src-tauri/src/features/input/infrastructure/keyboard_hook.rs` | à modifier | Échap retenu seulement si des traits existent, et vide alors la couche |
| `src-tauri/src/features/recording/domain/notice.rs` | à modifier | texte « raccourci d'annotation déjà pris » |

Classes et patrons de conception : `Annotations` (domaine : liste de traits, règles d'ajout et d'effacement) · `AnnotationsState` (état partagé) · `AnnotationLayer` (infrastructure)

### Cas limites et états à couvrir

| Cas | Ce que vit la personne | Tâche | Preuve |
|---|---|---|---|
| Ctrl + Maj + D relâché en plein trait | le trait s'arrête là, la souris redevient normale | T28 | @manuel |
| Simple clic, raccourci maintenu | rien n'est cliqué ; un point n'est pas dessiné | T28 | @manuel |
| Curseur qui passe d'un écran à l'autre en traçant | le trait reste sur l'écran où il a commencé | T29 | @manuel |
| Échap sans annotation | l'application reçoit Échap | T29 | @manuel |
| Échap dans un champ de mot de passe avec des traits | les traits s'effacent ; aucune touche affichée | T29 | @manuel |
| Effets coupés avec des traits | les traits disparaissent ; raccourci sans effet | T29 | @manuel |
| Beaucoup de traits (une minute de dessin) | l'affichage reste fluide | T28 | @manuel |
| Raccourci déjà pris | notification au lancement | T29 | @manuel |

## Tâches

> US terminée quand : Ctrl + Maj + D maintenu, le créateur dessine en rouge corail sur n'importe quel écran ; relâché, les clics passent et les traits restent ; Échap les efface ; la vidéo les montre.

- [x] **T28 – Dessiner en maintenant Ctrl + Maj + D, cliquer normalement une fois relâché** · US-010
  - Objectif : Ctrl + Maj + D maintenu, le curseur devient un crayon et la souris trace en rouge corail sans cliquer ; relâché, la souris clique normalement et les traits restent visibles, à l'écran et dans la vidéo
  - Dépend de : T23
  - Fichiers : à créer : `src-tauri/src/features/overlay/domain/annotation.rs`, `src-tauri/src/features/overlay/infrastructure/annotation_layer.rs` · à modifier : `src-tauri/src/features/overlay/infrastructure/overlay_window.rs`, `src-tauri/src/features/overlay/mod.rs`, `src-tauri/src/startup.rs` · écarts : `annotation_canvas.rs`, `annotation_window.rs`, `annotation_cursor.rs`, `physical_input.rs`, `frame_pacing.rs` créés (fichiers sous 300 lignes), `hotkey.rs` (Ctrl + Maj + D), `layered_window.rs` (bascule clic-à-travers)
  - Vérification : US-010 critère 1 – maintenir Ctrl + Maj + D et entourer F12 : cercle rouge, F12 non sélectionnée ; pendant un enregistrement : la vidéo montre le cercle ; US-010 critère 3 – relâché, clic sur B3 : B3 sélectionnée, rien n'est dessiné, le cercle reste
  - Tests : aucun (rythme rapide : comportement visible, scénarios `@manuel`)
  - Attention : une fenêtre en couches laisse passer la souris sur ses pixels transparents : pendant le maintien, la couche doit couvrir l'écran d'un fond presque invisible (alpha 1) pour recevoir la souris ; jamais protégée de la capture ; sous l'anneau et les ondes

- [x] **T29 – Tout effacer par Échap, dessiner sur chaque écran, suivre l'état des effets** · US-010
  - Objectif : Échap efface tous les traits, et n'est retenu que s'il y en a ; un trait reste sur l'écran où il a commencé ; couper les effets efface les traits et rend Ctrl + Maj + D sans effet ; notification si le raccourci est pris
  - Dépend de : T28
  - Fichiers : à modifier : `src-tauri/src/features/input/infrastructure/keyboard_hook.rs`, `src-tauri/src/features/overlay/infrastructure/annotation_layer.rs`, `src-tauri/src/features/recording/domain/notice.rs`, `src-tauri/src/startup.rs` · écarts : `overlay/mod.rs` (demande d'effacement), `screen_annotations.rs` créé (sous 300 lignes), `overlay_window.rs` (commentaire)
  - Vérification : US-010 critère 2 – deux traits puis Échap : tout disparaît ; sans trait, Échap ferme « Format de cellule » ; second écran : le trait y reste ; effets coupés : traits effacés, raccourci sans effet
  - Tests : aucun (rythme rapide : comportement visible, scénarios `@manuel`) ; les tests d'intégration existants `password_masking` restent verts
  - Attention : le hook clavier décide sans verrou ni attente (délai imposé par Windows) : il lit un booléen partagé et prévient le calque par le canal existant ; aucune touche journalisée

## Points d'attention

| Risque | Tâche | Ce qu'on prévoit |
|---|---|---|
| Échap volé à l'application | T29 | retenu seulement si des traits existent |
| Fenêtre d'annotation qui garde la souris après un relâchement manqué | T28 | relâchement relu à chaque image par l'état réel des touches, pas par un événement |

## Choix faits par Pulse

- T28 · curseur crayon dessiné par le code (32 × 32, sans lissage) · Autre possibilité : une image de curseur fournie · Raison : aucune ressource externe ; à changer dans `annotation_cursor.rs` seulement
- T28 · pendant le maintien, tous les écrans prennent la souris ; un trait reste sur l'écran où il a commencé · Autre possibilité : seul l'écran du curseur · Raison : le curseur peut passer d'un écran à l'autre pendant le maintien sans cliquer dans une application
- T29 · Échap qui efface n'apparaît pas dans l'affichage des touches ; seul Échap sans Ctrl, Maj ni Alt efface · Autre possibilité : afficher « Échap » aussi quand il efface · Raison : il n'atteint pas l'application ; Ctrl + Échap (menu Démarrer) reste intact
- Examen de l'US · pendant le maintien de Ctrl + Maj + D, aucun effet de clic (onde) au début d'un trait · Autre possibilité : garder l'onde · Raison : la spec dit « la souris dessine au lieu de cliquer » ; l'onde montrerait au spectateur un clic qui n'a pas lieu

## Journal

> Une ligne par événement (règles de réalisation) : tâche enregistrée, plan validé ou modifié, correction, annulation, test groupé. La remarque est obligatoire pour un mode autonome, un test reporté ou non concluant, une relecture absente ou un constat laissé sans correction.

| Date | Tâche | Commit | Remarque (écart, limite connue, idée pour plus tard) |
|---|---|---|---|
| 2026-12-07 | — | — | plan validé ; avertissements gardés : T28 (5 fichiers) et T29 (4 fichiers) |
| 2026-12-07 | T28 | feat(T28): dessine à l'écran en maintenant ctrl + maj + d | mode autonome · test reporté · rythme rapide · relecture de l'US à la fin ; écarts : 5 fichiers d'infrastructure créés pour rester sous 300 lignes, `hotkey.rs`, `layered_window.rs` ; 13 tests unitaires verts |
| 2026-12-07 | T29 | feat(T29): efface les annotations par échap et aux effets coupés | mode autonome · test reporté · rythme rapide · relecture de l'US à la fin ; écarts : `overlay/mod.rs`, `screen_annotations.rs`, `overlay_window.rs` ; tests lib (96) et `password_masking` (13) verts |
| 2026-12-07 | US-010 | fix(US-010): affiche les traits et allège le dessin des annotations | correction : 7 constats de la relecture de l'US (1 Critique, 2 Moyenne, 4 Basse) ; relecture de contrôle validée ; test groupé à venir |
| 2026-12-07 | US-010 | fix(US-010): retient les répétitions d'un échap qui a effacé | correction : constat Basse de la relecture de contrôle (second cycle) ; tests lib (100) et `password_masking` (13) verts |
| 2026-12-09 | US-010 | e435355 | test groupé conforme sur l'installeur du 2026-12-09 (12:41) ; raccourci d'annotation masqué dans le bandeau |
