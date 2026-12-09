# Plan – Wouzz – US-033 Corriger les sous-titres avant de les incruster

> Produit par `/pulse:plan` le 2026-12-07 à partir de `SPEC-US-033-corriger-les-sous-titres.md` (même dossier, verrouillée) et de `docs/technical.md`.
> La spec dit **ce que** l'utilisateur obtient ; ce plan décide **comment** le construire (« Conception technique »), puis le découpe en tâches.
> Un plan par spec, donc par user story. Numéros de tâche uniques dans tout le projet : ce plan reprend après le plus grand `Tn` des autres plans de `aidd_docs/tasks/`.
> La tâche « Mettre en ligne la première version » figure uniquement dans le plan de la **dernière US Indispensable du parcours** (`docs/user-stories.md`).
> Statuts : `[ ]` à faire · `[~]` en cours · `[x]` terminé : c'est le tableau de suivi des tâches.
> Une tâche qui attend une décision de la personne porte la sous-ligne facultative `En pause : Q<n> (votre décision)`.
> Chaque tâche est petite (une seule chose visible à tester) et livre de la valeur (découpage vertical).

## Vue d'ensemble

- **US** : US-033 – Corriger les sous-titres avant de les incruster · **Groupe** : Caméra et sous-titres · **Priorité** : Essentiel
- **Tâches** : 3 (T69 à T71)
- **S'appuie sur** : US-012 (`.srt` à côté de la vidéo, `caption_cues.rs` : format et répliques de deux lignes de 42 caractères), US-013 (`srt_reader.rs`, « Créer une version sous-titrée »), US-006 (fenêtre de fin, renommage qui suit le `.srt`)
- **Statut** : validé le 2026-12-07
- **Envoi** : local
- **En parallèle avec** : aucune

## Ordre des tâches

```mermaid
flowchart LR
    T69[T69 – Corriger et enregistrer] --> T70[T70 – Lecteur de la vidéo]
    T69 --> T71[T71 – Remplacer, texte d'origine]
```

## Avant de commencer

- rien

## Conception technique

> D'après « Pile retenue », « Organisation des fichiers », « Données et contrôle d'accès » et « Secrets et variables d'environnement » de `docs/technical.md` : y renvoyer plutôt que les recopier.

### Pile et services

| Élément | Choix | Pourquoi (en une phrase) |
|---|---|---|
| Pile | Une fenêtre de contrôle `captions-editor` (React, protégée de la capture) ; le cœur lit le `.srt` (`srt_reader.rs` de US-013), valide les textes et l'écrit (format de `caption_cues.rs`, US-012) par un fichier temporaire renommé ensuite ; le lecteur est un `<video>` qui lit la vidéo par le protocole `asset` de Tauri (fonction `protocol-asset` de la caisse `tauri` déjà présente, portée limitée au seul fichier de la vidéo, ouverte à l'exécution par `asset_protocol_scope().allow_file`) | Aucune bibliothèque de plus ; la WebView lit le MP4 elle-même. |
| Données | le `.srt` à côté de la vidéo ; la transcription de départ copiée une fois, au premier enregistrement, dans `%LOCALAPPDATA%\Wouzz\captions-origin\` (nom tiré du chemin de la vidéo) | Le dossier des vidéos du créateur reste propre. |
| Services externes | aucun | 100 % local. |

### Écrans

| Écran de la spec | Adresse | Public ou réservé | Référencement (écran public) |
|---|---|---|---|
| La fenêtre de fin | fenêtre existante (présentation : « Corriger les sous-titres » à côté de « Créer une version sous-titrée ») | réservé | sans objet |
| L'éditeur des sous-titres | fenêtre `captions-editor` (présentation : fenêtre à part, protégée, lecteur en haut, liste des phrases dessous, barre « Remplacer », « Revenir au texte d'origine », « Enregistrer », « Fermer ») | réservé | sans objet |
| L'avertissement de fermeture | boîte de la fenêtre `captions-editor` (présentation : trois boutons) | réservé | sans objet |

Maquette : aucune · Design : `docs/design.md`

Motifs : liste éditable en place ; boîte de confirmation de fermeture ; chercher et remplacer ; confirmation d'une action qui écrase.

### Données

#### Phrase

| Champ | Type | Obligatoire | Contrainte |
|---|---|---|---|
| début, fin | durée | oui | lues dans le `.srt`, jamais modifiées |
| texte | texte | non | deux lignes de 42 caractères au plus (US-012) ; caractères de contrôle refusés ; vide ⇒ phrase retirée à l'écriture, numéros refaits |

#### Transcription de départ

**Stockée** : `%LOCALAPPDATA%\Wouzz\captions-origin\<empreinte du chemin>.srt`, écrite si aucune origine valable (couvrant les heures du `.srt` ouvert) n'existe, jamais par-dessus une origine illisible ; suit le renommage de la vidéo (US-006), une origine orpheline sous le nouveau nom étant remplacée ou supprimée

**Contrôle d'accès vérifié** : sans objet (PC du créateur) ; l'éditeur ne reçoit que le chemin de la vidéo de sa fenêtre de fin, jamais un chemin venu de la page

### Où chaque règle est vérifiée

| Règle de la spec | Où (base / serveur ; navigateur en plus) |
|---|---|
| 🔒 Seul le `.srt` de la vidéo de la fenêtre de fin est lu et écrit | cœur Rust (chemin gardé côté cœur, jamais reçu de la page) |
| Deux lignes au plus, heures inchangées, phrase vide retirée | cœur Rust (domaine `caption_edit.rs`) ; la page répète la limite |
| Échec d'écriture : `.srt` intact | cœur Rust (fichier temporaire, renommage) |
| Fermer sans enregistrer : avertissement | page de l'éditeur (fermeture interceptée) |
| Remplacer partout ; revenir à l'origine | cœur Rust (domaine) |
| Lecteur limité au fichier de la vidéo | cœur Rust (portée `asset` ouverte pour ce seul fichier, refermée à la fermeture) |

### Sécurité

- **Secrets** : aucun
- **Formulaires** : textes contrôlés côté cœur (longueur, caractères de contrôle) ; affichés comme du texte par React
- **Checklist** : S5 (validation côté cœur) ; S6 (texte jamais interprété) ; S7 (chemin jamais reçu de la page, portée `asset` limitée à un fichier) ; S11 (messages sans détail technique) ; CSP : `media-src` ouvert à `http://asset.localhost` seulement, à vérifier sur l'installeur (la CSP ne s'applique pas en `tauri dev`)

