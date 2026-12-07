# Plan – Wouzz – US-005 Ajouter la voix du micro

> Produit par `/pulse:plan` le 2026-12-06 à partir de `SPEC-US-005-ajouter-la-voix-du-micro.md` (même dossier, verrouillée) et de `docs/technical.md`.
> La spec dit **ce que** l'utilisateur obtient ; ce plan décide **comment** le construire (« Conception technique »), puis le découpe en tâches.
> Un plan par spec, donc par user story. Numéros de tâche uniques dans tout le projet : ce plan reprend après le plus grand `Tn` des autres plans de `aidd_docs/tasks/`.
> La tâche « Mettre en ligne la première version » figure uniquement dans le plan de la **dernière US Indispensable du parcours** (`docs/user-stories.md`).
> Statuts : `[ ]` à faire · `[~]` en cours · `[x]` terminé : c'est le tableau de suivi des tâches.
> Une tâche qui attend une décision de la personne porte la sous-ligne facultative `En pause : Q<n> (votre décision)`.
> Chaque tâche est petite (une seule chose visible à tester) et livre de la valeur (découpage vertical).

## Vue d'ensemble

- **US** : US-005 – Ajouter la voix du micro · **Groupe** : Enregistrer une vidéo · **Priorité** : Indispensable
- **Tâches** : 3 (T14 à T16)
- **S'appuie sur** : US-004 (T10 à T13) : la vidéo, la barre d'enregistrement, les notifications
- **Statut** : validé
- **Envoi** : local
- **En parallèle avec** : aucune

## Ordre des tâches

```mermaid
flowchart LR
    T14[T14 – La voix dans la vidéo, synchronisée] --> T15[T15 – Aucun micro, accès refusé]
    T14 --> T16[T16 – Micro débranché, voyant barré]
```

## Avant de commencer

- rien

## Conception technique

> D'après « Pile retenue », « Organisation des fichiers », « Données et contrôle d'accès » et « Secrets et variables d'environnement » de `docs/technical.md` : y renvoyer plutôt que les recopier.

### Pile et services

| Élément | Choix | Pourquoi (en une phrase) |
|---|---|---|
| Capture du micro | `wasapi` 0.28 (« Pile retenue »), micro par défaut de Windows, en mode partagé | Déjà dans la pile ; WASAPI donne l'horodatage de chaque paquet de son. |
| Mélange avec l'image | piste audio AAC envoyée à l'encodeur MP4 de `windows-capture` (T10), dans le même fichier | Un seul fichier, une seule horloge d'encodage. |
| Synchronisation | horloge commune : l'horodatage de performance de Windows (QPC) des images et des paquets de son, ramené au début de l'enregistrement | Les deux pistes partagent la même origine : aucune dérive sur 30 minutes. |
| Fenêtre d'avertissement | fenêtre de contrôle React `mic-warning`, protégée de la capture | Décidé dans la spec : une petite fenêtre de Wouzz, avant le compte à rebours. |
| Paramètres du micro de Windows | ouverture de `ms-settings:privacy-microphone` par `ShellExecuteW` (`windows` 0.101) | Déjà dans la pile : aucune bibliothèque en plus. |
| Notification « micro débranché » | `Notifier` de T13 (`tauri-plugin-notification` 2.8.1) | Déjà acceptée avec US-004. |
| Services externes | aucun | 100 % local ; aucun fichier son à part. |

### Écrans

| Écran de la spec | Adresse | Public ou réservé | Référencement (écran public) |
|---|---|---|---|
| L'avertissement « aucun micro » | fenêtre Tauri `mic-warning` (`src/app/mic-warning/`), centrée (sans objet) | réservé | sans objet |
| L'explication « accès au micro refusé » | même fenêtre `mic-warning`, variante « accès refusé » (sans objet) | réservé | sans objet |
| Le voyant du micro | icône de la barre `recording-bar` (T11) (sans objet) | réservé | sans objet |

Maquette : sans maquette pour l'avertissement (spec : « sans maquette, suivre ces choix ») ; voyant : `docs/design/maquettes/US-004-enregistrer-l-ecran-avec-les-effets/retenue/` (icône du micro, classe `est-coupe`) · Design : `docs/design.md`

