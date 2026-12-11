# Plan – Wouzz – US-036 Lire son texte au prompteur

> Produit par `/pulse:spirc` (étape plan) le 2026-12-11 à partir de `SPEC-US-036-lire-son-texte-au-prompteur.md` (même dossier, verrouillée) et de `docs/technical.md`.
> Statuts : `[ ]` à faire · `[~]` en cours · `[x]` terminé : c'est le tableau de suivi des tâches.

## Vue d'ensemble

- **US** : US-036 – Lire son texte au prompteur · **Groupe** : Enregistrer une vidéo · **Priorité** : Essentiel
- **Tâches** : 7 (T83 à T85, T87 à T90)
- **S'appuie sur** : US-004 (fenêtres de contrôle protégées), US-027 (panneau), US-018 (raccourcis)
- **Statut** : validé le 2026-12-11 (validation déléguée : objectif du créateur « sans me poser de questions »)
- **Envoi** : local (aucun dépôt distant relié)
- **En parallèle avec** : aucune (série réalisée à la suite)

## Ordre des tâches

```mermaid
flowchart LR
    T83[T83 – Ouvrir et écrire] --> T84[T84 – Faire défiler] --> T85[T85 – Raccourci] --> T87[T87 – Lecture identique à « prompter »] --> T88[T88 – Préférences dans les Réglages] --> T89[T89 – Commandes derrière une icône] --> T90[T90 – Barre en bas, opacités du fond et du texte]
```

## Avant de commencer

- rien

## Conception technique

> Analyse du projet `E:\IA-PULSE\projets\prompter` (même pile Tauri 2 + React) : son moteur de lecture (horloge, vitesse en mots par minute, poids des mots), sa ligne de repère et sa fenêtre protégée servent de modèle ; son code n'est pas copié tel quel (conventions de Wouzz).

### Pile et services

| Élément | Choix | Pourquoi (en une phrase) |
|---|---|---|
| Pile | Rust + Tauri 2 (fenêtre, stockage, raccourci global) ; React 19 + Tailwind + shadcn/ui (prompteur) | défilement fluide par `requestAnimationFrame` et `transform`, comme « prompter » |
| Données | `%APPDATA%\Wouzz\prompter.json` (texte, vitesse, taille), écriture atomique comme `settings_store.rs` | un fichier à part : un texte long n'alourdit pas `settings.json` (lu borné à 64 Ko) |
| Services externes | aucun | 100 % local |

### Écrans

| Écran de la spec | Adresse | Public ou réservé | Référencement (écran public) |
|---|---|---|---|
| Panneau de l'icône | fenêtre `panel` (`src/features/panel/ui/containers/panel.tsx`) | réservé | sans objet |
| Prompteur (vues « Écrire » et « Lire ») | nouvelle fenêtre `prompter`, entrée `src/app/prompter/` | réservé (fenêtre de contrôle, exclue de la capture) | sans objet |

Maquette : aucune. Motifs : boutons d'action en bas, compteur, état vide avec invitation.

### Données

#### Texte du prompteur (`PrompterDocument`)

**Stockée** : `%APPDATA%\Wouzz\prompter.json`.

| Champ | Type | Obligatoire | Contrainte |
|---|---|---|---|
| `text` | chaîne | non | 20 000 caractères au plus (comptés en caractères Unicode) |
| `speed_wpm` | entier | oui | 60 à 300, multiple de 10 ; 140 à l'origine |
| `text_size` | entier | oui | 24 à 72, multiple de 4 ; 40 à l'origine |

**Contrôle d'accès vérifié** : dans le cœur : seules les fenêtres `prompter` lisent et écrivent ; fichier abîmé ou hors bornes → valeurs d'origine (texte vide), sans écraser le fichier tant que le créateur n'écrit pas.

### Où chaque règle est vérifiée

| Règle de la spec | Où |
|---|---|
| Jamais dans la vidéo ; refus de s'ouvrir sinon | cœur : protection avant affichage (`protect_and_place`, règle « fail-closed » de `control_windows.rs`) |
| 🔒 20 000 caractères au plus, jamais tronqué en silence | cœur : la commande d'enregistrement refuse au-delà et garde l'ancien texte ; l'interface arrête la saisie en plus |
| Vitesse et taille bornées | cœur (refus) ; interface (boutons inactifs aux bornes) |
| Raccourci Ctrl + Alt + Pavé 5 sans conflit | cœur : `ShortcutAction` (refus des conflits existant, US-018) |