### Arbitrages

- **Ce que ce changement peut casser** : la CSP (`media-src` ajouté) ; `tauri.conf.json` (protocole `asset` activé avec une portée vide au départ) ; le renommage de US-006 (il déplace aussi la transcription de départ) ; la fenêtre de fin (un bouton de plus). Les tests de `caption_cues`, `burn_layout` et du renommage restent verts.
- **Autre façon envisagée** : servir la vidéo par une commande qui envoie des morceaux ; écartée : le lecteur ne pourrait pas sauter dans la vidéo sans réécrire un serveur de plages d'octets.

### Fichiers

Organisation générale : voir « Organisation des fichiers » dans `docs/technical.md`.

| Fichier | À créer / à modifier | Rôle |
|---|---|---|
| `src-tauri/src/features/captions/domain/caption_edit.rs` | à créer | phrases éditées : validation, phrase vide retirée, remplacer partout, retour à l'origine |
| `src-tauri/src/features/captions/infrastructure/captions_editor_window.rs` | à créer | fenêtre protégée, commandes lire, enregistrer, remplacer, origine ; portée `asset` du fichier |
| `src-tauri/src/features/captions/infrastructure/caption_origin_store.rs` | à créer | copie de la transcription de départ, renommage avec la vidéo |
| `src/app/captions-editor/captions-editor.tsx` | à créer | lecteur, liste, barre d'actions, avertissement de fermeture |
| `src/shared/lib/captions-api.ts` | à créer | commandes de l'éditeur |
| `src/features/recording/ui/containers/finish.tsx` | à modifier | « Corriger les sous-titres » |
| `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json`, `src-tauri/capabilities/default.json`, `src/main.tsx` | à modifier | fonction `protocol-asset`, CSP `media-src`, fenêtre `captions-editor` |
| `src-tauri/tests/caption_edit.rs` | à créer | validation, phrase vide, remplacer, origine, écriture sûre |

Classes et patrons de conception : `EditedCaptions` (agrégat : phrases et règles) · `CaptionOriginStore` (port ; adaptateur fichier, doublé dans les tests)

### Cas limites et états à couvrir

