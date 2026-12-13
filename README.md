# Wouzz

Wouzz enregistre vos tutoriels sous Windows 11 et guide l'œil du spectateur : curseur entouré, clics et touches visibles, zoom, annotations, caméra et sous-titres. Un seul outil, prêt en un clic, à la place d'OBS et de ses plugins.

![Version 0.1.1](https://img.shields.io/badge/version-0.1.1-b85df1)
![Windows 11](https://img.shields.io/badge/Windows-11-0078d4)
![Rust et Tauri 2](https://img.shields.io/badge/Rust-Tauri%202-e8a127)
![100 % local](https://img.shields.io/badge/donn%C3%A9es-100%20%25%20local-3eab5e)
[![Licence MIT](https://img.shields.io/badge/licence-MIT-3b82f6)](LICENSE)

## 📋 Table des matières

- [Fonctionnalités](#fonctionnalités)
- [Installation](#installation)
- [Utilisation](#utilisation)
- [Confidentialité](#confidentialité)
- [Contribution](#contribution)
- [Licence](#licence)

<a id="fonctionnalités"></a>

## ✨ Fonctionnalités

**Guider l'œil**

- Anneau autour du curseur, effet à chaque clic (gauche ou droit) et projecteur qui assombrit le reste de l'écran.
- Affichage des touches et des raccourcis pressés, masqué dans les champs de mot de passe.
- Zoom en direct de 1,5 à 4 fois, qui suit la souris.
- Annotations dessinées à l'écran : tracé libre, ligne, flèche, rectangle (coins droits ou arrondis), ellipse.

**Enregistrer**

- Vidéo MP4 en 1080p à 30 images par seconde, effets incrustés, avec votre micro et le son du PC.
- Pause et reprise pendant l'enregistrement.
- Bulle caméra ronde, carrée ou rectangulaire, à placer dans un coin ou en plein écran.
- Prompteur qui fait défiler votre texte sans jamais apparaître dans la vidéo.

**Sous-titrer**

- Transcription en français calculée sur votre PC, enregistrée en fichier `.srt`.
- Correction du texte dans Wouzz, puis création d'une seconde vidéo avec les sous-titres incrustés.

**Adapter**

- Réglages de chaque effet, préréglages à votre nom et raccourcis personnalisables.

<a id="installation"></a>

## 🚀 Installation

### Utilisateur

| Système | Prise en charge |
|---|---|
| Windows 11 (64 bits) | Oui |
| Windows 10, macOS, Linux | Non |

1. Téléchargez `Wouzz_0.1.1_x64-setup.exe` depuis la [page des versions](https://github.com/jdelauney/wouzz/releases). Le dépôt est privé : il faut y avoir été invité.
2. Lancez l'installeur. Windows SmartScreen affiche un avertissement, car le certificat est auto-signé (`CN=IA-PULSE`) : cliquez sur « Informations complémentaires », puis sur « Exécuter quand même ».
3. Au premier lancement, choisissez le préréglage « Tutoriel », vérifiez votre micro, puis cliquez sur « Terminer ». L'icône de Wouzz apparaît près de l'horloge.

### Développeur

Prérequis, sous Windows 11 :

- [Rust](https://rustup.rs) 1.99 (chaîne MSVC) et les Visual Studio Build Tools (C++) ;
- [Node.js](https://nodejs.org) 22.22.2 ou plus, 24.15 ou plus, ou 26 ;
- CMake et LLVM, pour compiler la transcription (`whisper-rs`). La variable `LIBCLANG_PATH` pointe vers le dossier `bin` de LLVM.

```bash
git clone https://github.com/jdelauney/wouzz.git
cd wouzz
npm install
npm run tauri dev
```

La première compilation prend plusieurs minutes. Pour produire un installeur sans le certificat du projet :

```bash
npm run tauri build -- --no-sign
```

L'installeur se trouve ensuite dans `src-tauri/target/release/bundle/nsis/`. La pile, l'organisation du code et la signature sont décrites dans [docs/technical.md](docs/technical.md).

<a id="utilisation"></a>

## 💻 Utilisation

### 1. Enregistrer

Cliquez sur l'icône près de l'horloge : le panneau réunit les effets, le micro et le bouton « Enregistrer ».

<img src="docs/images/panneau.png" alt="Panneau de Wouzz : préréglage Tutoriel, interrupteurs des effets, bouton Enregistrer, choix du micro" width="300">

1. Activez « Effets ». Wouzz démarre toujours avec les effets coupés, sauf juste après l'accueil du premier lancement.
2. Cliquez sur « Enregistrer » ou appuyez sur <kbd>Ctrl</kbd> + <kbd>Maj</kbd> + <kbd>R</kbd>. La capture de l'écran commence après le décompte 3, 2, 1.
3. Le même raccourci arrête l'enregistrement.

### 2. Montrer un détail

Ces raccourcis fonctionnent dans toutes les applications, quand « Effets » est activé. Ils se changent dans Réglages > Raccourcis.

| Action | Raccourci d'origine |
|---|---|
| Allumer ou éteindre le projecteur | <kbd>Ctrl</kbd> + <kbd>Maj</kbd> + <kbd>S</kbd> |
| Zoomer ou revenir à la normale ; <kbd>Ctrl</kbd> + <kbd>Maj</kbd> + molette règle le grossissement | <kbd>Ctrl</kbd> + <kbd>Maj</kbd> + <kbd>G</kbd> |
| Annoter à la souris en gardant les touches enfoncées ; la molette change la forme | <kbd>Ctrl</kbd> + <kbd>Maj</kbd> + <kbd>D</kbd> |
| Effacer les annotations | <kbd>Échap</kbd> |
| Afficher ou cacher la bulle caméra | <kbd>Ctrl</kbd> + <kbd>Maj</kbd> + <kbd>C</kbd> |
| Placer la bulle dans un coin | <kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>7</kbd>, <kbd>9</kbd>, <kbd>1</kbd> ou <kbd>3</kbd> du pavé numérique |
| Mettre la bulle en plein écran | <kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>0</kbd> du pavé numérique |

Le prompteur s'ouvre depuis le panneau. <kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>5</kbd> du pavé numérique lance ou met en pause la lecture, même quand les effets sont coupés.

*Exemple : pour montrer un petit bouton, appuyez sur <kbd>Ctrl</kbd> + <kbd>Maj</kbd> + <kbd>G</kbd>, entourez-le avec <kbd>Ctrl</kbd> + <kbd>Maj</kbd> + <kbd>D</kbd>, puis effacez avec <kbd>Échap</kbd>.*

### 3. Retrouver et sous-titrer la vidéo

À l'arrêt, une fenêtre permet de renommer la vidéo, de l'ouvrir ou de l'afficher dans son dossier (`Vidéos\Wouzz` à l'origine).

<img src="docs/images/fin-enregistrement.png" alt="Fenêtre de fin : nom de la vidéo, durée, sous-titres créés, boutons Ouvrir et Créer une version sous-titrée" width="480">

Si « Sous-titres » est activé dans le panneau, le fichier `.srt` est créé à côté de la vidéo. « Corriger les sous-titres » ouvre le texte, et « Créer une version sous-titrée » produit une seconde vidéo, sans toucher à l'originale.

### 4. Régler les effets

Couleurs, tailles, durées, style des sous-titres et prompteur se règlent dans la fenêtre « Réglages ». Enregistrez l'ensemble comme préréglage pour le retrouver d'un clic dans le panneau.

<img src="docs/images/reglages.png" alt="Fenêtre Réglages, rubrique Anneau : couleur, taille, épaisseur et opacité" width="720">

<a id="confidentialité"></a>

## 🔒 Confidentialité

Wouzz fonctionne entièrement sur votre PC : aucun compte, aucun serveur, aucune donnée envoyée.

- **Seul accès à Internet** : le téléchargement unique du modèle de sous-titres (environ 190 Mo, depuis Hugging Face), proposé à la première activation des sous-titres et jamais lancé sans votre accord.
- **Mots de passe** : les champs de mot de passe reconnus ne sont jamais affichés. Coupez « Afficher la frappe » avant d'en saisir un dans un terminal, un bureau à distance ou une machine virtuelle, où Wouzz ne peut pas les reconnaître.
- **Fenêtres de Wouzz** : le panneau, les réglages et le prompteur n'apparaissent jamais dans les vidéos. Seuls les effets et la bulle caméra y figurent.
- **Désinstallation** : vos réglages (`%APPDATA%\Wouzz`) et le modèle (`%LOCALAPPDATA%\Wouzz\models`) peuvent rester sur le PC ; supprimez ces dossiers pour tout effacer. Vos vidéos ne sont jamais supprimées.

<a id="contribution"></a>

## 🤝 Contribution

Les contributions sont les bienvenues. Le dépôt est privé pour l'instant : elles sont ouvertes aux personnes invitées.

1. Ouvrez une [issue](https://github.com/jdelauney/wouzz/issues) pour décrire le problème ou l'idée avant de coder. Le périmètre du projet est dans [docs/prd.md](docs/prd.md).
2. Créez une branche et limitez-la à un seul sujet.
3. Employez les mots du [glossaire](aidd_docs/memory/glossary.md), dans le code comme dans les textes, et utilisez uniquement des données fictives.
4. Faites passer les contrôles et les tests :

   ```bash
   cargo fmt --manifest-path src-tauri/Cargo.toml --check
   cargo clippy --manifest-path src-tauri/Cargo.toml -- -D warnings
   npm run check
   cargo test --manifest-path src-tauri/Cargo.toml
   npm run test
   ```

5. Ouvrez une pull request qui explique ce qui change et comment vous l'avez vérifié.

Pour comprendre le projet : [les choix techniques](docs/technical.md), [les user stories](docs/user-stories.md) et [le carnet de route](docs/guide/index.md). Wouzz est construit avec la méthode Pulse (PulseIA).

<a id="licence"></a>

## 📄 Licence

[MIT](LICENSE) © 2026 jdelauney

Wouzz s'inspire de [Mouzz Pro](https://mouzz.dev/fr), application macOS d'un autre éditeur, avec laquelle il n'a aucun lien.