### Sécurité

- **Secrets** : aucun
- **Formulaires** : commandes réservées à la fenêtre `prompter` ; texte borné ; aucun texte du prompteur dans les journaux.
- **Checklist** : S5 (bornes dans le cœur), S6 (texte affiché comme du texte, jamais interprété en HTML), S9 (texte du créateur gardé localement seulement), S11. Autres : non concernés.

### Arbitrages

- **Ce que ce changement peut casser** : les identifiants Win32 des raccourcis (la nouvelle action va à la fin de `ALL`, tests `shortcuts.rs`, `shortcut_conflicts.rs`) ; le panneau (une entrée de plus : `panel.test.tsx`).
- **Autre façon envisagée** : afficher le texte dans le calque Direct2D ; écartée : le calque est capturé, le texte apparaîtrait dans la vidéo.

### Fichiers

| Fichier | À créer / à modifier | Rôle |
|---|---|---|
| `src-tauri/src/features/prompter/mod.rs` | à créer | module du prompteur |
| `src-tauri/src/features/prompter/domain/prompter_document.rs` | à créer | bornes, origine |
| `src-tauri/src/features/prompter/infrastructure/prompter_store.rs` | à créer | lecture et écriture de `prompter.json` |
| `src-tauri/src/features/prompter/infrastructure/prompter_window.rs` | à créer | fenêtre protégée, commandes |
| `src-tauri/src/lib.rs` | à modifier | déclarer module et commandes |
| `src-tauri/capabilities/default.json` | à modifier | la fenêtre `prompter` (événements) |
| `src/app/app.tsx` | à modifier | aiguiller la fenêtre `prompter` |
| `src/app/prompter/prompter.tsx` | à créer | entrée de la fenêtre |
| `src/features/prompter/ui/containers/prompter.tsx` | à créer | vues « Écrire » et « Lire » |
| `src/features/prompter/ui/composites/prompter-reader.tsx` | à créer | défilement, ligne de lecture |
| `src/shared/lib/prompter-api.ts` | à créer | appels au cœur |
| `src/features/panel/ui/containers/panel.tsx` | à modifier | entrée « Prompteur » |
| `src-tauri/src/features/input/domain/shortcut_action.rs` | à modifier | action « Prompteur : lire ou mettre en pause » |
| `src-tauri/src/startup.rs` | à modifier | `run_action` : prévenir la fenêtre `prompter` |
| `src-tauri/tests/prompter.rs` | à créer | tests d'intégration US-036 |

### Cas limites et états à couvrir

| Cas | Ce que vit la personne | Tâche | Preuve |
|---|---|---|---|
| prompteur vide | « Écrivez ou collez votre texte », « Lire » inactif | T83 | @manuel US-036-4 |
| collage de plus de 20 000 caractères | saisie arrêtée à 20 000, compteur en erreur ; le cœur refuse au-delà | T83 | test « US-036-4 » |
| `prompter.json` absent ou abîmé | prompteur vide, vitesse 140, taille 40 | T83 | test « US-036-3 » (relecture) + relecture |
| protection impossible | le prompteur ne s'ouvre pas, un message le dit | T83 | relecture |
| « Prompteur » cliqué deux fois | une seule fenêtre, ramenée devant | T83 | @manuel |
| fin du texte | défilement arrêté, « Recommencer » proposé | T84 | @manuel |
| vitesse ou taille aux bornes | boutons − ou + inactifs | T84 | @manuel |
| raccourci avec prompteur fermé ou vide | sans effet | T85 | @manuel |
| texte avec `<script>` | affiché tel quel, comme du texte | T83 | @manuel |

## Tâches

> US terminée quand : le créateur ouvre le prompteur depuis le panneau, y colle son texte, le lit pendant qu'il défile, le met en pause d'un Ctrl + Alt + Pavé 5, et ne le voit jamais dans la vidéo.

