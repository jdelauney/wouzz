# Plan – Wouzz – US-029 Choisir son micro depuis le panneau

> Produit par `/pulse:plan` le 2026-12-07 à partir de `SPEC-US-029-choisir-son-micro-depuis-le-panneau.md` (même dossier, verrouillée) et de `docs/technical.md`.
> La spec dit **ce que** l'utilisateur obtient ; ce plan décide **comment** le construire (« Conception technique »), puis le découpe en tâches.
> Un plan par spec, donc par user story. Numéros de tâche uniques dans tout le projet : ce plan reprend après le plus grand `Tn` des autres plans de `aidd_docs/tasks/`.
> La tâche « Mettre en ligne la première version » figure uniquement dans le plan de la **dernière US Indispensable du parcours** (`docs/user-stories.md`).
> Statuts : `[ ]` à faire · `[~]` en cours · `[x]` terminé : c'est le tableau de suivi des tâches.
> Une tâche qui attend une décision de la personne porte la sous-ligne facultative `En pause : Q<n> (votre décision)`.
> Chaque tâche est petite (une seule chose visible à tester) et livre de la valeur (découpage vertical).

## Vue d'ensemble

- **US** : US-029 – Choisir son micro depuis le panneau · **Groupe** : Piloter depuis l'icône · **Priorité** : Essentiel
- **Tâches** : 2 (T50 à T51)
- **S'appuie sur** : US-027 (panneau, instantané, actions), US-005 (`Microphone` WASAPI, `MicLevel`, avertissement « aucun micro », notifications), US-007 (`settings.json`)
- **Statut** : validé le 2026-12-07
- **Envoi** : local
- **En parallèle avec** : aucune

## Ordre des tâches

```mermaid
flowchart LR
    T50[T50 – Choisir le micro, gardé] --> T51[T51 – Jauge, liste à jour, micro absent]
```

## Avant de commencer

