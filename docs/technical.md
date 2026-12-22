# Choix techniques – Wouzz

> Produit par `/pulse:tech` (dans `/pulse:nouveau`) le 2026-12-06. Ce document dit **avec quoi** l'outil est construit : c'est la source unique pour la spec, le plan et le code. Il reste lisible par une personne non technique.

## En une phrase

Wouzz est une app de bureau Windows 11 construite avec Rust et Tauri 2 (cœur natif + fenêtres de contrôle en React), distribuée par un installeur `.exe`, sans serveur ni compte (seuls accès réseau : ceux de « Services externes », en lecture), pour un coût mensuel de 0 €.

## Pile retenue

| Élément | Choix | Version |
|---|---|---|
| Langage(s) | Rust (cœur : capture, encodage, son, raccourcis, calque, transcription) ; TypeScript (fenêtres de contrôle) | Rust 1.100 (MSVC), édition 2024 ; TypeScript 6.0.3 (version du modèle officiel Tauri) |
| Framework (ou aucun) | Tauri 2 (app de bureau, WebView2) ; React + Vite ; Tailwind CSS ; shadcn/ui (composants copiés dans le projet) | `tauri` 2.13, `@tauri-apps/cli` 2.13.0, `@tauri-apps/api` 2.13.0 ; React 19.3.1 ; Vite 8.4.1 ; Tailwind 4.3.5 (`@tailwindcss/vite`) ; `shadcn` 4.24.1 (préréglage radix-nova, base Radix `radix-ui` 1.8.2, utilitaire `cn` 0.5.2, icônes `lucide-react` 1.88.0) ; `marked` 18.0.9 (lecture du Markdown du prompteur, jamais rendu en HTML) ; polices `@fontsource/ibm-plex-sans` 5.3.1 et `@fontsource/ibm-plex-mono` 5.3.2 (embarquées, aucun chargement réseau) |
| Calque d'effets | Fenêtre Win32 transparente, toujours au-dessus, qui laisse passer les clics, dessinée en Direct2D via `windows` (windows-rs) – hors WebView pour la fluidité | `windows` 0.101 |
| Capture et encodage | `windows-capture` (Windows.Graphics.Capture + encodeur MP4 matériel Media Foundation, piste audio AAC) | 2.0.1 |
| Son | `wasapi` (micro + son du PC en boucle), mixage et synchronisation dans le cœur Rust | 0.28 |
| Écoute souris/clavier | Hooks bas niveau Win32 + UI Automation (détection des champs de mot de passe) via `windows` | 0.101 |
| Transcription | `whisper-rs` (whisper.cpp sur processeur), sous-titres FR → `.srt` ; compilation : CMake + C++ (Build Tools) | 0.16 |
| Permission caméra de la bulle | `webview2-com` (abonnement `add_PermissionRequested` de la seule bulle caméra, via `with_webview`) ; version identique à celle que Tauri/wry embarquent déjà | 0.39.1 |
| Données (stockage) | Fichiers locaux : réglages et préréglages en JSON dans `%APPDATA%\Wouzz\` ; vidéos et `.srt` dans `Vidéos\Wouzz\` | — |
| Connexion des utilisateurs (ou aucune) | aucune | — |
| Code serveur (ou aucun) | aucun | — |
| Hébergement | aucun (app installée) ; code dans un dépôt GitHub public, licence MIT | — |
| Export (US-039) | `ffmpeg`, programme séparé, GPL v3, ni embarqué ni hébergé par Wouzz ; il doit fournir `libx264` et `aac` ; cherché à chaque export dans le PATH (dossiers absolus), puis dans `%LOCALAPPDATA%\Wouzz\ffmpeg\` ; archive extraite par le `tar.exe` de Windows ; limite connue : un dossier du PATH modifiable par d'autres comptes (`C:\ffmpeg\bin` sur un PC partagé) n'est pas détecté, installer FFmpeg dans son profil ou dans `Program Files` | celui du PC, sinon 9.1 |
| Services externes | aucun envoi de données ; accès réseau en lecture seulement : le téléchargement unique du modèle de transcription (Hugging Face, dépôt public `ggerganov/whisper.cpp`, après accord du créateur, taille et empreinte SHA-256 vérifiées) ; si le PC n'a pas de `ffmpeg` utilisable, celui de l'outil d'export (GitHub, `GyanD/codexffmpeg`, `ffmpeg-9.1-essentials_build.zip`, 119 467 219 octets, mêmes accord et contrôles ; US-039) ; le numéro de la dernière version publiée (API publique de GitHub, `releases/latest` du dépôt `jdelauney/wouzz`, sans jeton, à chaque lancement sauf si le créateur l'a désactivé, et à la demande ; US-041) | — |
| Tests automatiques | Rust : `cargo test` (tests dans le fichier + `src-tauri/tests/`) ; front : Vitest + Testing Library (jsdom) ; bout en bout : aucun | Vitest 5.1.2 ; `@testing-library/react` 16.3.3 ; jsdom 31.0.1 |
| Qualité | `cargo fmt`, `cargo clippy` ; Biome (lint + format du front, hors Markdown) ; `tsc` (types) | Biome 2.6.10 |
| Installeur | Bundler NSIS de Tauri → `Wouzz_x.y.z_x64-setup.exe` signé avec le certificat auto-signé « CN=IA-PULSE » (avertissement SmartScreen maintenu) | — |

## Comment les pièces s'assemblent

```mermaid
flowchart LR
  user([Créateur]) --> tray[Icône zone de notification]
  user --> ui[Fenêtres de contrôle<br/>React + shadcn dans WebView2<br/>exclues de la capture]
  tray --> core
  ui <-->|commandes et événements Tauri| core[Cœur Rust]
  core --> hooks[Hooks souris/clavier<br/>+ UI Automation]
  hooks --> overlay[Calque d'effets<br/>Win32 + Direct2D]
  core --> capture[windows-capture<br/>écran + calque + curseur]
  core --> audio[wasapi<br/>micro + son du PC]
  capture --> mp4[(Vidéos\Wouzz\*.mp4)]
  audio --> mp4
  core --> whisper[whisper-rs] --> srt[(*.srt)]
  core --> settings[(%APPDATA%\Wouzz\*.json)]
```

Le cœur Rust fait tout le travail lourd et garde toutes les données sur le PC. Les fenêtres de contrôle (React) lui parlent par les commandes et événements de Tauri, et sont protégées de la capture (`set_content_protected`, qui applique `WDA_EXCLUDEFROMCAPTURE`). Le calque d'effets, lui, n'est pas protégé : il est capturé avec l'écran. Aucun secret ; les seuls accès réseau sont ceux de « Services externes ».

## Organisation des fichiers

> Projet neuf : organisation décidée ; les dossiers sont créés au fil des tâches. Tauri impose `src-tauri/` (Rust) et le front à la racine (`src/`, `index.html`, `vite.config.ts`).

**Palier 2 (métier)** dans le cœur Rust : les règles (géométrie de l'anneau, durée des effets, masquage des touches, nommage des vidéos, découpage des sous-titres) se testent sans Windows ni écran. **Palier 1** pour le front : des écrans de réglages sans règle métier propre.

```
.
├── src-tauri/                         cœur Rust (imposé par Tauri)
│   ├── Cargo.toml, tauri.conf.json, build.rs, capabilities/, icons/
│   ├── src/
│   │   ├── main.rs, lib.rs            démarrage, assemblage, commandes Tauri
│   │   ├── features/
│   │   │   ├── overlay/               calque d'effets : domain/ (anneau, onde, bandeau), infrastructure/ (fenêtre Win32, Direct2D)
│   │   │   ├── input/                 domain/ (raccourcis, masquage mot de passe), infrastructure/ (hooks, UI Automation)
│   │   │   ├── recording/             domain/ (nommage, états), infrastructure/ (windows-capture, wasapi, mixage)
│   │   │   ├── captions/              domain/ (découpage .srt), infrastructure/ (whisper-rs)
│   │   │   ├── presets/               domain/ (préréglage « Tutoriel », validation), infrastructure/ (fichiers JSON)
│   │   │   └── tray/                  icône et menu de la zone de notification
│   │   └── shared/
│   └── tests/                         tests d'intégration Rust
├── src/                               fenêtres de contrôle (React)
│   ├── app/                           une entrée par fenêtre : onboarding/, settings/, recording-bar/, finish/
│   ├── features/<nom>/ui/             containers/, sections/, composites/, elements/
│   ├── shared/ui/                     composants shadcn/ui et éléments d'interface partagés (alias `@/shared/ui`)
│   ├── shared/lib/                    appels au cœur (`invoke`), utilitaires partagés
│   └── styles/theme.css               thème : nuances, rôles de `docs/design.md`, variables shadcn/Tailwind
├── public/                            fichiers servis tels quels (icônes)
├── index.html, vite.config.ts, tsconfig.json, biome.json, components.json, package.json
├── docs/, aidd_docs/                  documents du projet, publics
└── CLAUDE.md, README.md, .gitignore, .env.example
```

- **Nommage** : front en kebab-case avec suffixes du catalogue Pulse (`item-card.tsx`, `presets.schema.ts`) ; Rust en snake_case (imposé par le langage : `click_wave.rs`, `preset_rules.rs`), un module par fichier. Rôle lisible dans le nom : `*_rules.rs`, `*_repository.rs`, `*_adapter.rs`.
- **Tests** : Rust dans le même fichier (`#[cfg(test)] mod tests`) et `src-tauri/tests/` pour l'intégration ; front à côté du fichier testé (`item-card.test.tsx`).
- **Dépendances** : `domain/` n'importe ni `windows`, ni `tauri`, ni le système de fichiers.
- **Travaux longs sans état gardé** (`subtitled_video.rs`, `export_video.rs`) : des fonctions libres qui reçoivent tout en paramètre (outil, vidéo, réglages, arrêt, avancement) ; une structure seulement quand un état ou une ressource est à tenir (`FfmpegProcess`, `ExportJobs`).

## Commandes du projet

| Action | Commande |
|---|---|
| Installer les dépendances | `npm install` |
| Lancer en local | `npm run tauri dev` (ouvre l'app ; l'icône apparaît près de l'horloge) |
| Tester | `cargo test --manifest-path src-tauri/Cargo.toml` et `npm run test` |
| Tester de bout en bout (navigateur) | aucune |
| Contrôles automatiques (lint, format, types) | `cargo fmt --manifest-path src-tauri/Cargo.toml --check` et `cargo clippy --manifest-path src-tauri/Cargo.toml -- -D warnings` et `npm run check` |
| Auditer les dépendances | `npm audit` et `cargo audit` (après `cargo install cargo-audit`) |
| Construire | `npm run installeur` (lance `tauri build` sans laisser de chemin personnel (session Windows, dossier du projet) dans le programme, puis le vérifie ; réécrit d'abord `LICENCES-TIERCES.txt`, joint à l'installeur ; installeur produit dans le dossier bundle/nsis de src-tauri/target/release) |
| Déployer | tag « vX.Y.Z » sur main, puis GitHub Release « Wouzz X.Y.Z » avec le seul « Wouzz_X.Y.Z_x64-setup.exe » |

## Données et contrôle d'accès

- Où sont les données : sur le PC uniquement. Réglages et préréglages : `%APPDATA%\Wouzz\` (JSON). Prompteur (US-036) : texte et position de lecture dans `prompter.json`, préférences dans `prompter-preferences.json`, place et taille de la fenêtre dans `prompter-window.json` (même dossier). Vidéos et sous-titres : `Vidéos\Wouzz\`. Modèle de transcription : `%LOCALAPPDATA%\Wouzz\models\ggml-small-q5_1.bin` (≈ 190 Mo, téléchargé une fois, à côté de `wouzz.exe`). Outil d'export téléchargé (US-039) : `%LOCALAPPDATA%\Wouzz\ffmpeg\` (`ffmpeg.exe` et `LICENSE`, ≈ 111 Mo) ; dossier de travail `%LOCALAPPDATA%\Wouzz\ffmpeg-download\`, effacé à la fin et au lancement (≈ 230 Mo libres nécessaires pendant l'installation). Copie temporaire de la voix pendant la transcription : `%TEMP%\Wouzz\*.pcm`, effacée après usage. Transcription de départ de chaque vidéo corrigée (US-033) : `%LOCALAPPDATA%\Wouzz\captions-origin\<empreinte>.srt`, avec le chemin de sa vidéo dans `%LOCALAPPDATA%\Wouzz\captions-origin-videos\<empreinte>.video` ; les deux sont effacés au lancement quand la vidéo n'existe plus. La bulle caméra (US-011) partage le profil WebView2 commun des autres fenêtres (`%LOCALAPPDATA%\ch.wouzz.app\EBWebView`) : un second environnement (dossier `camera-bubble-webview`, arguments `--use-fake-ui-for-media-stream`) ne démarre pas dans le même processus (« Défaillance irrémédiable », 0x8000FFFF). La bulle, et elle seule, accepte la demande d'accès à la caméra (`add_PermissionRequested`, caisse `webview2-com`, seul le type caméra est accepté) ; l'accès réel reste soumis aux paramètres de confidentialité de Windows. L'ancien dossier `%LOCALAPPDATA%\Wouzz\camera-bubble-webview\` n'est plus utilisé et peut être supprimé.
- Qui peut lire, créer, modifier, supprimer quoi : la session Windows du créateur seule (droits du système de fichiers).
- Où ce contrôle est vérifié : par Windows (aucun serveur, aucun partage). Règles propres : les fenêtres de contrôle sont exclues de la capture ; l'affichage des touches se coupe dans un champ de mot de passe (vérifié dans le cœur Rust, pas dans l'interface).
- Sauvegarde et restauration : aucune automatique ; un fichier de réglages abîmé est remplacé par le préréglage « Tutoriel » (US-016).
- **Profils d'export personnels (US-040)** : `%APPDATA%\Wouzz\export-profiles.json` (version 1, 20 au plus), relu à chaque ouverture du choix ; fichier abîmé mis de côté en `export-profiles.json.abime`, entrée invalide ignorée seule. La page envoie un identifiant, un nom et des valeurs de listes fermées ; le cœur les contrôle. Dans `settings.json`, `last_export_profile` vaut un identifiant fourni ou `personal:<nom>` ; disparu, « YouTube ».
- **Limite de poids (US-040)** : 1 Mo = 1 000 000 octets ; deux passes `libx264`, fichier de travail pesé avant publication, 3 essais au plus, jamais `-fs`. Journaux de passe dans `%TEMP%\Wouzz\export-passes\<pid>-<n>\`, effacés à la fin de chaque export et au lancement (seulement les dossiers de ce nom, sans suivre un lien). La limite est vérifiée avant de fermer la fenêtre du choix ; refusée, le message va sous le champ (événement `export-limit-check`) et un autre choix est attendu. `settings.json` : `last_export_limit` (en Mo). `export-profiles.json` : `max_megabytes`, facultatif, obligatoire pour un profil parti de « Taille maximale ».

## Secrets et variables d'environnement

- Fichier local non versionné : aucun nécessaire ; modèle versionné aux valeurs vides : `.env.example` (vide).
- Variables : aucune en production. En développement seulement (`npm run tauri dev`, jamais lue par l'installeur) : `WOUZZ_DISK_THRESHOLD_MB` (entier, en Mo) remplace les deux seuils d'espace libre de l'enregistrement (1 Go au démarrage, 500 Mo en cours), pour tester le disque plein à la main. `WOUZZ_DEV_CAPTURE_CONTROLS=1` lève la protection contre la capture des fenêtres de contrôle, pour en faire des captures d'écran ; compilée dans les versions de debug seulement (`cfg(debug_assertions)`), absente de l'installeur. `WOUZZ_DEV_INSTALLED_VERSION` (« 0.1.0 ») fait passer Wouzz pour une ancienne version, pour voir l'annonce d'une mise à jour (US-041) ; compilée en debug seulement, elle aussi. `WOUZZ_DEV_IGNORE_FFMPEG=1` (debug seulement aussi) fait ignorer le `ffmpeg` du PATH, pour tester le téléchargement de l'outil d'export ; celui que Wouzz a téléchargé reste utilisé.
- En production : sans objet (aucun secret ; les accès réseau de « Services externes » se font sans clé).

## Hébergement et mise en ligne

- Dépôt distant : GitHub, public, licence MIT : https://github.com/jdelauney/wouzz
- Hébergeur : aucun ; mise en ligne = construire l'installeur et l'installer.
- Signature : faite par `npm run installeur` (`bundle.windows` de `src-tauri/tauri.conf.json`), avec le certificat `CN=IA-PULSE` du magasin Windows de la session (`Cert:\CurrentUser\My`), retrouvé par son empreinte, sans mot de passe ; `signtool.exe` du SDK Windows et Internet (horodatage DigiCert) sont nécessaires. Certificat valable jusqu'au 2029-11-28 : au renouvellement, changer `certificateThumbprint`. Si la signature échoue, ne pas publier l'installeur non signé à la place.
- Site en ligne : sans objet.
- Surveillance : aucune.
- Contrôle automatique avant mise en ligne (CI) : à mettre en place avec `/pulse:cicd` (facultatif ; runner Windows).

## Retour arrière

- Revenir à la version précédente : réinstaller l'installeur de la version précédente (garder chaque `setup.exe`), ou revenir au commit précédent et reconstruire.
- Revenir à l'état précédent des données : réglages dans `%APPDATA%\Wouzz\` (copie manuelle) ; les vidéos ne sont jamais modifiées par une mise à jour.
- Après un retour arrière : corriger, reconstruire, réinstaller.
- Répété le : jamais.

## Référencement

- Search Console : sans objet (pas de site).
- Balise de vérification : aucune.
- Sitemap : sans objet.
- Bing Webmaster Tools : sans objet.
- Accès aux données pour Pulse : sans objet.
- Rapports : sans objet.

## Mise en place

Le squelette s'initialise selon la documentation officielle, versions fixées ; `create-tauri-app` refuse un dossier non vide : il s'initialise dans un dossier temporaire, puis ses fichiers sont rapatriés en gardant `CLAUDE.md`, `README.md` et `.gitignore` (ce qu'ils apportent d'utile y est fusionné).

**État : faite le 2026-12-06** (squelette lancé avec `npm run tauri dev`, fenêtre ouverte ; contrôles et tests ✅).

1. ✅ Prérequis présents sur ce PC : Rust 1.100 MSVC, Visual Studio Build Tools (C++), Node.js 26, CMake 4.5 (pour `whisper-rs` ; si un CMake plus ancien passe avant lui dans le PATH, comme celui de Strawberry Perl, donner son chemin dans la variable `CMAKE`), WebView2 (Windows 11).
2. ✅ Squelette : `create-tauri-app` (modèle `react-ts`, npm, identifiant `ch.wouzz.app`, Tauri 2) créé dans un dossier temporaire puis rapatrié ; renommé `wouzz` / `wouzz_lib`, produit « Wouzz », cible d'installeur `nsis` ; démo « greet » retirée.
3. ✅ Tailwind 4.3.5 (`@tailwindcss/vite`) ; shadcn/ui 4.24.1 initialisé (`-t vite -b radix -p nova`), alias `@/shared/ui`, `@/shared/lib`, `@/shared/hooks` ; composant `button` ajouté. `shadcn` échoue à installer ses dépendances lui-même (erreur npm `EALLOWSCRIPTS`) : installer d'abord la dépendance avec `npm install --save-exact <paquet>@<version>`, puis relancer `npx shadcn@4.24.1 add <composant>`.
4. ✅ Thème : `src/styles/theme.css` (nuances, rôles, variables shadcn/Tailwind) ; polices IBM Plex Sans et Mono embarquées par `@fontsource`.
5. ✅ Qualité et tests : Biome 2.6.10 (hors Markdown), Vitest 5.1.2, Testing Library, jsdom ; scripts `check`, `format` et `test` ; premier test `src/app/app.test.tsx`.
6. ✅ `.gitignore` complété : `node_modules/`, `dist/`, `src-tauri/target/`, `src-tauri/gen/`.
7. À venir : les crates natives (`windows`, `windows-capture`, `wasapi`, `whisper-rs`) s'ajoutent avec la première tâche qui en a besoin, version fixée.
