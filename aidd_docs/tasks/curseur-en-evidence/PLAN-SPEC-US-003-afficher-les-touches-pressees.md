# Plan – Wouzz – US-003 Afficher les touches pressées

> Produit par `/pulse:plan` le 2026-12-06 à partir de `SPEC-US-003-afficher-les-touches-pressees.md` (même dossier, verrouillée) et de `docs/technical.md`.
> La spec dit **ce que** l'utilisateur obtient ; ce plan décide **comment** le construire (« Conception technique »), puis le découpe en tâches.
> Un plan par spec, donc par user story. Numéros de tâche uniques dans tout le projet : ce plan reprend après le plus grand `Tn` des autres plans de `aidd_docs/tasks/`.
> La tâche « Mettre en ligne la première version » figure uniquement dans le plan de la **dernière US Indispensable du parcours** (`docs/user-stories.md`).
> Statuts : `[ ]` à faire · `[~]` en cours · `[x]` terminé : c'est le tableau de suivi des tâches.
> Une tâche qui attend une décision de la personne porte la sous-ligne facultative `En pause : Q<n> (votre décision)`.
> Chaque tâche est petite (une seule chose visible à tester) et livre de la valeur (découpage vertical).

## Vue d'ensemble

- **US** : US-003 – Afficher les touches pressées · **Groupe** : Mettre le curseur en évidence · **Priorité** : Indispensable
- **Tâches** : 4 (T6 à T9)
- **S'appuie sur** : US-001 (T1 calque, T2 menu de l'icône, T3 écrans), US-002 (T4 module d'écoute `input`)
- **Statut** : validé le 2026-12-06
- **Envoi** : local
- **En parallèle avec** : aucune

## Ordre des tâches

```mermaid
flowchart LR
    T6[T6 – Bandeau des raccourcis] --> T7[T7 – Silence dans un mot de passe]
    T6 --> T8[T8 – Enchaînement et ×3]
    T7 --> T9[T9 – Afficher aussi la frappe]
```

## Avant de commencer

- rien

## Conception technique

> D'après « Pile retenue », « Organisation des fichiers », « Données et contrôle d'accès » et « Secrets et variables d'environnement » de `docs/technical.md` : y renvoyer plutôt que les recopier.

### Pile et services

| Élément | Choix | Pourquoi (en une phrase) |
|---|---|---|
| Pile | Cœur Rust ; hook clavier bas niveau Win32 et UI Automation (détection du champ de mot de passe) via `windows` 0.101 (« Écoute souris/clavier » de « Pile retenue ») ; bandeau dessiné dans le calque Direct2D de US-001 | Tout se décide dans le cœur, avant le dessin : l'interface ne voit jamais une touche masquée. |
| Données | aucune touche gardée ; l'option « Afficher aussi la frappe » en mémoire (décochée à chaque lancement) | — |
| Services externes | aucun | 100 % local. |

### Écrans

| Écran de la spec | Adresse | Public ou réservé | Référencement (écran public) |
|---|---|---|---|
| L'affichage des touches | dans le calque d'effets, en bas au centre de l'écran du curseur (présentation : sans objet) | réservé (PC du créateur) | sans objet |
| L'option « Afficher aussi la frappe » | case à cocher du menu de l'icône (présentation : sans objet) | réservé (PC du créateur) | sans objet |

Maquette : aucune · Design : `docs/design.md` (§ 5 principe 3 : touches en IBM Plex Mono ; § 9 « Effets à l'écran » : liseré sombre, lisible sur fond clair et sombre). Le calque Direct2D n'a pas les polices du front : il emploie la police de secours mono de `docs/design.md` § 7 (Consolas, « Cascadia Mono »), présente sous Windows 11.

### Données

#### Raccourci affiché

**Stockée** : nulle part ; en mémoire le temps de l'affichage (environ 2 s)

| Champ | Type | Obligatoire | Contrainte |
|---|---|---|---|
| modificateurs | ensemble de Ctrl, Alt, Maj, Win | non | affichés dans cet ordre |
| touche | nom affiché, en français, selon la disposition du clavier | oui | — |
| répétitions | entier | oui | ≥ 1 ; affiché « ×n » à partir de 2 |

#### Option « Afficher aussi la frappe »

**Stockée** : en mémoire dans le cœur Rust (décochée à chaque lancement)

| Champ | Type | Obligatoire | Contrainte |
|---|---|---|---|
| afficher_frappe | booléen | oui | `false` au lancement |

**Contrôle d'accès vérifié** : sans objet (données sur le PC d'une seule personne, rien n'est gardé)

### Où chaque règle est vérifiée

| Règle de la spec | Où (base / serveur ; navigateur en plus) |
|---|---|
| Raccourcis et touches spéciales seulement ; Maj + lettre et AltGr = frappe ordinaire ; flèches non affichées | cœur Rust, domaine `key_display_rules` |
| 🔒 Rien dans un champ de mot de passe | cœur Rust, **avant** toute transmission au bandeau : l'état « champ de mot de passe » est lu au moment de la touche ; inconnu = traité comme mot de passe |
| Environ 2 s ; ordre ; sans chevauchement ; « ×n » | cœur Rust, domaine `keys_banner` |
| Option « Afficher aussi la frappe » | cœur Rust (menu de l'icône → état en mémoire) |

### Sécurité

- **Secrets** : aucun
- **Formulaires** : aucun
- **Checklist** : S1 ; S8 (pas de nouvelle dépendance ; fonctions `windows` UI Automation ajoutées) ; S9 (aucune touche gardée ni écrite) ; S11 (jamais une touche dans un journal, même en débogage) ; règle propre au projet : « L'affichage des touches ne révèle jamais un mot de passe » (mémoire projet, PRD § 6)

### Arbitrages

- **Ce que ce changement peut casser** : la frappe dans toutes les applications si le hook clavier tarde (même précaution que le hook souris de T4) ; le calque (fluidité avec le bandeau en plus, vérifiée dans la fiche de test).
- **Autre façon envisagée** : lire le type du champ au moment de chaque touche par UI Automation directement dans le hook ; écartée parce qu'un appel UI Automation peut prendre plus que le délai accordé au hook. On suit plutôt le focus par un abonnement UI Automation sur un fil à part, et le hook lit un état déjà calculé.

### Fichiers

Organisation générale : voir « Organisation des fichiers » dans `docs/technical.md`.

| Fichier | À créer / à modifier | Rôle |
|---|---|---|
| `src-tauri/src/features/input/domain/key_display_rules.rs` | à créer | décide si une touche s'affiche, et sous quel nom (raccourci, touche spéciale, frappe ordinaire, mot de passe) |
| `src-tauri/src/features/input/infrastructure/keyboard_hook.rs` | à créer | hook clavier bas niveau : lit la touche et les modificateurs, interroge les règles, transmet seulement ce qui doit s'afficher |
| `src-tauri/src/features/input/infrastructure/focus_watcher.rs` | à créer | suit le champ qui a le focus (UI Automation) et tient à jour « champ de mot de passe : oui / non / inconnu » |
| `src-tauri/src/features/overlay/domain/keys_banner.rs` | à créer | le bandeau : file des raccourcis, durée, regroupement « ×n », texte tapé |
| `src-tauri/src/features/overlay/infrastructure/overlay_window.rs` | à modifier | dessine le bandeau sur l'écran du curseur |
| `src-tauri/src/features/input/mod.rs` | à modifier | déclare les nouveaux fichiers |
| `src-tauri/src/features/tray/mod.rs` | à modifier | case « Afficher aussi la frappe » |
| `src-tauri/src/lib.rs` | à modifier | démarre l'écoute clavier et le suivi du focus |
| `src-tauri/tests/password_masking.rs` | à créer | tests d'intégration `@securite` du masquage |

Classes et patrons de conception : `KeyDisplayRules` (domaine, fonction pure : touche + modificateurs + état du champ + option → `Afficher(texte)` ou `Rien`) · `FocusProbe` (trait du domaine « le champ actif est-il un mot de passe ? », implémenté par `UiaFocusWatcher`, doublé dans les tests) · `KeyboardHook` (adaptateur Win32) · `KeysBanner` (domaine du bandeau, horloge passée en paramètre).

### Cas limites et états à couvrir

| Cas | Ce que vit la personne | Tâche | Preuve |
|---|---|---|---|
| Mot de passe tapé | aucun bandeau | T7 | test d'intégration « US-003-2 – Mot de passe tapé dans un champ de mot de passe : aucune touche ne s'affiche » |
| Ctrl + V dans un champ de mot de passe | aucun bandeau | T7 | test d'intégration « US-003-2 – Raccourci pressé dans un champ de mot de passe : il ne s'affiche pas non plus » |
| Champ dont le type ne se lit pas (application sans UI Automation) | aucun bandeau tant que le type reste inconnu (voir « Ajouts ») | T7 | test d'intégration (état inconnu → rien) |
| Focus qui vient d'entrer dans un champ de mot de passe, première touche immédiate | aucun bandeau : le texte tapé attend la confirmation de l'état du champ avant de s'afficher | T9 | test d'intégration « US-003-2 – Option cochée et champ de mot de passe… » |
| Maj + lettre, AltGr + à | aucun bandeau | T6 | @manuel (US-003-3) |
| Ctrl + C puis Ctrl + V en moins d'une seconde | les deux, dans l'ordre, sans chevauchement | T8 | @manuel (US-003-4) |
| Ctrl + Z maintenu (répétition automatique du clavier) | « Ctrl + Z ×n », le compteur monte | T8 | @manuel |
| Disposition QWERTY au lieu d'AZERTY | le bandeau montre la lettre de la disposition active | T6 | @manuel |
| Effets coupés | aucun bandeau | T6 | @manuel (US-003-1) |

## Tâches

> US terminée quand : le créateur presse ses raccourcis et le spectateur les lit en bas de l'écran, dans l'ordre ; la frappe ordinaire ne s'affiche que si l'option est cochée ; rien ne s'affiche jamais dans un champ de mot de passe.

- [x] **T6 – Voir ses raccourcis dans un bandeau en bas de l'écran** · US-003
  - Objectif : Ctrl + T (et tout raccourci avec Ctrl, Alt, Maj ou Win), Entrée, Échap, Tab, Retour arrière, Suppr et F1 à F12 s'affichent en bas de l'écran du curseur environ deux secondes ; la frappe ordinaire, Maj + lettre, AltGr + touche et les flèches ne s'affichent pas ; rien quand les effets sont coupés
  - Dépend de : T3, T4
  - Fichiers : à créer : `src-tauri/src/features/input/domain/key_display_rules.rs`, `src-tauri/src/features/input/infrastructure/keyboard_hook.rs`, `src-tauri/src/features/overlay/domain/keys_banner.rs`, `src-tauri/src/features/input/infrastructure/hook_thread.rs`, `src-tauri/src/features/overlay/infrastructure/banner_canvas.rs`, `src-tauri/src/features/overlay/infrastructure/keys_banner_layer.rs`, `src-tauri/src/features/overlay/infrastructure/screen.rs` · à modifier : `src-tauri/src/features/overlay/infrastructure/overlay_window.rs`, `src-tauri/src/features/input/mod.rs`, `src-tauri/src/lib.rs`, `src-tauri/Cargo.toml`, `src-tauri/src/features/input/infrastructure/mouse_hook.rs`, `src-tauri/src/features/overlay/infrastructure/layered_window.rs`, `src-tauri/src/features/overlay/infrastructure/pixel_surface.rs`, `src-tauri/src/features/overlay/infrastructure/wave_canvas.rs`, `src-tauri/src/features/overlay/mod.rs`, `src-tauri/src/features/tray/mod.rs`
  - Vérification : US-003 critère 1 – Ctrl + T dans Excel : « Ctrl + T » s'affiche puis s'efface ; US-003 critère 3 – taper « Total du trimestre », « Ventes » avec Maj et « claire@exemple.test » avec AltGr : rien ne s'affiche ; Entrée : « Entrée » s'affiche ; flèches : rien
  - Tests : aucun (rythme rapide : « Ctrl + T dans Excel… », « Phrase tapée… », « Majuscule tapée avec Maj… », « Touche Entrée seule… », « Flèche seule… », « "@" tapé avec AltGr… », « Effets coupés… » sont `@manuel`)
  - Attention : le hook rend la main immédiatement ; aucune touche n'est jamais écrite dans un journal

- [x] **T7 – Ne jamais rien afficher dans un champ de mot de passe** · US-003
  - Objectif : tant que le curseur de saisie est dans un champ de mot de passe (ou dans un champ dont le type ne se lit pas), aucune touche ne s'affiche, raccourcis et Entrée compris ; à la sortie du champ, les raccourcis s'affichent de nouveau
  - Dépend de : T6
  - Fichiers : à créer : `src-tauri/src/features/input/infrastructure/focus_watcher.rs`, `src-tauri/tests/password_masking.rs`, `src-tauri/src/features/input/domain/field_state.rs` · à modifier : `src-tauri/src/features/input/domain/key_display_rules.rs`, `src-tauri/Cargo.toml`, `src-tauri/src/features/input/infrastructure/keyboard_hook.rs`, `src-tauri/src/features/input/mod.rs`, `src-tauri/src/lib.rs`
  - Vérification : US-003 critère 2 – dans le champ « Mot de passe » d'une page de connexion de démonstration, taper « Soleil-2026 », presser Ctrl + V puis Entrée : rien ne s'affiche ; passer au champ « Recherche » et presser Ctrl + A : « Ctrl + A » s'affiche
  - Tests : « Mot de passe tapé dans un champ de mot de passe : aucune touche ne s'affiche », « Raccourci pressé dans un champ de mot de passe : il ne s'affiche pas non plus », « Sortie du champ de mot de passe : les raccourcis s'affichent de nouveau » (intégration, `@securite`), plus le cas « type du champ inconnu → rien »
  - Attention : la décision « rien » se prend dans le cœur, avant l'envoi au bandeau ; le doublage `FocusProbe` sert aux tests, l'adaptateur UI Automation suit le focus sur un fil à part

- [x] **T8 – Enchaîner les raccourcis dans l'ordre, et regrouper les répétitions** · US-003
  - Objectif : Ctrl + C puis Ctrl + V s'affichent dans l'ordre sans se chevaucher ; Ctrl + Z pressé trois fois s'affiche « Ctrl + Z ×3 »
  - Dépend de : T6
  - Fichiers : à modifier : `src-tauri/src/features/overlay/domain/keys_banner.rs`, `src-tauri/src/features/overlay/infrastructure/keys_banner_layer.rs`
  - Vérification : US-003 critère 4 – Ctrl + C puis Ctrl + V en moins d'une seconde : les deux dans l'ordre ; US-003 critère 1 – Ctrl + Z trois fois : « Ctrl + Z ×3 »
  - Tests : aucun (rythme rapide : « Ctrl + C puis Ctrl + V… », « Ctrl + Z pressé trois fois… » sont `@manuel`)

- [x] **T9 – Afficher aussi la frappe, sur option, jamais dans un mot de passe** · US-003
  - Objectif : la case « Afficher aussi la frappe » du menu de l'icône (décochée au lancement) fait apparaître le texte tapé au fil de la frappe, effacé environ deux secondes après la dernière touche ; rien dans un champ de mot de passe
  - Dépend de : T7
  - Fichiers : à créer : `src-tauri/src/features/input/domain/typing_option.rs`, `src-tauri/src/features/input/infrastructure/keyboard_layout.rs`, `src-tauri/src/features/overlay/domain/typed_line.rs` · à modifier : `src-tauri/src/features/tray/mod.rs`, `src-tauri/src/features/input/domain/key_display_rules.rs`, `src-tauri/src/features/overlay/domain/keys_banner.rs`, `src-tauri/tests/password_masking.rs`, `src-tauri/src/features/input/domain/field_state.rs`, `src-tauri/src/features/input/infrastructure/focus_watcher.rs`, `src-tauri/src/features/input/infrastructure/keyboard_hook.rs`, `src-tauri/src/features/input/mod.rs`, `src-tauri/src/features/overlay/infrastructure/keys_banner_layer.rs`, `src-tauri/src/features/overlay/infrastructure/overlay_window.rs`, `src-tauri/src/features/overlay/mod.rs`, `src-tauri/src/lib.rs`
  - Vérification : US-003 critère 3 (option) – cocher la case, taper « Total du trimestre » : la phrase s'affiche puis s'efface ; US-003 critère 2 – dans le champ « Mot de passe », taper « Soleil-2026 » avec la case cochée : rien
  - Tests : « Option "Afficher aussi la frappe" cochée et champ de mot de passe : rien ne s'affiche » (intégration, `@securite`) ; « Option cochée : la phrase tapée s'affiche » est `@manuel`
  - Attention : le texte tapé attend que l'état du champ soit confirmé (pas « inconnu ») avant de s'afficher, pour qu'une première touche tapée juste après l'entrée dans un champ de mot de passe ne passe jamais

## Ajouts proposés par Pulse

| Détail | Proposition | Pourquoi ça compte | Tâche | Décision |
|---|---|---|---|---|
| Champ de type inconnu | Quand le type du champ actif ne se lit pas, Wouzz se comporte comme dans un champ de mot de passe : rien ne s'affiche | Une application qui cache le type de ses champs ne doit pas pouvoir faire fuiter un mot de passe dans une vidéo | T7 | exigé par la sécurité |

## Points d'attention

| Risque | Tâche | Ce qu'on prévoit |
|---|---|---|
| Fuite d'un mot de passe dans une vidéo publiée | T7, T9 | décision dans le cœur avant le bandeau ; état inconnu = mot de passe ; tests d'intégration `@securite` ; vérifié à la main dans la fiche de test |
| Hook clavier trop lent : frappe ralentie dans toutes les applications | T6 | aucun appel UI Automation ni dessin dans le hook ; état du champ lu dans une variable déjà calculée |
| Applications qui n'exposent pas leurs champs à UI Automation : aucun bandeau | T7 | limite acceptée (sécurité d'abord) ; notée au journal si rencontrée |
| Antivirus qui juge suspecte l'écoute globale du clavier (PRD § 8) | T6 | aucun envoi réseau, rien d'écrit ; signature de l'installeur avant diffusion (hors de cette version) |

## Journal

> Une ligne par événement (règles de réalisation) : tâche enregistrée, plan validé ou modifié, correction, annulation, test groupé. La remarque est obligatoire pour un mode autonome, un test reporté ou non concluant, une relecture absente ou un constat laissé sans correction.

| Date | Tâche | Commit | Remarque (écart, limite connue, idée pour plus tard) |
|---|---|---|---|
| 2026-12-06 | — | — | plan validé (T6 : 6 fichiers dont 2 de branchement ; T9 : 4 fichiers dont 1 de test : avertissements acceptés) |
| 2026-12-06 | T6 | (ce commit) | mode autonome · test reporté au test groupé · rythme rapide · relecture de l'US à la fin ; écarts de fichiers : dessin du bandeau en 3 fichiers (`banner_canvas`, `keys_banner_layer`, `screen`), aides de fil partagées (`hook_thread`), features `windows` DirectWrite et KeyboardAndMouse (aucune nouvelle crate), échec du clavier signalé dans `tray` ; `run()` de `lib.rs` découpée ; petit choix noté : flèches et touches de navigation affichées seulement avec un modificateur (« Maj + ← ») ; limite : un vrai Ctrl gauche + Alt droit est pris pour AltGr |
| 2026-12-06 | T7 | (ce commit) | mode autonome · test reporté au test groupé · rythme rapide · relecture de l'US à la fin ; 5 tests `password_masking` verts ; écarts de fichiers : état du champ dans `domain/field_state.rs`, features `windows` COM et Accessibility (aucune nouvelle crate), branchement hook/`lib.rs` ; suivi du focus par `SetWinEventHook(EVENT_OBJECT_FOCUS)` (état passé à inconnu dès l'événement) + relève de secours 250 ms, plutôt qu'un abonnement UI Automation (exigeait la crate `windows-core`) ; limite : quelques ms entre l'événement Windows et son traitement, où un raccourci est jugé avec l'ancien état (aucun caractère de mot de passe concerné ; la frappe ordinaire de T9 attendra la confirmation) ; à tester à la main dans Chrome et Edge |
| 2026-12-06 | T8 | (ce commit) | mode autonome · test reporté au test groupé · rythme rapide · relecture de l'US à la fin ; écart de fichiers : adaptation dans `keys_banner_layer.rs` au lieu de `overlay_window.rs` (inchangé) ; petit choix noté : raccourcis côte à côte dans une seule pilule, le plus récent à droite, chacun effacé 2 s après sa pression, 44 caractères au plus (les plus anciens cèdent la place) ; à vérifier : texte non rogné à 125 % et 150 % |
| 2026-12-06 | T9 | (ce commit) | mode autonome · test reporté au test groupé · rythme rapide · relecture de l'US à la fin ; 11 tests `password_masking` verts ; écarts de fichiers : branchement dans 8 fichiers, ligne tapée dans `typed_line.rs`, lecture du clavier sortie du hook (`keyboard_layout.rs`) ; confirmation du texte tapé : cliché de focus (génération + relectures) à l'appui, caractère montré seulement après une relecture du champ postérieure à la touche, 150 ms au moins et génération inchangée, sinon toute l'attente est jetée (1 s sans relecture = refus) ; relève de secours passée de 250 à 100 ms ; petits choix notés : un raccourci remplace le texte tapé pendant 2 s, Retour arrière corrige le texte (option cochée) ; limites : lettres à touche morte (^ puis e) affichées sans accent, un événement de focus parasite efface la ligne |
| 2026-12-06 | — | (ce commit) | examen de l'US : constats 1 à 5 corrigés (relève du focus servie par sa propre boucle de messages ; confirmation par une relecture commencée ≥ 150 ms après la touche ; titres des scénarios US-003-2 dans les tests ; imports par `input/mod.rs` ; commentaire) ; 13 tests verts ; constats 6 (Verr. Maj, à constater au test groupé) et 7 écartés ; limite connue : Ctrl gauche + Alt gauche, qui produit les caractères d'AltGr, s'affiche comme un raccourci |
| 2026-12-07 | — | (ce commit) | test groupé concluant (fiche SMOKE-TEST de l'US, app en développement) |