- rien (deux micros pour le test : le micro d'une webcam et un micro USB, ou un casque)

## Conception technique

> D'après « Pile retenue », « Organisation des fichiers », « Données et contrôle d'accès » et « Secrets et variables d'environnement » de `docs/technical.md` : y renvoyer plutôt que les recopier.

### Pile et services

| Élément | Choix | Pourquoi (en une phrase) |
|---|---|---|
| Pile | Cœur Rust : liste des micros actifs par `wasapi` 0.28 (énumération des périphériques de capture, déjà dans la pile) ; le micro choisi est ouvert par son identifiant Windows au démarrage de l'enregistrement, sinon le micro par défaut (chemin actuel de `Microphone::open`) ; le panneau de US-027 reçoit la liste et le choix dans son instantané | Aucune bibliothèque de plus ; l'identifiant Windows reste le même d'un lancement à l'autre. |
| Liste à jour et jauge | panneau ouvert seulement : la liste est relue chaque seconde, et la jauge réutilise `MicLevel` (celle de l'accueil) sur le micro choisi ; tout s'arrête quand le panneau se cache | Le micro n'est écouté que panneau ouvert ; aucun fil permanent. |
| Données | `settings.json` : champ facultatif `microphone` (identifiant et nom) ; absent : micro par défaut de Windows | — |
| Services externes | aucun | 100 % local. |

### Écrans

| Écran de la spec | Adresse | Public ou réservé | Référencement (écran public) |
|---|---|---|---|
| Le panneau de l'icône | fenêtre `panel` de US-027 : ligne « Micro » (présentation : liste déroulante, « Micro par défaut de Windows » en tête ; jauge à côté) | réservé (PC du créateur) | sans objet |
| Le message « micro absent » | notification Windows (`Notifier` de US-004) (présentation : sans objet) | réservé | sans objet |

Maquette : aucune · Design : `docs/design.md` (jauge du micro de l'accueil)

Motifs : liste déroulante (§ 2 des motifs ; un composant `select` de shadcn/ui sur `radix-ui` déjà installé) ; notification.

### Données

#### Micro choisi

**Stockée** : `settings.json`, champ facultatif `microphone` ; un ancien fichier reste valide

| Champ | Type | Obligatoire | Contrainte |
|---|---|---|---|
| `id` | texte | oui si le champ existe | identifiant Windows du périphérique, 512 caractères au plus |
| `name` | texte | oui si le champ existe | nom affiché, 256 caractères au plus ; sert au message quand le micro manque |

**Contrôle d'accès vérifié** : sans objet (données sur le PC du créateur seulement) ; le choix reçu du panneau doit être un identifiant de la liste en cours, ou « par défaut »

### Où chaque règle est vérifiée

| Règle de la spec | Où (base / serveur ; navigateur en plus) |
|---|---|
| Le micro choisi enregistre la voix | cœur Rust (ouverture par identifiant au démarrage) |
| Choix pendant un enregistrement : au suivant | cœur Rust (le micro n'est lu qu'au démarrage) ; le panneau affiche « au prochain enregistrement » d'après l'instantané |
| Micro absent : défaut + notification | cœur Rust (identifiant introuvable ⇒ défaut et `Notifier`) |
| Aucun micro : « Aucun micro trouvé » | cœur Rust (liste vide dans l'instantané) ; l'avertissement de US-005 reste le chemin « sans voix » |
| Choix reçu valide | cœur Rust (identifiant présent dans la liste en cours, sinon refusé) |

### Sécurité

- **Secrets** : aucun
- **Formulaires** : aucun ; l'action « choisir ce micro » n'accepte qu'un identifiant de la liste en cours ou « par défaut » ; longueurs bornées avant écriture
- **Checklist** : S5 (liste blanche des identifiants) ; S9 (jauge seulement panneau ouvert, rien d'enregistré) ; S11 (notification avec le nom du micro, sans code d'erreur)

### Arbitrages

- **Ce que ce changement peut casser** : l'ouverture du micro de US-005 (défaut ⇒ choisi) et ses chemins d'erreur (accès refusé, micro perdu) ; la jauge de l'accueil (réutilisée). Les tests `microphone_lost`, `voice_unavailable` et ceux de l'accueil restent verts.
- **Autre façon envisagée** : changer le micro par défaut de Windows depuis Wouzz ; écartée : Wouzz modifierait un réglage du système pour toutes les applications.

### Fichiers

Organisation générale : voir « Organisation des fichiers » dans `docs/technical.md`.

| Fichier | À créer / à modifier | Rôle |
|---|---|---|
| `src-tauri/src/features/recording/infrastructure/microphone_list.rs` | à créer | micros de capture actifs : identifiant et nom |
| `src-tauri/src/features/recording/infrastructure/microphone.rs` | à modifier | ouvrir le micro choisi, ou le défaut s'il manque (et le dire) |
| `src-tauri/src/features/settings/mod.rs` | à modifier | champ facultatif `microphone` |
| `src-tauri/src/features/tray/panel_state.rs` | à modifier | liste, choix, « au prochain enregistrement » ; action « choisir ce micro » |
| `src/features/panel/ui/composites/mic-select.tsx` | à créer | liste déroulante et jauge |
| `src/shared/ui/select.tsx` | à créer (`npx shadcn add select`) | liste déroulante accessible |
| `src/features/panel/ui/containers/panel.tsx` | à modifier | ligne « Micro » |
| `src-tauri/src/features/recording/infrastructure/mic_level.rs` | à modifier | jauge sur un micro donné |
| `src-tauri/src/features/recording/domain/notice.rs` | à modifier | « « X » est introuvable : la voix est enregistrée avec le micro par défaut de Windows. » |
| `src-tauri/src/features/tray/panel_window.rs` | à modifier | liste relue et jauge, seulement panneau ouvert |

Classes et patrons de conception : `MicrophoneChoice` (valeur : défaut ou identifiant + nom) · `MicrophoneList` (port ; adaptateur WASAPI, doublé dans les tests)

### Cas limites et états à couvrir

| Cas | Ce que vit la personne | Tâche | Preuve |
|---|---|---|---|
| Deux micros au même nom (deux casques identiques) | deux lignes, distinguées par « (2) » | T50 | test unitaire « noms en double » |
| Micro choisi débranché puis rebranché | il redevient le micro de la vidéo suivante, sans le rechoisir | T51 | @manuel |
| Choix d'un identifiant qui n'est plus dans la liste (panneau resté ouvert) | refusé, la liste se met à jour | T51 | test unitaire « identifiant inconnu refusé » |
| `settings.json` avec un nom de 10 000 caractères | réglage ignoré, micro par défaut | T50 | test unitaire des réglages |
| Accès au micro refusé par Windows | explication de US-005, comme aujourd'hui | T51 | @manuel |

## Tâches

> US terminée quand : le créateur choisit son micro dans le panneau, la vidéo suivante enregistre sa voix avec lui, le choix est gardé ; s'il manque, le micro par défaut prend le relais avec une notification ; sans micro, « Aucun micro trouvé ».

- [x] **T50 – Choisir son micro dans le panneau et l'entendre dans la vidéo suivante** · US-029
  - Objectif : la ligne « Micro » du panneau ouvre une liste déroulante, « Micro par défaut de Windows » en tête (choix de départ), puis les micros branchés ; le micro choisi enregistre la voix de l'enregistrement suivant ; choisi pendant un enregistrement : « au prochain enregistrement » ; gardé à la relance
  - Dépend de : T49
  - Fichiers : à créer : `src-tauri/src/features/recording/infrastructure/microphone_list.rs`, `src/features/panel/ui/composites/mic-select.tsx`, `src/shared/ui/select.tsx` · à modifier : `src-tauri/src/features/recording/infrastructure/microphone.rs`, `src-tauri/src/features/settings/mod.rs`, `src-tauri/src/features/tray/panel_state.rs`, `src/features/panel/ui/containers/panel.tsx`
  - Vérification : US-029 critère 1 – deux micros, « Rode NT-USB » (ou un casque) choisi : la vidéo a la voix de ce micro ; relance : toujours choisi ; US-029 critère 2 – choisi en cours d'enregistrement : « au prochain enregistrement », voix en cours inchangée
  - Tests : unitaire : « noms en double distingués », « ancien settings.json lu, micro par défaut », « nom trop long ignoré » ; vitest : « au prochain enregistrement » pendant un enregistrement

- [x] **T51 – Voir la jauge du micro, une liste à jour, et être prévenu quand le micro manque** · US-029
  - Objectif : panneau ouvert, une petite jauge montre le niveau du micro choisi et la liste suit les micros branchés ou débranchés ; micro choisi absent au démarrage : voix sur le micro par défaut et notification ; aucun micro : « Aucun micro trouvé », l'enregistrement sans voix passe par l'avertissement de US-005
  - Dépend de : T50
  - Fichiers : à modifier : `src-tauri/src/features/recording/infrastructure/mic_level.rs`, `src-tauri/src/features/tray/panel_window.rs`, `src-tauri/src/features/recording/infrastructure/microphone.rs`, `src-tauri/src/features/recording/domain/notice.rs`, `src/features/panel/ui/composites/mic-select.tsx`
  - Vérification : US-029 critère 3 – « Rode NT-USB » choisi puis débranché, enregistrement : voix sur le micro par défaut, notification ; US-029 critère 4 – aucun micro : « Aucun micro trouvé », « Enregistrer » mène à l'avertissement « Enregistrer sans voix » ; jauge qui bouge en parlant ; micro branché panneau ouvert : il apparaît
  - Tests : unitaire : « identifiant inconnu refusé », « micro choisi absent : défaut et message » (doublure de `MicrophoneList`) ; `microphone_lost` et `voice_unavailable` restent verts
  - Attention : arrêter la jauge et la relecture de la liste dès que le panneau se cache ; la jauge ne doit jamais garder le micro ouvert pendant un enregistrement (elle se coupe au démarrage)

## Points d'attention

| Risque | Tâche | Ce qu'on prévoit |
|---|---|---|
| Jauge et enregistrement sur le même micro en même temps | T51 | jauge coupée au démarrage du compte à rebours |
| Identifiant Windows changé après une mise à jour du pilote | T51 | traité comme « micro absent » : défaut + notification ; le créateur le rechoisit |

## Journal

> Une ligne par événement (règles de réalisation) : tâche enregistrée, plan validé ou modifié, correction, annulation, test groupé. La remarque est obligatoire pour un mode autonome, un test reporté ou non concluant, une relecture absente ou un constat laissé sans correction.

| Date | Tâche | Commit | Remarque (écart, limite connue, idée pour plus tard) |
|---|---|---|---|
| 2026-12-07 | — | — | plan validé ; avertissements gardés : T50 (7 fichiers), T51 (5) |
| 2026-12-07 | T50 | feat(T50): choisit son micro dans le panneau | mode autonome · test reporté · rythme rapide · relecture de l'US à la fin ; écarts : `select.tsx` écrit à la main sur `radix-ui` et `lucide-react` déjà installés (`shadcn add` non lancé, aucun paquet ajouté), domaine dans `recording/domain/microphone_choice.rs`, ligne dans `panel-toggles.tsx` ; modifiés en plus `lib.rs`, `shared_recording.rs`, `screen_recorder.rs`, `audio_start.rs`, `recording/mod.rs`, `panel_toggles.rs`, `panel_window.rs`, `tray/mod.rs`, `panel_tests.rs`, `panel-api.ts` ; nouvelle commande `panel_choose_microphone` (liste blanche, nom repris de la liste) ; liste relue sur un fil à part à l'ouverture du panneau ; choix à confirmer : repli sur le micro par défaut dès T50 si le choisi ne s'ouvre pas (notification en T51), écriture de `settings.json` sur le fil de la commande ; limites : liste déroulante peut-être rognée par la hauteur du panneau, sonde et jauge encore sur le micro par défaut (T51), rien d'essayé avec deux vrais micros ; une erreur du lieur LNK1000 passagère ; Rust +10 tests, vitest +2, suites vertes (lib 218, vitest 83) |
| 2026-12-07 | T51 | feat(T51): montre la jauge du micro et prévient quand il manque | mode autonome · test reporté · rythme rapide · relecture de l'US à la fin ; écarts : créés `tray/panel_mic_watch.rs` (un seul fil de surveillance, panneau ouvert) et `tests/microphone_missing.rs`, modifiés en plus `microphone_probe.rs` (sonde sur le micro choisi), `session.rs`, `recording_service.rs`, `shared_recording.rs`, `recording/mod.rs`, `audio_start.rs`, `screen_recorder.rs`, `microphone_choice.rs`, fichiers du panneau ; `Notice` n'est plus `Copy` ; niveaux envoyés par l'événement `panel-mic-level` ; jauge coupée dès l'appui sur « Enregistrer » (drapeau `is_starting`) ; choix à confirmer : libellés « (absent) » et « Introuvable : le micro par défaut de Windows sera utilisé. », jauge du panneau propre (pas `MicGauge` de l'accueil) ; limites : énumération COM bloquée retient le fil de surveillance jusqu'à son retour (jamais l'interface), liste déroulante peut-être rognée, rien d'essayé avec de vrais micros ; Rust +6 tests dont 1 d'intégration, vitest +3, suites vertes (lib 223, vitest 86) |
| 2026-12-07 | US-029 | fix(US-029): sépare la jauge, fiabilise le démarrage et découpe le micro | examen : relecture ⚠️ (aucun gel), vérification ❓ sans ❌ ; 3 lots : jauge partagée et container du niveau, compteur de démarrages, liste lue sur un fil court, `panel_microphone.rs` et `voice_thread.rs` extraits ; laissés : écriture de `settings.json` sur le fil de l'interface (écrasement possible entre réglages sinon), « introuvable » pour un micro occupé, « au prochain enregistrement » permanent (à confirmer) ; limite : liste jamais relue si Windows ne la rend jamais ; fiche SMOKE-TEST écrite ; suite verte (49 s) |
| 2026-12-07 | US-029 | fix(US-029): teste la lecture de la liste des micros | relecture de contrôle ⚠️ : 4 tests de la lecture sur fil court, `MicOptions` ne reçoit que ses champs, `docs/technical.md` (`shared/ui` accueille les éléments partagés) ; laissé : lecture en double après un choix refusé (sans effet) ; suite verte (43 s) |
| 2026-12-09 | US-029 | e435355 | test groupé conforme sur l'installeur du 2026-12-09 (12:41), avec deux micros ; 4 choix faits par Pulse gardés |