Motifs (`ui/motifs.md`) : boîte de dialogue (titre, texte, bouton principal à droite, Échap = Annuler) ; notification (§ 1).

### Données

#### Piste de la voix

**Stockée** : dans la vidéo MP4 de US-004, jamais à part

| Champ | Type | Obligatoire | Contrainte |
|---|---|---|---|
| son | AAC, 48 kHz, stéréo (micro mono : même voix sur les deux canaux) | non (absent si « Enregistrer sans voix ») | micro par défaut de Windows au démarrage |
| horodatage | durée depuis le début | oui | même origine que les images ; silence inséré pour un trou (micro débranché) |

#### État du micro

**Stockée** : en mémoire, dans le cœur Rust

| Champ | Type | Obligatoire | Contrainte |
|---|---|---|---|
| état | disponible / aucun micro / accès refusé / débranché | oui | lu au démarrage, surveillé pendant l'enregistrement |
| avec voix | oui / non | oui | non après « Enregistrer sans voix » ou un débranchement ; pilote le voyant barré |

**Contrôle d'accès vérifié** : sans objet (le micro est autorisé ou non par Windows, Wouzz ne fait que le lire)

### Où chaque règle est vérifiée

| Règle de la spec | Où (base / serveur ; navigateur en plus) |
|---|---|
| 🔒 Voix synchronisée, même après 30 minutes | cœur Rust, domaine `av_clock` : chaque paquet de son reçoit l'horodatage QPC de sa capture, ramené à l'origine commune |
| Micro par défaut de Windows | cœur Rust (`wasapi`, périphérique de capture par défaut, rôle communications puis console) |
| Aucun micro ou accès refusé : avertir avant le compte à rebours | cœur Rust, avant l'état « compte à rebours » de `RecordingSession` |
| Micro débranché : image continue, suite muette, notification | cœur Rust (surveillance du périphérique, silence inséré, `Notifier`) |
| Voyant barré si sans voix | cœur Rust (état « avec voix ») ; la barre l'affiche |

### Sécurité

- **Secrets** : aucun
- **Formulaires** : aucun
- **Checklist** : S1 ; S8 (aucune nouvelle bibliothèque) ; S9 (la voix n'est captée que pendant un enregistrement, seulement dans la vidéo, sans envoi réseau ni fichier son à part) ; S11 (messages sans nom de périphérique brut ni code d'erreur) ; règle propre au projet : la fenêtre d'avertissement n'apparaît jamais dans la vidéo

### Arbitrages

- **Ce que ce changement peut casser** : l'encodage de US-004 (ajout d'une piste) ; la fluidité de l'image (vérifiée sur 30 minutes dans la fiche de test).
- **Autre façon envisagée** : enregistrer le son dans un fichier WAV à part, puis le mêler à l'image à l'arrêt ; écartée : attente à la fin, fichier son temporaire sur le disque, risque de perte si Wouzz se ferme.

### Fichiers

Organisation générale : voir « Organisation des fichiers » dans `docs/technical.md`.

| Fichier | À créer / à modifier | Rôle |
|---|---|---|
| `src-tauri/src/features/recording/domain/av_clock.rs` | à créer | origine commune, horodatage des paquets, silence pour un trou |
| `src-tauri/src/features/recording/infrastructure/microphone.rs` | à créer | capture `wasapi`, état du micro, débranchement |
| `src-tauri/src/features/recording/infrastructure/screen_recorder.rs` | à modifier | piste audio AAC dans le MP4 |
| `src-tauri/src/features/recording/mod.rs` | à modifier | contrôle du micro avant le compte à rebours, état « avec voix » |
| `src-tauri/src/lib.rs` | à modifier | fenêtre `mic-warning`, commandes « sans voix », « paramètres du micro » |
| `src/app/mic-warning/mic-warning.tsx` | à créer | les deux variantes de l'avertissement |
| `src/app/recording-bar/recording-bar.tsx` | à modifier | voyant du micro barré |
| `src-tauri/tests/av_clock.rs` | à créer | test d'intégration de la synchronisation |

Classes et patrons de conception : `AvClock` (domaine : horodatage → position dans la vidéo, silence pour un trou) · `Microphone` (trait, adaptateur `wasapi`, doublé dans les tests) · `MicStatus` (énumération des états).