| Cas | Ce que vit la personne | Tâche | Preuve |
|---|---|---|---|
| Texte de 3 lignes ou de 90 caractères | message, texte gardé à raccourcir | T69 | test « deux lignes au plus » |
| Toutes les phrases vidées | `.srt` vide ; « Créer une version sous-titrée » le dit | T69 | test « toutes vidées » |
| `.srt` verrouillé ou disque plein | message, `.srt` intact, corrections gardées | T69 | test « écriture sûre » · @manuel |
| `.srt` illisible | message, éditeur non ouvert | T69 | test « lecture tolérante » (US-013) |
| Vidéo renommée, éditeur fermé | le `.srt` et l'origine suivent | T71 | test « origine renommée » |
| « Remplacer » un mot absent | « Aucune phrase ne contient … » | T71 | test « remplacer sans résultat » |
| « Remplacer » qui dépasse deux lignes | phrase concernée signalée, non remplacée | T71 | test « remplacer trop long » |
| Vidéo de 1 h : saut à 58:12 | la lecture part de 58:12 | T70 | @manuel |

## Tâches

> US terminée quand : « Corriger les sous-titres » ouvre l'éditeur ; le créateur relit avec le lecteur, corrige, remplace un mot partout, revient au texte d'origine s'il le veut ; il enregistre : le `.srt` et la version sous-titrée reprennent ses corrections ; une phrase vidée disparaît ; fermer sans enregistrer avertit ; un échec laisse le `.srt` intact.

- [x] **T69 – Corriger le texte des phrases et l'enregistrer dans le .srt** · US-033
  - Objectif : « Corriger les sous-titres » dans la fenêtre de fin (si un `.srt` existe) ouvre la fenêtre de l'éditeur : une ligne par phrase, heure et texte ; « Enregistrer » écrit le `.srt` (deux lignes au plus, phrase vidée retirée, heures inchangées, échec sans dommage) ; « Fermer » avec des corrections non enregistrées : « Enregistrer », « Ne pas enregistrer », « Annuler »
  - Dépend de : T44
  - Fichiers : à créer : `src-tauri/src/features/captions/domain/caption_edit.rs`, `src-tauri/src/features/captions/infrastructure/captions_editor_window.rs`, `src/app/captions-editor/captions-editor.tsx`, `src/shared/lib/captions-api.ts`, `src-tauri/tests/caption_edit.rs` · à modifier : `src/features/recording/ui/containers/finish.tsx`, `src-tauri/capabilities/default.json`, `src/main.tsx`
  - Vérification : US-033 critère 1 – « dinamique » corrigé, enregistré : `.srt` corrigé, version sous-titrée qui le montre ; US-033 critère 2 – « euh voilà » vidé : phrase absente ; US-033 critère 3 – fermeture sans enregistrer : avertissement ; `.srt` ouvert dans un autre logiciel : message, corrections gardées
  - Tests : intégration : « deux lignes au plus », « toutes vidées », « écriture sûre », « heures inchangées » ; vitest : avertissement de fermeture

- [x] **T70 – Réécouter une phrase dans le lecteur de l'éditeur** · US-033
  - Objectif : un lecteur de la vidéo en haut de l'éditeur ; cliquer une phrase y saute et lit la vidéo ; la vidéo est servie par le protocole `asset`, pour ce seul fichier
  - Dépend de : T69
  - Fichiers : à modifier : `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json`, `src-tauri/src/features/captions/infrastructure/captions_editor_window.rs`, `src/app/captions-editor/captions-editor.tsx`
  - Vérification : US-033 critère 1 – clic sur la phrase de 01:24 : la vidéo s'y lit ; installeur : la lecture marche avec la CSP ; une autre vidéo du dossier n'est pas lisible par l'éditeur
  - Tests : vitest : un clic sur une phrase règle l'instant du lecteur

- [x] **T71 – Remplacer un mot partout et revenir au texte d'origine** · US-033
  - Objectif : « Remplacer » un mot ou une expression dans toutes les phrases (phrase trop longue signalée et laissée) ; la transcription de départ gardée au premier enregistrement ; « Revenir au texte d'origine » la remet dans l'éditeur après confirmation ; l'origine suit le renommage de la vidéo
  - Dépend de : T69
  - Fichiers : à créer : `src-tauri/src/features/captions/infrastructure/caption_origin_store.rs` · à modifier : `src-tauri/src/features/captions/domain/caption_edit.rs`, `src/app/captions-editor/captions-editor.tsx`, `src-tauri/tests/caption_edit.rs`
  - Vérification : US-033 critère 1 – « dinamique » dans trois phrases, remplacé : trois phrases corrigées ; corrections enregistrées, « Revenir au texte d'origine », confirmé : transcription de départ ; vidéo renommée : retour à l'origine toujours possible
  - Tests : intégration : « remplacer sans résultat », « remplacer trop long », « origine gardée une seule fois », « origine renommée »