- [x] **T83 – Ouvrir le prompteur et y écrire son texte** · US-036
  - Objectif : depuis le panneau, « Prompteur » ouvre une fenêtre toujours au premier plan, exclue de la capture, où le créateur écrit ou colle son texte (compteur, 20 000 au plus), retrouvé au lancement suivant.
  - Dépend de : —
  - Fichiers : à créer : `src-tauri/src/features/prompter/mod.rs`, `src-tauri/src/features/prompter/domain/prompter_document.rs`, `src-tauri/src/features/prompter/infrastructure/prompter_store.rs`, `src-tauri/src/features/prompter/infrastructure/prompter_window.rs`, `src/app/prompter/prompter.tsx`, `src/features/prompter/ui/containers/prompter.tsx`, `src/shared/lib/prompter-api.ts`, `src-tauri/tests/prompter.rs` · à modifier : `src-tauri/src/lib.rs`, `src-tauri/capabilities/default.json`, `src/app/app.tsx`, `src/features/panel/ui/containers/panel.tsx` · réel : routage dans `src/main.tsx` (et non `app.tsx`, écran provisoire) ; écart : `src/features/prompter/ui/containers/use-prompter-document.ts`, `src/features/prompter/ui/composites/prompter-writer.tsx`, `src/features/prompter/ui/composites/prompter-title-bar.tsx` (fichiers courts), `src-tauri/src/features/recording/domain/notice.rs` (notification « Prompteur indisponible »), `src-tauri/src/features/tray/mod.rs` (réexport), `src/shared/lib/panel-api.ts`, `src/features/panel/ui/containers/panel.test.tsx`
  - Vérification : US-036 critère 3, critère 4 ; le prompteur absent d'une capture (critère 1, partie « jamais dans la vidéo »)
  - Tests : « Texte, vitesse et taille relus après un redémarrage » (@US-036-3, intégration) · « Texte de 20 001 caractères refusé, l'ancien texte est gardé » (@US-036-4, intégration)
  - Attention : tranche verticale de 12 fichiers (fenêtre nouvelle : entrée, cœur, stockage, capability) ; protection avant affichage, création hors du fil principal, environnement WebView2 commun (mémoire) ; `core:event:allow-listen` dans la capability ; aucune trace du texte dans les journaux.

