# Wouzz

Wouzz enregistre vos tutoriels sous Windows 11 et guide l'œil du spectateur : curseur entouré, clics et touches visibles, zoom, annotations, caméra et sous-titres. Un seul outil, prêt en un clic, à la place d'OBS et de ses plugins.

![Version 0.2.0](https://img.shields.io/badge/version-0.2.0-b85df1)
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

### Curseur, clics et touches

- **Anneau** autour du curseur, sur tous les écrans : couleur, taille, épaisseur et opacité au choix.
- **Effets de clic** distincts pour le clic gauche et le clic droit : couleurs, taille et durée au choix.
- **Projecteur** qui assombrit tout sauf le tour du curseur : rayon et assombrissement au choix.
- **Affichage des touches** : raccourcis et touches spéciales, avec le nombre de répétitions (« Ctrl + Z ×3 »). Position, taille et durée au choix.
- **Affichage de la frappe** en option, pour montrer aussi le texte tapé.
- Rien ne s'affiche dans les champs de mot de passe reconnus.

### Zoom et annotations

- **Zoom en direct** de 1,5 à 4 fois, qui suit la souris et se règle à la molette. Le grossissement de départ est au choix.
- **Annotations** dessinées à la souris par-dessus n'importe quelle application, en six formes : tracé libre, ligne, flèche, rectangle, rectangle arrondi, cercle ou ellipse.
- Changement de forme à la molette pendant le dessin ; couleur et épaisseur au choix.
- **Effacement des annotations** au choix dans les Réglages : automatique, de 2 à 10 secondes après chaque tracé, ou jamais. <kbd>Échap</kbd> les efface toutes à tout moment.

### Enregistrement

- **Vidéo MP4** en 1080p à 30 images par seconde, effets incrustés. L'écran enregistré est celui où se trouve le curseur, et ses proportions sont gardées.
- **Décompte** 3, 2, 1 avant le départ et avant chaque reprise.
- **Pause et reprise** : rien de ce qui se passe pendant la pause n'entre dans la vidéo.
- **Barre d'enregistrement** déplaçable : durée, pause, arrêt, état du micro et du son du PC, couleur des annotations.
- **Voix** : choix du micro, jauge de niveau, et enregistrement sans voix possible si aucun micro n'est disponible.
- **Son du PC** en option, baissé automatiquement quand vous parlez.
- **Dossier des vidéos** au choix, fichiers nommés par date et heure.
- **Fenêtre de fin** pour renommer la vidéo, l'ouvrir ou l'afficher dans son dossier.
- **Protection de la vidéo** : si le disque se remplit ou si l'écran est débranché, l'enregistrement s'arrête et garde ce qui est déjà filmé. Si le micro est débranché, l'image continue.

### Bulle caméra

- Image de la webcam posée sur l'écran et dans la vidéo, en miroir, avec choix de la caméra.
- Forme ronde, carrée ou rectangulaire, avec ou sans ombre.
- Déplacement à la souris, redimensionnement à la molette, place et taille gardées d'un lancement à l'autre.
- Raccourcis pour l'afficher, la placer dans un des quatre coins ou la mettre en plein écran.

### Prompteur

- Texte qui défile devant vous sans jamais apparaître dans la vidéo, jusqu'à 20 000 caractères, gardé d'une session à l'autre.
- Mise en forme Markdown : titres, gras, italique, souligné, listes, citations et commentaires affichés mais non lus.
- Lecture ligne par ligne, mot par mot ou karaoké, en défilement fluide ou en fondu.
- Vitesse de 20 à 600 mots par minute, compte à rebours, temps écoulé et restant, reprise à la dernière position.
- Navigation par ligne ou par section, au clavier ou à la molette.
- Apparence au choix : police, taille, interligne, marges, alignement, couleurs, surligneur, calques, estompage, ligne de repère, miroir, plein écran et opacité de la fenêtre, du fond et du texte.

### Sous-titres

- **Transcription en français** calculée sur votre PC, sans connexion une fois le modèle téléchargé, enregistrée en fichier `.srt` à côté de la vidéo.
- **Éditeur** avec lecteur vidéo : correction phrase par phrase, remplacement d'un mot dans tout le texte et retour à la transcription d'origine.
- **Version sous-titrée** : une seconde vidéo avec les sous-titres incrustés, placés au-dessus de la bulle caméra si elle est en bas. L'originale est conservée.
- **Style** au choix : six polices, taille, couleur du texte, couleur et opacité du fond.

### Pilotage et réglages

- **Accueil** en deux étapes au premier lancement : préréglage « Tutoriel », puis vérification du micro.
- **Panneau** ouvert depuis l'icône près de l'horloge : préréglage, interrupteur général, un interrupteur par effet, enregistrement, son, sous-titres et micro. Il s'utilise aussi au clavier.
- **Menu de secours** au clic droit sur l'icône.
- **Préréglages** : jusqu'à 20, « Tutoriel » compris, à enregistrer, choisir, mettre à jour, renommer ou supprimer.
- **Raccourcis** utilisables dans toutes les applications et personnalisables, avec une alerte s'ils sont déjà pris.
- **Réglages appliqués aussitôt**, avec un bouton « Rétablir » pour revenir aux valeurs du préréglage.
- **Mises à jour annoncées** : le panneau et la rubrique « À propos » des Réglages signalent une nouvelle version, avec un lien vers sa page de téléchargement ; Wouzz n'installe rien de lui-même.
- **100 % local** : aucun compte, aucun serveur, et les fenêtres de contrôle de Wouzz n'apparaissent jamais dans les vidéos.

<a id="installation"></a>

## 🚀 Installation

### Utilisateur

| Système | Prise en charge |
|---|---|
| Windows 11 (64 bits) | Oui |
| Windows 10, macOS, Linux | Non |

1. Téléchargez `Wouzz_0.2.0_x64-setup.exe` depuis la [page des versions](https://github.com/jdelauney/wouzz/releases).
2. Lancez l'installeur. Windows SmartScreen affiche un avertissement, car le certificat est auto-signé (`CN=IA-PULSE`) : cliquez sur « Informations complémentaires », puis sur « Exécuter quand même ».
3. Au premier lancement, choisissez le préréglage « Tutoriel », vérifiez votre micro, puis cliquez sur « Terminer ». L'icône de Wouzz apparaît près de l'horloge.

### Développeur

Prérequis, sous Windows 11 :

- [Rust](https://rustup.rs) 1.100 (chaîne MSVC) et les Visual Studio Build Tools (C++) ;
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
npm run installeur -- --no-sign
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

Les annotations peuvent aussi s'effacer seules : dans Réglages > Annotations, « Effacer après » propose « Jamais » (choix d'origine) ou un délai de 2 à 10 secondes.

Le prompteur s'ouvre depuis le panneau. <kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>5</kbd> du pavé numérique lance ou met en pause la lecture, même quand les effets sont coupés.

*Exemple : pour montrer un petit bouton, appuyez sur <kbd>Ctrl</kbd> + <kbd>Maj</kbd> + <kbd>G</kbd>, entourez-le avec <kbd>Ctrl</kbd> + <kbd>Maj</kbd> + <kbd>D</kbd>, puis effacez avec <kbd>Échap</kbd>.*

### 3. Retrouver et sous-titrer la vidéo

À l'arrêt, une fenêtre permet de renommer la vidéo, de l'ouvrir ou de l'afficher dans son dossier (`Vidéos\Wouzz` à l'origine).

<img src="docs/images/fin-enregistrement.png" alt="Fenêtre de fin : nom de la vidéo, durée, sous-titres créés, boutons Ouvrir et Créer une version sous-titrée" width="480">

Si « Sous-titres » est activé dans le panneau, le fichier `.srt` est créé à côté de la vidéo. « Corriger les sous-titres » ouvre le texte, et « Créer une version sous-titrée » produit une seconde vidéo, sans toucher à l'originale.

« Exporter… » crée une copie de la vidéo selon un profil : YouTube, Léger, Archive, Formation en ligne, Réseaux sociaux ou Taille maximale (un poids en Mo à ne pas dépasser). « Personnaliser » permet d'enregistrer vos propres profils. L'export emploie [FFmpeg](https://ffmpeg.org) : Wouzz reprend celui du PC, ou propose de le télécharger.

### 4. Régler les effets

Couleurs, tailles, durées, style des sous-titres et prompteur se règlent dans la fenêtre « Réglages ». Enregistrez l'ensemble comme préréglage pour le retrouver d'un clic dans le panneau.

<img src="docs/images/reglages.png" alt="Fenêtre Réglages, rubrique Anneau : couleur, taille, épaisseur et opacité" width="720">

<a id="confidentialité"></a>

## 🔒 Confidentialité

Wouzz fonctionne entièrement sur votre PC : aucun compte, aucun serveur, aucune donnée envoyée.

- **Accès à Internet** : limité aux cas ci-dessous, sans envoyer aucune de vos données. Comme lors de toute connexion, le site contacté voit l'adresse IP du PC.
  - **Modèle de sous-titres** : un téléchargement unique (environ 190 Mo, depuis Hugging Face), proposé à la première activation des sous-titres et jamais lancé sans votre accord.
  - **Outil d'export (FFmpeg)** : un téléchargement unique (environ 120 Mo, depuis GitHub), seulement si le PC n'en a pas d'utilisable et jamais lancé sans votre accord.
  - **Mises à jour** : à chaque lancement, Wouzz demande à GitHub le numéro de la dernière version. Pour l'éviter, coupez « Vérifier les mises à jour au lancement » dans « Réglages », rubrique « À propos ».
- **Mots de passe** : les champs de mot de passe reconnus ne sont jamais affichés. Coupez « Afficher la frappe » avant d'en saisir un dans un terminal, un bureau à distance ou une machine virtuelle, où Wouzz ne peut pas les reconnaître.
- **Fenêtres de Wouzz** : le panneau, les réglages et le prompteur n'apparaissent jamais dans les vidéos. Seuls les effets et la bulle caméra y figurent.
- **Désinstallation** : des données peuvent rester sur le PC. Pour tout effacer, désinstallez Wouzz, puis supprimez ces dossiers :
  - `%APPDATA%\Wouzz` : réglages, préréglages, profils d'export et texte du prompteur ;
  - `%LOCALAPPDATA%\Wouzz` : modèle de sous-titres, outil d'export s'il a été téléchargé, transcriptions de départ des vidéos corrigées et emplacement de ces vidéos ;
  - `%LOCALAPPDATA%\ch.wouzz.app` : données du composant Windows (WebView2) qui affiche les fenêtres ;
  - `%TEMP%\Wouzz` : copie temporaire de la voix et fichiers de travail de l'export, normalement effacés après usage.

  Vos vidéos et leurs sous-titres, dans `Vidéos\Wouzz`, ne sont jamais supprimés.

<a id="contribution"></a>

## 🤝 Contribution

Les contributions sont les bienvenues.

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

Wouzz embarque des composants tiers, dont whisper.cpp, Tauri, React et les polices IBM Plex. Leurs licences sont dans [LICENCES-TIERCES.txt](LICENCES-TIERCES.txt), joint à l'installeur.

Wouzz s'inspire de [Mouzz Pro](https://mouzz.dev/fr), application macOS d'un autre éditeur, avec laquelle il n'a aucun lien.
