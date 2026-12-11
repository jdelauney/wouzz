# Plan – Wouzz – US-034 Choisir le style des sous-titres

> Produit par `/pulse:spirc` (étape plan) le 2026-12-11 à partir de `SPEC-US-034-choisir-le-style-des-sous-titres.md` (même dossier, verrouillée) et de `docs/technical.md`.
> La spec dit **ce que** l'utilisateur obtient ; ce plan décide **comment** le construire (« Conception technique »), puis le découpe en tâches.
> Statuts : `[ ]` à faire · `[~]` en cours · `[x]` terminé : c'est le tableau de suivi des tâches.

## Vue d'ensemble

- **US** : US-034 – Choisir le style des sous-titres · **Groupe** : Caméra et sous-titres · **Priorité** : Essentiel
- **Tâches** : 3 (T79, T80, T86)
- **S'appuie sur** : US-013 (incrustation), US-016 (Réglages), US-033 (éditeur, inchangé)
- **Statut** : validé le 2026-12-11 (validation déléguée : objectif du créateur « sans me poser de questions »)
- **Envoi** : local (aucun dépôt distant relié)
- **En parallèle avec** : aucune (série réalisée à la suite)

## Ordre des tâches

```mermaid
flowchart LR
    T79[T79 – Rubrique Sous-titres] --> T80[T80 – Incrustation stylée]
```

## Avant de commencer

- rien

## Conception technique

> D'après « Pile retenue », « Organisation des fichiers » et « Données et contrôle d'accès » de `docs/technical.md`.

### Pile et services

| Élément | Choix | Pourquoi (en une phrase) |
|---|---|---|
| Pile | Rust + Tauri 2 (cœur), React 19 + shadcn/ui (Réglages), GDI pour l'incrustation (déjà en place, `caption_painter.rs`) | rien de nouveau à installer |
| Données | `%APPDATA%\Wouzz\settings.json`, nouveau bloc facultatif `caption_style` à côté de `appearance` | même fichier, même écriture atomique, sans toucher aux préréglages |
| Services externes | aucun | 100 % local |

### Écrans

| Écran de la spec | Adresse | Public ou réservé | Référencement (écran public) |
|---|---|---|---|
| Réglages > Sous-titres | fenêtre `settings`, nouvelle rubrique « Sous-titres » (`categories.ts`) | réservé (fenêtre de contrôle locale) | sans objet |

Maquette : aucune · Design : `docs/design.md` si présent (identité des Réglages existants). Motifs : choisir dans une liste (6 polices : liste déroulante `select.tsx` ; 4 tailles : boutons d'option `choice-radios` ; couleurs : `color-swatches` ; opacité : `value-slider`).

### Données

#### Style des sous-titres (`CaptionStyle`)

**Stockée** : dans `settings.json`, champ `caption_style` (facultatif, `#[serde(default)]`, omis tant qu'il vaut l'origine).

| Champ | Type | Obligatoire | Contrainte |
|---|---|---|---|
| `font` | enum `CaptionFont` | oui | SegoeUi (origine), Arial, Calibri, Verdana, Georgia, Consolas |
| `size` | enum `CaptionSize` | oui | Small (hauteur / 26), Medium (hauteur / 20, origine), Large (/ 16), ExtraLarge (/ 13) |
| `text_color` | `PaletteColor` | oui | une des 11 pastilles ; Blanc à l'origine |
| `background` | enum : Noir ou `PaletteColor` | oui | Noir (gris 16 actuel) à l'origine |
| `background_opacity` | entier en % | oui | 0 à 100, multiple de 5 ; 70 à l'origine |

**Contrôle d'accès vérifié** : sans objet (données sur le PC du créateur seul). Validation dans le cœur : la commande refuse toute valeur hors bornes.

### Où chaque règle est vérifiée

| Règle de la spec | Où (base / serveur ; navigateur en plus) |
|---|---|
| Le style suit le choix | cœur Rust : commande d'enregistrement, puis `CaptionPainter` lit le style |
| 🔒 Style abîmé : seul le style revient à l'origine | cœur Rust : lecture tolérante du seul champ `caption_style` (une erreur de lecture ou une valeur hors bornes donne l'origine), jamais `into_valid` du fichier entier |

### Sécurité

- **Secrets** : aucun
- **Formulaires** : la commande du cœur n'accepte que la fenêtre `settings` (comme `apply_setting`, `ensure_allowed`) et des valeurs fermées (énumérations, opacité 0 à 100 par 5).
- **Checklist** : S5 (validation des entrées dans le cœur), S11 (message clair sans chemin). Les autres : non concernés.

### Arbitrages

- **Ce que ce changement peut casser** : la lecture de `settings.json` (un ancien fichier sans `caption_style` doit rester lu tel quel : test US-034-3/4) ; l'incrustation US-013 (le style d'origine doit donner exactement la vidéo d'avant : tests existants `burn_layout.rs`, `subtitled_video*.rs` relancés).
- **Autre façon envisagée** : mettre le style dans `Appearance` (donc dans les préréglages) ; écartée : un style abîmé y ferait repartir tout le fichier du défaut, et la spec veut un style indépendant du préréglage.