### Cas limites et états à couvrir

| Cas | Ce que vit la personne | Tâche | Preuve |
|---|---|---|---|
| 30 minutes d'enregistrement | voix et clic au même moment à la 30e minute | T14 | test d'intégration « Horloge commune : à la 30e minute, le son et l'image… » + @manuel |
| Aucun micro branché | avertissement, « Enregistrer sans voix » ou « Annuler » | T15 | @manuel |
| Accès refusé par Windows | explication, « Ouvrir les paramètres du micro » | T15 | @manuel |
| « Annuler » | rien ne démarre, aucune vidéo | T15 | @manuel |
| Micro débranché en cours | notification, suite muette, vidéo complète | T16 | @manuel |
| Trou dans les paquets de son (charge du PC) | pas de décalage après le trou | T14 | test d'intégration |

## Tâches

> US terminée quand : la voix du créateur s'entend dans la vidéo, en même temps que ses gestes, même après 30 minutes ; sans micro ou sans accès, il est averti avant de commencer et peut enregistrer sans voix.

- [x] **T14 – Entendre sa voix dans la vidéo, synchronisée avec l'image** · US-005
  - Objectif : le micro par défaut de Windows est enregistré dans la vidéo MP4, sur la même horloge que l'image ; aucun décalage, même après 30 minutes
  - Dépend de : T10
  - Fichiers : à créer : `src-tauri/src/features/recording/domain/av_clock.rs`, `src-tauri/src/features/recording/infrastructure/microphone.rs`, `src-tauri/tests/av_clock.rs`, `src-tauri/src/features/recording/voice_feed.rs`, `src-tauri/src/features/recording/infrastructure/video_encoding.rs` · à modifier : `src-tauri/src/features/recording/infrastructure/screen_recorder.rs`, `src-tauri/src/features/recording/mod.rs`, `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock`
  - Vérification : US-005 critère 1 – dire « Je clique sur Insertion » en cliquant : dans la vidéo, la voix et l'onde du clic arrivent ensemble ; US-005 critère 4 – à la fin d'un enregistrement de 30 minutes, « top » et clic arrivent ensemble
  - Tests : « Horloge commune : à la 30e minute, le son et l'image gardent la même position », « Trou de 200 ms dans le son : silence inséré, pas de décalage ensuite » (intégration, `Microphone` doublé)
  - Attention : jamais d'horodatage par comptage d'échantillons seul (il dérive sur 30 minutes) : toujours l'horodatage QPC de WASAPI

- [x] **T15 – Être averti sans micro ou sans accès, et pouvoir enregistrer sans voix** · US-005
  - Objectif : avant le compte à rebours, sans micro : « Aucun micro trouvé » avec « Enregistrer sans voix » et « Annuler » ; accès refusé : l'explication, « Ouvrir les paramètres du micro », « Enregistrer sans voix », « Annuler » ; la fenêtre n'est jamais dans la vidéo
  - Dépend de : T14, T11
  - Fichiers : à créer : `src/app/mic-warning/mic-warning.tsx`, `src/features/recording/ui/composites/mic-warning-dialog.tsx`, `src/features/recording/ui/containers/mic-warning.tsx`, `src/features/recording/ui/containers/mic-warning.test.tsx`, `src-tauri/src/features/recording/microphone_gate.rs`, `src-tauri/src/features/recording/infrastructure/mic_warning_window.rs`, `src-tauri/tests/mic_choice.rs` · à modifier : `src-tauri/src/features/recording/mod.rs`, `src-tauri/src/lib.rs`, `src-tauri/src/features/recording/infrastructure/microphone.rs`, `src-tauri/src/features/recording/session.rs`, `src-tauri/src/features/recording/infrastructure/screen_recorder.rs`, `src-tauri/src/features/recording/recording_service.rs`, `src-tauri/src/features/recording/infrastructure/control_windows.rs`, `src-tauri/src/features/tray/recording_actions.rs`, `src-tauri/capabilities/default.json`, `src/shared/lib/recording-api.ts`, `src/main.tsx`
  - Vérification : US-005 critère 2 – micro débranché, « Démarrer » : avertissement ; « Enregistrer sans voix » : vidéo muette ; « Annuler » : aucune vidéo ; US-005 critère 3 – micro bloqué dans les paramètres de confidentialité : explication ; le bouton ouvre la page du micro des paramètres de Windows
  - Tests : aucun (rythme rapide : « Aucun micro branché : avertissement, puis enregistrement sans voix », « Aucun micro branché, « Annuler » : rien ne démarre », « Accès au micro refusé dans Windows : explication et lien vers les paramètres » sont `@manuel`)
  - Attention : l'accès refusé se reconnaît à l'erreur d'accès de WASAPI à l'ouverture du micro, pas seulement au registre ; Échap vaut « Annuler »