## Choix faits par Pulse

- T71 · transcription de départ rangée dans `%LOCALAPPDATA%\Wouzz\captions-origin\` · Autre possibilité : un second fichier à côté de la vidéo · Raison : le dossier des vidéos du créateur ne reçoit que ses vidéos et leurs `.srt`.
- T70 · lecture par le protocole `asset`, portée d'un seul fichier ouverte à l'exécution · Autre possibilité : une portée sur tout le dossier des vidéos · Raison : la WebView ne lit que la vidéo en cours de correction.

## Questions en attente

- [x] Q1 · T70 · Tauri 2.13 ne sait pas retirer un fichier de la liste des fichiers lisibles par le lecteur : une vidéo ouverte dans l'éditeur reste lisible par les fenêtres de Wouzz jusqu'à leur fermeture (le plan disait « refermée à la fermeture de l'éditeur ») · Options : garder ainsi (la vidéo reste relisable en rouvrant l'éditeur) / l'interdire définitivement à la fermeture (rouvrir l'éditeur sur la même vidéo ne permet plus de la lire jusqu'au redémarrage de Wouzz) · Recommandé : garder ainsi · Réponse : garder ainsi (2026-12-09)
- [x] Q2 · audit de fin · `serde_json` 1.0.154 a trois failles connues (lecture de JSON malformé, exposition faible : seuls les fichiers de Wouzz et ses propres pages sont lus) ; la corriger télécharge une version plus récente de cette bibliothèque déjà utilisée (`cargo update -p serde_json`, ≥ 1.0.157) · Options : mettre à jour maintenant, avant l'installeur / plus tard · Recommandé : mettre à jour maintenant · Réponse : mettre à jour maintenant (2026-12-09)

## Points d'attention

| Risque | Tâche | Ce qu'on prévoit |
|---|---|---|
| La CSP bloque la lecture sur l'installeur seulement | T70 | vérification sur l'installeur (piège noté dans la mémoire technique) |
| Le fichier vidéo encore verrouillé juste après l'arrêt | T70 | lecture seule ; message si la vidéo ne s'ouvre pas, l'édition du texte reste possible |

## Journal

> Une ligne par événement (règles de réalisation) : tâche enregistrée, plan validé ou modifié, correction, annulation, test groupé. La remarque est obligatoire pour un mode autonome, un test reporté ou non concluant, une relecture absente ou un constat laissé sans correction.

| Date | Tâche | Commit | Remarque (écart, limite connue, idée pour plus tard) |
|---|---|---|---|
| 2026-12-07 | — | — | plan validé ; avertissements gardés : T69 (8 fichiers), T70 (4), T71 (4) |
| 2026-12-08 | T69 | (ce commit) | mode autonome · test reporté ; choix : bouton actif seulement quand les sous-titres sont créés ; un seul éditeur à la fois ; réécrire le .srt abandonne les blocs illisibles (UTF-8 sans BOM) |
| 2026-12-09 | T70 | (ce commit) | mode autonome · test reporté ; fonction protocol-asset de tauri (entraîne http-range 0.1.5) ; portée asset non refermable (Q1) ; bouton « Écouter » par phrase ; lecture, CSP et portée à vérifier sur l installeur |
| 2026-12-09 | T71 | (ce commit) | mode autonome · test reporté ; choix : « Remplacer » sensible à la casse, sous-chaîne exacte ; sans origine gardée, le .srt d ouverture sert d origine ; fichiers d origine jamais nettoyés (idée pour plus tard) |
| 2026-12-09 | US-033 | (ce commit) | correction de la relecture : constats 1 à 5, 7, 9 et remarque corrigés ; 8 gardé ; limite connue : quitter Wouzz depuis l icône avec des corrections non enregistrées ne prévient pas (constat 6) |
| 2026-12-09 | — | e719a09 | audit de sécurité de fin (série US-008 à US-033) : À améliorer, 0 bloquant, 4 corrigés (S5, S8, S9, S12) · aidd_docs/securite/2026-12-09-US-008-a-US-033.md ; relectures de l expérience et de la simplicité : rythme complet seulement |
| 2026-12-09 | US-033 | e435355 | test groupé conforme sur l'installeur du 2026-12-09 (12:41), fiche du cambrioleur et gestes après l'audit compris ; choix faits par Pulse gardés |