### Fichiers

Organisation générale : voir « Organisation des fichiers » dans `docs/technical.md`.

| Fichier | À créer / à modifier | Rôle |
|---|---|---|
| `src-tauri/src/features/settings/domain/caption_style.rs` | à créer | type `CaptionStyle`, origine, bornes, lecture tolérante |
| `src-tauri/src/features/settings/domain/settings.rs` | à modifier | champ `caption_style` |
| `src-tauri/src/features/settings/infrastructure/appearance_commands.rs` | à modifier | lire et enregistrer le style depuis la fenêtre `settings` |
| `src-tauri/src/lib.rs` | à modifier | déclarer les commandes |
| `src/shared/lib/settings-api.ts` | à modifier | type et appels du style |
| `src/features/settings/ui/categories.ts` | à modifier | rubrique « Sous-titres » |
| `src/features/settings/ui/containers/settings.tsx` | à modifier | brancher la rubrique |
| `src/features/settings/ui/sections/captions-style-section.tsx` | à créer | les 5 choix et l'aperçu |
| `src-tauri/src/features/captions/domain/burn_layout.rs` | à modifier | diviseur de hauteur selon la taille |
| `src-tauri/src/features/captions/infrastructure/caption_painter.rs` | à modifier | police, couleurs et opacité reçues du style |
| `src-tauri/src/features/captions/infrastructure/subtitled_video.rs` | à modifier | transmettre le style au dessin |
| `src-tauri/tests/caption_style.rs` | à créer | tests d'intégration US-034 |

Classes : `CaptionStyle` (valeur, porte bornes et origine) · `CaptionPainter::new(size, &CaptionStyle)`.

### Cas limites et états à couvrir

| Cas | Ce que vit la personne | Tâche | Preuve |
|---|---|---|---|
| ancien `settings.json` sans `caption_style` | style d'origine, rien d'autre ne change | T79 | test « US-034-3 » |
| opacité 250 ou police inconnue dans le fichier | style d'origine, anneau et autres réglages gardés | T79 | test « US-034-4 » |
| fond à 0 % | texte sans bandeau visible | T80 | @manuel US-034-2 |
| opacité 100 % | bandeau plein, sans débordement du calcul (`255 - opacité` jamais négatif) | T80 | test d'intégration T80 |
| Très grande taille et 3 lignes | les répliques restent dans l'image (mise en page existante de 3 lignes à 90 % de la largeur) | T80 | test « US-034-1 » (taille) + @manuel |
| changement pendant un enregistrement | même règle que les autres réglages (US-016) | T79 | @manuel |

## Tâches

> US terminée quand : le créateur règle le style dans Réglages > Sous-titres, le voit dans l'aperçu, le retrouve au redémarrage, et la vidéo sous-titrée suivante le montre.

- [x] **T79 – Régler le style des sous-titres dans les Réglages** · US-034
  - Objectif : le créateur ouvre Réglages > Sous-titres, choisit police, taille, couleurs et opacité, voit l'aperçu suivre, et retrouve ses choix au redémarrage.
  - Dépend de : —
  - Fichiers : à créer : `src-tauri/src/features/settings/domain/caption_style.rs`, `src/features/settings/ui/sections/captions-style-section.tsx`, `src-tauri/tests/caption_style.rs` · à modifier : `src-tauri/src/features/settings/domain/settings.rs`, `src-tauri/src/features/settings/infrastructure/appearance_commands.rs`, `src-tauri/src/lib.rs`, `src/shared/lib/settings-api.ts`, `src/features/settings/ui/categories.ts`, `src/features/settings/ui/containers/settings.tsx` · écart : `src-tauri/src/features/settings/mod.rs` (service : lire et garder le style), `src/features/settings/ui/containers/captions-pane.tsx` (conteneur de la rubrique, comme les autres rubriques), `src/features/settings/ui/containers/settings.test.tsx` (onze rubriques au lieu de dix)
  - Attention (taille) : 9 fichiers, au-delà de 3 : gardée en une tâche, car la rubrique n'est testable qu'avec son stockage (tranche verticale, comme les rubriques de US-016)
  - Vérification : US-034 critère 1 (aperçu), critère 3, critère 4
  - Tests : « Style relu après un redémarrage » (@US-034-3, intégration) · « Style abîmé : seul le style revient à l'origine » (@US-034-4, intégration)
  - Attention : un style abîmé ne doit jamais faire refuser tout `settings.json` (lecture tolérante du seul champ) ; la fenêtre Réglages fait 600 px de haut avec défilement (mémoire) ; l'aperçu emploie les polices Windows du même nom que l'incrustation.