- [x] **T16 – Voir si la voix est enregistrée, et garder la vidéo si le micro se débranche** · US-005
  - Objectif : l'icône du micro de la barre est barrée quand la vidéo est sans voix ; un micro débranché en cours : l'image continue, la suite est muette, une notification Windows le signale
  - Dépend de : T14, T11, T13
  - Fichiers : à créer : `src-tauri/src/features/recording/infrastructure/microphone_probe.rs`, `src-tauri/tests/microphone_lost.rs`, `src/features/recording/ui/composites/recording-pill.test.tsx`, `src/features/recording/ui/containers/recording-bar.test.tsx` · à modifier : `src-tauri/src/features/recording/infrastructure/microphone.rs`, `src-tauri/src/features/recording/mod.rs`, `src/features/recording/ui/composites/recording-pill.tsx`, `src/features/recording/ui/containers/recording-bar.tsx`, `src/shared/lib/recording-api.ts`, `src-tauri/src/features/recording/voice_feed.rs`, `src-tauri/src/features/recording/domain/av_clock.rs`, `src-tauri/src/features/recording/domain/notice.rs`, `src-tauri/src/features/recording/infrastructure/screen_recorder.rs`, `src-tauri/src/features/recording/session.rs`, `src-tauri/src/features/recording/shared_recording.rs`, `src-tauri/src/features/recording/recording_service.rs`, `src-tauri/src/features/recording/capture_watch.rs`, `src-tauri/src/features/recording/infrastructure/control_windows.rs`, `src-tauri/src/lib.rs`
  - Vérification : US-005 critère 1 – débrancher le micro-casque à la 2e minute, continuer 1 minute : notification, vidéo de 3 minutes, voix pendant les 2 premières, icône barrée ensuite ; reproduit l'icône du micro de `docs/design/maquettes/US-004-enregistrer-l-ecran-avec-les-effets/retenue/` (normale et `est-coupe`)
  - Tests : aucun (rythme rapide : « Micro débranché au bout de 2 minutes : la vidéo continue, muette ensuite », « Voyant du micro : barré quand la vidéo est sans voix » sont `@manuel`)
  - Attention : la notification Windows est une fenêtre du système, donc visible dans la vidéo (voir « Points d'attention »)

## Ajouts proposés par Pulse

| Détail | Proposition | Pourquoi ça compte | Tâche | Décision |
|---|---|---|---|---|
| aucun | — | — | — | — |

## Choix faits par Pulse

- T14 · son en AAC 48 kHz mono · Autre possibilité : stéréo · Raison : une voix est mono ; fichier plus léger. · **Changé au test groupé (2026-12-07)** : stéréo, demandé par la personne (micro mono : même voix sur les deux canaux).
- T14 · micro par défaut, rôle « communications » d'abord, puis « console » · Autre possibilité : « console » seulement · Raison : un micro-casque est souvent réglé comme périphérique de communication.

## Points d'attention

| Risque | Tâche | Ce qu'on prévoit |
|---|---|---|
| Dérive du son sur 30 minutes (PRD § 8) | T14 | horloge commune QPC, test d'intégration et mesure manuelle sur 30 minutes |
| La notification « micro débranché » apparaît dans la vidéo (fenêtre du système, non protégeable) | T16 | accepté pour cette version, noté dans la fiche de test ; idée pour plus tard dans `docs/prd.md` : signaler dans la barre d'enregistrement plutôt que par une notification |
| Le micro par défaut change en cours (autre casque branché) | T16 | l'enregistrement garde le micro du démarrage ; s'il disparaît, même règle que le débranchement |

## Journal

> Une ligne par événement (règles de réalisation) : tâche enregistrée, plan validé ou modifié, correction, annulation, test groupé. La remarque est obligatoire pour un mode autonome, un test reporté ou non concluant, une relecture absente ou un constat laissé sans correction.

| Date | Tâche | Commit | Remarque (écart, limite connue, idée pour plus tard) |
|---|---|---|---|
| 2026-12-06 | — | — | plan validé (notification « micro débranché » visible dans la vidéo : acceptée pour cette version) |
| 2026-12-06 | T14 | (ce commit) | mode autonome · test reporté au test groupé · rythme rapide · relecture de l'US à la fin ; 2 tests `av_clock` et 8 tests unitaires verts ; écarts de fichiers : `voice_feed.rs` (recalage des paquets), `video_encoding.rs` (encodeur partagé, `screen_recorder.rs` sous 300 lignes) ; `wasapi` 0.28.0 ajouté (pile retenue) ; origine de l'horloge = première image (l'encodeur la prend pour zéro) ; l'encodeur date le son en comptant les échantillons : chaque paquet est recalé sur l'horodatage QPC (silence inséré ou échantillons écartés, tolérance 20 ms) ; piège : `windows-capture` 2.0.1 crée toujours une piste AAC, vide si l'audio est désactivé (une vidéo « sans voix » garde donc une piste muette) ; hypothèse à vérifier au test groupé : horodatage des images et du son dans la même base QPC ; pour T15 : distinguer l'accès refusé et ouvrir le micro avant le compte à rebours ; pour T16 : combler le silence si le micro disparaît |
| 2026-12-06 | T15 | (ce commit) | mode autonome · test reporté au test groupé · rythme rapide · relecture de l'US à la fin ; 5 tests `mic_choice`, 3 unitaires et 4 vitest verts ; écarts de fichiers : porte du micro (`microphone_gate.rs`), fenêtre `mic-warning` (`mic_warning_window.rs`), rangement front de US-004 ; verrou de session libre pendant l'avertissement ; commandes réservées à la fenêtre `mic-warning` ; petits choix notés : « Ouvrir les paramètres du micro » ferme l'explication sans démarrer (le créateur relance « Démarrer ») ; un autre échec d'ouverture (micro occupé) affiche « Aucun micro trouvé » ; fenêtre d'avertissement impossible à ouvrir ou à protéger = démarrage annulé ; limite : micro sondé puis rouvert après le compte à rebours (disparition entre les deux traitée par T16) |
| 2026-12-06 | T16 | (ce commit) | mode autonome · test reporté au test groupé · rythme rapide · relecture de l'US à la fin ; test `microphone_lost` et 4 vitest verts ; écarts de fichiers : branchement session/service/barre (événement `voice-state`), sonde déplacée dans `microphone_probe.rs` ; silence écrit au rythme de l'horloge jusqu'à l'arrêt ; petits choix notés : libellé « Sans voix » pour l'icône barrée ; micro sondé puis impossible à rouvrir après le compte à rebours = icône barrée et même notification « Micro débranché » ; limite : si l'encodeur refuse la piste voix (repli de T14), l'icône peut rester « Micro actif » sur une vidéo muette |
| 2026-12-06 | — | (ce commit) | examen de l'US : constats 1 à 5 corrigés (voix refusée par l'encodeur = icône barrée et micro fermé ; heure douteuse de WASAPI placée au compte courant ; silence plafonné à 2 s par paquet, écrit par tranches de 20 ms ; fil du micro détaché après le délai d'ouverture ; capability à part sans permission pour `mic-warning`) ; notification distincte « Enregistrement sans voix » quand la voix est indisponible dès le départ, « Micro débranché » réservé à une disparition en cours ; tests verts |
| 2026-12-07 | T14 | (ce commit) | choix changé au test groupé par la personne : voix en AAC 48 kHz stéréo (WASAPI ouvert en 2 canaux, Windows duplique un micro mono) ; horloge et recalage comptés en trames ; test `voice_track_is_stereo_aac` (lit 2 canaux dans le MP4 produit) et suite complète verts ; débit gardé à 96 kbit/s |
| 2026-12-07 | — | (ce commit) | test groupé concluant (fiche SMOKE-TEST de l'US, app en développement) |