- [x] **T84 – Faire défiler le texte à la vitesse choisie** · US-036
  - Objectif : dans la vue « Lire », le texte défile en continu vers la ligne de lecture ; Lecture/Pause, Recommencer, vitesse (60 à 300 mots/min) et taille du texte (24 à 72) se règlent et sont gardés.
  - Dépend de : T83
  - Fichiers : à créer : `src/features/prompter/ui/composites/prompter-reader.tsx` · à modifier : `src/features/prompter/ui/containers/prompter.tsx`, `src/shared/lib/prompter-api.ts` · écart : `src/features/prompter/ui/containers/use-scroll-playback.ts` (boucle de défilement), `src/features/prompter/ui/containers/use-prompter-document.ts` (vitesse et taille gardées)
  - Vérification : US-036 critère 1
  - Tests : aucun (défilement d'interface, @manuel ; la règle de bornes est testée en T83)

- [x] **T85 – Lire ou mettre en pause d'un raccourci** · US-036
  - Objectif : Ctrl + Alt + Pavé 5 (personnalisable dans Réglages > Raccourcis) lance ou met en pause le défilement depuis n'importe quelle application.
  - Dépend de : T84
  - Fichiers : à modifier : `src-tauri/src/features/input/domain/shortcut_action.rs`, `src-tauri/src/startup.rs`, `src/features/prompter/ui/containers/prompter.tsx` · tests : `src-tauri/tests/prompter.rs` · écart : `src-tauri/src/features/prompter/infrastructure/prompter_window.rs` (événement `prompter-toggle`), `src-tauri/src/features/recording/domain/notice.rs` (raccourci déjà pris), `src/shared/lib/prompter-api.ts`, `src/shared/lib/shortcuts-api.ts`, `src-tauri/tests/shortcuts.rs`, `src-tauri/tests/bubble_fullscreen.rs` (rang de la dernière action)
  - Vérification : US-036 critère 2
  - Tests : « Le raccourci du prompteur vaut Ctrl + Alt + Pavé 5 à l'origine, sans conflit » (@US-036-2, intégration)
  - Attention : l'action va à la fin de `ALL` (identifiants Win32 inchangés) ; le raccourci est masqué de l'affichage des touches comme les autres raccourcis de Wouzz.

- [x] **T87 – Lire exactement comme dans le projet « prompter »** · US-036
  - Objectif : la vue « Lire » reprend tout le rendu et le moteur de `E:/IA-PULSE/projets/prompter` : Markdown, poids et pauses, ligne par calques, mot par mot, karaoké, surligneur, fondu, estompage, ligne de repère, miroir, compte à rebours, molette, touches, sections, temps, reprise, plein écran.
  - Dépend de : T85
  - Fichiers : à créer : `src/features/prompter/domain/`, `src/features/prompter/ui/composites/`, `src/features/prompter/ui/containers/` · à modifier : `src/features/prompter/ui/containers/prompter.tsx`, `package.json` (`marked` 18.0.9, accord du créateur)
  - Vérification : US-036 critères 1, 5 et 6
  - Tests : les tests du projet « prompter » repris avec le code (Vitest)
  - Attention : repris à l'identique ; seuls changent l'organisation des fichiers, les noms et l'ajustement à la hauteur de la fenêtre.

- [x] **T88 – Régler le prompteur dans les Réglages** · US-036
  - Objectif : une rubrique « Prompteur » dans les Réglages porte toutes les préférences d'apparence et de lecture ; le prompteur ouvert les suit aussitôt ; elles sont gardées, comme la place de la fenêtre et la position de lecture.
  - Dépend de : T87
  - Fichiers : à créer : `src-tauri/src/features/prompter/domain/prompter_preferences.rs`, `src-tauri/src/features/prompter/infrastructure/prompter_preferences_store.rs`, `src/shared/lib/prompter-preferences-api.ts`, `src/features/settings/ui/containers/prompter-pane.tsx` · à modifier : `src-tauri/src/features/prompter/infrastructure/prompter_window.rs`, `src-tauri/src/lib.rs`, `src/features/settings/ui/containers/settings.tsx`, `src-tauri/tests/prompter.rs`
  - Vérification : US-036 critère 7
  - Tests : « Préférences relues après un redémarrage » et « Valeur hors bornes refusée » (@US-036-7, intégration)

- [x] **T89 – Cacher les commandes derrière une icône** · US-036
  - Objectif : en lecture, seule une petite icône « Commandes » est visible ; un clic ouvre ou ferme une barre de petits boutons (Lecture, Début, vitesse, taille, section, temps, Écrire).
  - Dépend de : T87
  - Fichiers : à modifier : `src/features/prompter/ui/composites/prompter-controls.tsx`, `src/features/prompter/ui/composites/prompter-reader.tsx`
  - Vérification : US-036 critère 8
  - Tests : « barre fermée à l'ouverture, ouverte au clic » (Vitest)

- [x] **T90 – Barre tout en bas, opacités du fond et du texte** · US-036
  - Objectif : la barre de commandes s'ouvre au bas de la fenêtre avec un bouton « Fermer » ; l'opacité du fond et celle du texte se règlent dans Réglages > Prompteur.
  - Dépend de : T88, T89
  - Fichiers : à modifier : `src/features/prompter/ui/composites/prompter-controls.tsx`, `src/features/prompter/ui/composites/teleprompter.tsx`, `src/features/prompter/ui/composites/vertical-stage.tsx`, `src/features/settings/ui/sections/prompter-window-section.tsx`, `src-tauri/src/features/prompter/domain/prompter_appearance.rs`, `src-tauri/tests/prompter.rs`
  - Vérification : US-036 critères 7 et 8
  - Tests : « la barre se ferme par son bouton » (Vitest), opacités relues et bornées (@US-036-7, intégration)

## Choix faits par Pulse

> Ajouts du 2026-12-11 (retours du créateur) :
> - Deux défauts de « prompter » non repris : en Fondu, le texte n'avançait jamais (illisible après le premier écran) ; en mode Ligne, les calques défilaient avec le texte.
> - L'opacité de la fenêtre agit en vue « Lire » ; la vue « Écrire », les commandes et les messages restent opaques. Minimum 20 %, pour que la fenêtre reste trouvable.
> - Ctrl + Alt + Début ramène la lecture au début, comme dans « prompter ».
> - L'ancienne vitesse et l'ancienne taille de texte repartent aux valeurs d'origine (140 et 48) ; le texte est gardé.

- T83 · validation de la spec et du plan prise sans vous, à la demande de l'objectif « sans me poser de questions » · Autre possibilité : s'arrêter pour votre accord · Raison : votre consigne ; tout est à revoir au test groupé
- T83 · texte gardé dans un fichier à part `prompter.json` · Autre possibilité : dans `settings.json` · Raison : `settings.json` est lu borné à 64 Ko
- T85 · raccourci Ctrl + Maj + P · remplacé par vous : Ctrl + Alt + Pavé 5 (2026-12-11)

## Questions en attente

- [x] Constat 6 de l'examen · Ctrl + Maj + P est pris à tout Windows tant que Wouzz tourne (palette de VS Code, fenêtre privée de Firefox) · Options : garder (personnalisable) / un raccourci moins courant / actif seulement prompteur ouvert · Pour la tâche T85 · Réponse (2026-12-11) : Ctrl + Alt + Pavé 5

## Points d'attention

| Risque | Tâche | Ce qu'on prévoit |
|---|---|---|
| le prompteur visible dans la vidéo | T83 | protection avant affichage, fail-closed ; vérifié au test groupé |
| texte personnel | T83 | local seulement, jamais journalisé |

## Journal

| Date | Tâche | Commit | Remarque (écart, limite connue, idée pour plus tard) |
|---|---|---|---|
| 2026-12-11 | — | — | plan validé (validation déléguée : objectif « sans me poser de questions ») |
| 2026-12-11 | T83 | feat(T83): ouvre le prompteur et garde son texte | mode autonome · test reporté · rythme rapide · relecture de l'US à la fin · écart : routage dans `main.tsx`, 3 fichiers découpés, notification « Prompteur indisponible » · limite : un `prompter.json` verrouillé à la lecture sera écrasé à la première frappe |
| 2026-12-11 | T84 | feat(T84): fait défiler le texte du prompteur | mode autonome · test reporté · rythme rapide · relecture de l'US à la fin · défilement linéaire sur la hauteur (sans poids par mot) |
| 2026-12-11 | T85 | feat(T85): lit ou met en pause le prompteur d'un raccourci | mode autonome · test reporté · rythme rapide · relecture de l'US à la fin · prompteur fermé ou vue Écrire : raccourci sans effet |
| 2026-12-11 | — | fix(US-036): garde la fin du texte à la limite et cache la frappe dans Wouzz | examen de l'US : 1 Critique, 1 Haute, 4 Moyenne, 3 Basse corrigés · écart de besoin (Ctrl + Maj + P global) en attente de décision |
| 2026-12-11 | — | — | audit de sécurité de fin : 🟢 Bon, 0 bloquant(s), 0 corrigé(s) · aidd_docs/securite/2026-12-11-US-034-US-035-US-036.md |
| 2026-12-11 | T85 | fix(US-036): passe le raccourci du prompteur sur le pavé numérique | décision du créateur : Ctrl + Alt + Pavé 5 remplace Ctrl + Maj + P (déjà pris par VS Code et Firefox) |
| 2026-12-11 | T87 à T89 | — | retours du créateur au test : lecture identique à « prompter », préférences dans les Réglages, commandes réduites derrière une icône · `marked` 18.0.9 accepté |
| 2026-12-11 | T88 | — | ajout du créateur : taille et position de la fenêtre gardées, opacité de la fenêtre réglable (20 à 100 %) |
| 2026-12-11 | T87 à T89 | feat(T87-T89): reprend la lecture de « prompter » et ses préférences | examen : 1 Critique, 5 Moyenne, 3 Basse corrigés · 2 Basse gardées (anciennes vitesse et taille oubliées, `prompter-reading.tsx` long) · suite complète ✅ · test par le créateur en attente |
| 2026-12-11 | T90 | — | retours du créateur au test : barre mal placée, bouton de fermeture, opacités du fond et du texte |
| 2026-12-11 | T90 | fix(T90): place la barre du prompteur en bas et règle l'opacité du fond et du texte | rendu contrôlé à l'écran (navigateur) · test par le créateur en attente |
| 2026-12-12 | — | — | test groupé concluant (« Tout est bon ») |