- [x] **T80 – Incruster les sous-titres dans le style choisi** · US-034
  - Objectif : la vidéo sous-titrée suivante montre la police, la taille, les couleurs et l'opacité choisies ; le style d'origine donne la même vidéo qu'avant.
  - Dépend de : T79
  - Fichiers : à modifier : `src-tauri/src/features/captions/domain/burn_layout.rs`, `src-tauri/src/features/captions/infrastructure/caption_painter.rs`, `src-tauri/src/features/captions/infrastructure/subtitled_video.rs` et l'appelant qui lit les réglages : `src-tauri/src/features/recording/infrastructure/subtitled_commands.rs` · tests : `src-tauri/tests/caption_style.rs`
  - Vérification : US-034 critère 1 (vidéo), critère 2
  - Tests : « Taille Grande : texte plus haut qu'en Moyenne » (@US-034-1, intégration)
  - Attention : l'opacité passe de % à 0–255 sans débordement ; le masque de texte coloré doit garder l'anticrénelage (mélange par couverture comme aujourd'hui, avec la couleur du texte au lieu du blanc).

## Ajouts proposés par Pulse

| Détail | Proposition | Pourquoi ça compte | Tâche | Décision |
|---|---|---|---|---|
| Stockage à part | bloc `caption_style` hors `Appearance` | un style abîmé ne fait pas perdre les autres réglages | T79 | accepté (validation déléguée) |

- [x] **T86 – Taille des sous-titres en pixels et Réglages élargis** · US-034
  - Objectif : la taille se choisit dans une liste de valeurs en px, où l'on peut aussi taper sa propre valeur ; la fenêtre Réglages est 30 % plus large.
  - Dépend de : T80
  - Fichiers : à modifier : `src-tauri/src/features/settings/domain/caption_style.rs`, `src-tauri/src/features/captions/domain/burn_layout.rs`, `src-tauri/src/features/captions/infrastructure/caption_painter.rs`, `src-tauri/src/features/settings/infrastructure/settings_window.rs`, `src/features/settings/ui/sections/captions-style-section.tsx`, `src/shared/lib/settings-api.ts`, `src-tauri/tests/caption_style.rs`
  - Vérification : US-034 critère 1
  - Tests : « Ancienne taille nommée relue en pixels », « Taille hors bornes refusée » (@US-034-4, intégration)

## Choix faits par Pulse

- T79 · validation de la spec et du plan prise sans vous, à la demande de l'objectif « sans me poser de questions » · Autre possibilité : s'arrêter pour votre accord · Raison : votre consigne ; tout est à revoir au test groupé
- T79 · polices : Segoe UI, Arial, Calibri, Verdana, Georgia, Consolas · Autre possibilité : toutes les polices installées · Raison : présentes sur tout Windows 11, aperçu fidèle
- T79 · 4 tailles nommées (Petite, Moyenne, Grande, Très grande) · Autre possibilité : un curseur en pixels · Raison : mise en page des 3 lignes toujours sûre
- T79 · opacité d'origine 70 % (180/255 aujourd'hui, soit 70,6 %) · Autre possibilité : 71 % · Raison : pas de 5 ; écart invisible

## Points d'attention

| Risque | Tâche | Ce qu'on prévoit |
|---|---|---|
| lecture de `settings.json` cassée pour un ancien fichier | T79 | champ facultatif et tolérant ; test US-034-3 |
| vidéo d'origine différente d'avant | T80 | tests US-013 existants relancés |

## Journal

| Date | Tâche | Commit | Remarque (écart, limite connue, idée pour plus tard) |
|---|---|---|---|
| 2026-12-11 | — | — | plan validé (validation déléguée : objectif « sans me poser de questions ») |
| 2026-12-11 | T79 | feat(T79): règle le style des sous-titres dans les réglages | mode autonome · test reporté · rythme rapide · relecture de l'US à la fin · écart : `mod.rs`, `captions-pane.tsx`, `settings.test.tsx` |
| 2026-12-11 | T80 | feat(T80): incruste les sous-titres dans le style choisi | mode autonome · test reporté · rythme rapide · relecture de l'US à la fin · style lu au lancement de la création ; opacité d'origine 179/255 au lieu de 180 |
| 2026-12-11 | — | fix(US-034): teste l'opacité et les couleurs du dessin des sous-titres | examen de l'US : constat Moyenne et Basse n° 3 corrigés ; Basse n° 2 écartée (blanc de la palette `#f5f5f8` au lieu du blanc pur, invisible) |
| 2026-12-11 | T86 | — | retour du créateur au test : taille en px, liste avec valeur à taper ; Réglages + 30 % en largeur |
| 2026-12-11 | T86 | feat(T86): règle la taille des sous-titres en pixels | 2 défauts de la liste trouvés à l'écran et corrigés · suite complète ✅ · test par le créateur en attente |
| 2026-12-12 | — | — | test groupé concluant (« Tout est bon ») |
