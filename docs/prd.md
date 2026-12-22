# PRD – Wouzz

> Document de besoin produit (Product Requirements Document). Produit par `/pulse:nouveau` le 2026-12-06 à partir de `docs/brief.md`.

## 1. Vision

Sous Windows, enregistrer un tutoriel soigné demande aujourd'hui d'assembler OBS et des plugins. mouzz-windows réunit dans un seul outil, prêt en un clic, tout ce qui guide l'œil du spectateur : curseur mis en évidence, clics, touches, zoom, annotations, caméra et sous-titres, avec l'enregistrement de la vidéo.

## 2. Problème à résoudre

**Mouzz n'existe pas sous Windows, alors on bricole avec OBS et des plugins.** Plusieurs outils à installer, à configurer et à faire tenir ensemble, avant chaque tutoriel.

## 3. Utilisateurs

| Profil | Besoin principal | Fréquence d'usage | Aisance numérique |
|---|---|---|---|
| Vous (créateur, premier utilisateur) | Enregistrer vos tutoriels en un clic | À chaque tutoriel | Développeur |
| Créateurs de tutoriels et formateurs sous Windows 11 (plus tard) | Un outil unique, sans configuration | Hebdomadaire | Variable |

## 4. Objectifs mesurables

| Objectif | Comment on le mesure | Cible |
|---|---|---|
| Remplacer OBS + plugins | Tutoriels enregistrés sans ouvrir OBS | 100 % de vos tutoriels |
| Prêt en un clic | Temps entre l'installation et le premier enregistrement | moins de 2 minutes |
| Prêt à chaque fois | Clics entre « je veux enregistrer » et « ça enregistre » | 1 clic ou 1 raccourci |

## 5. Périmètre (MoSCoW)

| Priorité | Signification | Fonctionnalités | Origine |
|---|---|---|---|
| **Indispensable** (Must) | Sans ça, l'outil ne sert à rien. Constitue la **première version**. | Anneau autour du curseur (US-001) · effets de clic (US-002) · affichage des touches (US-003) · enregistrement de l'écran en MP4 avec effets incrustés (US-004) · voix du micro (US-005) · fin d'enregistrement (US-006) · premier lancement avec préréglage « Tutoriel » (US-007) | Pulse, accepté |
| **Essentiel** (Should) | Vraie valeur ajoutée, juste après la première version. | Projecteur (US-008) · zoom en direct (US-009) · annotations (US-010) · bulle caméra (US-011) · sous-titres FR + export .srt (US-012) · sous-titres incrustés (US-013) · son du PC (US-014) · pause (US-015) · réglages de chaque effet (US-016) · préréglages perso (US-017) · raccourcis perso (US-018) | Pulse, accepté |
| **Essentiel** (Should) | Idée du 2026-12-07, à découper en US. | Panneau de l'icône à la place du menu natif : préréglage actif en tête, interrupteur général, un interrupteur par effet, bouton d'enregistrement, choix du micro (voir « Notes de conception ») | vous |
| **Essentiel** (Should) | Idées du 2026-12-07, ajoutées à la série. | Formes d'annotation : libre, ligne, flèche, rectangle (arrondi ou non), cercle/ellipse (US-030) · bulle caméra ronde ou carrée/rectangulaire, avec ombre (US-031) · bulle placée d'un raccourci dans un coin (Ctrl + Maj + 1 à 4) ou en plein écran (Ctrl + Maj + 0 ; Ctrl + Alt écarté : c'est AltGr sur un clavier français) (US-032) · corriger les sous-titres dans Wouzz avant de les incruster (US-033) · icône de Wouzz (`src-tauri/icons/wouzz-source.png`, plan de US-018) | vous |
| **Essentiel** (Should) | Idées du 2026-12-11, réalisées en série (`/pulse:spirc`). | Style des sous-titres incrustés dans les Réglages : police, taille, couleur du texte, couleur et opacité du fond (US-034) · pastille de la couleur des annotations dans la barre d'enregistrement, avec la liste des couleurs pour la changer (US-035) · prompteur : un texte qui défile devant le créateur, jamais dans la vidéo, avec la lecture et les préférences du projet « prompter » (US-036) | vous |
| **Essentiel** (Should) | Idée du 2026-12-18, à découper en US (US-037, complète US-011, US-031 et US-032). | Cadre de la bulle caméra : contour réglable (épaisseur, couleur, ou aucun) · arrondi des coins réglable · format portrait (3:4 ou 4:5) en plus du rond, du carré et du rectangle 16:9 · bulle plus grande (au-delà de 400 px, jusqu'à environ un tiers de l'écran), taille aussi réglable par une jauge dans les Réglages, et bulle collable au bord de l'écran, sans marge | vous |
| **Essentiel** (Should) | Idée du 2026-12-22 (US-039, US-040). | Exporter la vidéo en MP4 optimisé selon un profil d'export fourni, « YouTube », « Léger », « Archive », « Formation en ligne » ou « Réseaux sociaux » (US-039) · enregistrer ses propres profils d'export, et profil « Taille maximale » avec une limite de poids (US-040). Décidé le 2026-12-22 : `ffmpeg` en version GPL avec `libx264`, lancé comme programme séparé, recherché d'abord sur le PC et réutilisé s'il est déjà installé et propose `libx264`, sinon téléchargé une seule fois au premier export, avec l'accord du créateur et une empreinte vérifiée – deuxième exception au « 100 % local » ; `ffmpeg` avait été écarté en US-013 | vous |
| **Essentiel** (Should) | Idée du 2026-12-22 (US-041). | Annoncer dans le panneau et les Réglages qu'une nouvelle version est publiée, avec un lien vers sa page de téléchargement, sans rien installer (comme Nexora) ; vérification à chaque lancement, désactivable – accès en lecture à GitHub, sans donnée du créateur, exception de plus au « 100 % local » | vous |
| **Optionnel** (Could) | La cerise sur le gâteau, si le temps le permet. | Loupe (US-019) · mode Focus (US-020) · traînée du curseur (US-021) · sons de clic (US-022) · secouer pour localiser (US-023) · qualité 720p/4K et 60 i/s (US-024) · zoom auto au clic (US-025) · sous-titres en direct (US-026) | Pulse, accepté |
| **En attente** (Won't, cette fois) | Bonne idée, mais pas maintenant. | Site web de présentation · vente · Windows 10 · app en anglais · sous-titres multilingues · transcription par un service en ligne · couper l'affichage de la frappe quand un terminal, un bureau à distance ou une machine virtuelle est au premier plan (leurs invites de mot de passe ne sont pas reconnues) · alertes pendant l'enregistrement (micro débranché) dans la barre d'enregistrement plutôt qu'en notification Windows, visible dans la vidéo · flou d'arrière-plan de la bulle caméra (spec de US-016) · prévenir quand un raccourci personnalisé en Ctrl + Alt bloque un caractère tapé avec AltGr (US-032) · revenir au préréglage actif quand il est « (modifié) », pour annuler ses changements (US-017) · styles d'apparition des sous-titres repris du prompteur (projet « prompter ») : karaoké (une couleur balaie le mot au fil de la parole), mot par mot (déjà dit, en cours, à venir en trois couleurs), fondu d'une réplique à l'autre, surligneur du mot ou de la ligne (US-034, US-036) · déclarer les commandes du cœur dans `build.rs` (AppManifest) pour un refus par défaut de Tauri, fenêtre par fenêtre (audit du 2026-12-11) · enregistrer la voix et le son du PC avec un débit plus élevé que 96 kbit/s, l'export ne pouvant pas rattraper cette perte (accepté le 2026-12-22, US à créer ; US-005, US-039) · télécharger et installer la nouvelle version depuis Wouzz (module de mise à jour de Tauri : clé de signature à garder, fichier à publier à chaque version ; US-041) | vous |

### Définition de la première version

La première version est la plus petite **réellement utilisable** par de vrais utilisateurs. Elle contient toutes les fonctionnalités **Indispensables**, et elles seules.

> La première version est prête quand : sur un PC Windows 11 neuf, vous installez l'outil, choisissez « Tutoriel », lancez un enregistrement d'un clic, et obtenez un MP4 où l'on voit l'anneau du curseur, les clics, les touches pressées, et où l'on entend votre voix.

### Notes de conception (brainstorming du 2026-12-07, d'après l'interface de Mouzz)

À reprendre dans la spec de chaque US concernée.

- **Panneau de l'icône** (idée nouvelle, à découper en US) : fenêtre WebView préchargée et cachée, ancrée au-dessus de l'icône comme les panneaux volume et Wi-Fi de Windows 11, fermée quand elle perd le focus, exclue de la capture. Elle remplace le menu natif d'US-001 à US-004. Coût : une bibliothèque de positionnement probable (`tauri-plugin-positioner`, à accepter). Le menu natif reste fiable, accessible au clavier et gratuit. Bonus : retenir l'écran où se trouvait le curseur à l'ouverture du panneau règle la question Q1 d'US-004.
- **US-016 – réglages de chaque effet** :
  - une barre latérale avec une rubrique par effet, plutôt qu'une longue page qui défile ;
  - un aperçu en direct sur le curseur du créateur pendant le réglage (le calque applique les valeurs à mesure) ;
  - une palette fixe de pastilles de couleur (environ 10 × 2) plutôt qu'un sélecteur libre, chaque pastille gardant un contraste suffisant (liseré sombre de l'anneau) ;
  - la valeur affichée à droite de chaque curseur de réglage (« 42 px », « 60 % »), en IBM Plex Mono ;
  - une ligne d'état discrète en bas de la fenêtre (« Wouzz est actif ») ;
  - des textes d'aide lisibles (texte secondaire de l'identité, 6,9:1), des réglages aux unités claires, aucune fonction grisée ni « bientôt ».
- **US-017 – préréglages perso** : le préréglage actif est visible en premier, dans le panneau de l'icône comme dans les réglages. C'est ce qui distingue Wouzz de Mouzz.
- **US-018 – raccourcis perso** : une page Raccourcis faite de capsules « Enregistrer un raccourci », chacune avec un bouton pour l'effacer, et une alerte quand le raccourci est déjà pris (Windows ou un autre raccourci de Wouzz).

## 6. Contraintes

- **Données personnelles** : vos vidéos contiennent votre écran, votre voix et votre visage. Tout reste sur le PC : aucune donnée du créateur n'est envoyée, transcription comprise ; les accès réseau, en lecture seulement, sont listés dans `docs/technical.md` (« Services externes »). L'affichage des touches ne doit jamais révéler un mot de passe.
- **Budget mensuel pour les services** : non précisé : le coût de chaque option se montre au choix des outils (a priori aucun service en ligne).
- **Délai** : aucune échéance.
- **Appareils** : PC sous Windows 11, un ou plusieurs écrans.
- **Être trouvé** : non : pas de site web pour l'instant, rien dans Google.
- **Confidentialité des vidéos** : les fenêtres de contrôle de Wouzz (icône et son menu, barre d'enregistrement, réglages, accueil, fin d'enregistrement) n'apparaissent jamais dans les vidéos ; les effets, eux, y apparaissent.
- **Matériel** : la transcription doit tourner assez vite sur un PC sans carte graphique dédiée.
- **Autres** : app nommée **Wouzz** ; app et sous-titres en français ; code dans un dépôt GitHub public, sous licence MIT (décidé le 2026-12-13) ; « Wouzz » reste proche de « Mouzz », marque d'un autre éditeur (à vérifier avant toute diffusion).

## 7. Hors périmètre

- Montage vidéo après enregistrement (couper, coller, ajouter des effets après coup).
- Diffusion en direct (streaming).
- Comptes, synchronisation, stockage en ligne.
- macOS, Linux, Windows 10.

## 8. Risques

Les hypothèses à vérifier et les questions ouvertes sont dans `docs/brief.md`.

| Risque | Impact | Piste |
|---|---|---|
| Capture et encodage vidéo trop lents (images perdues) | Vidéos saccadées, outil inutilisable | Choisir une technologie qui encode avec la carte graphique ; mesurer dès US-004 |
| Les effets n'apparaissent pas dans la vidéo, ou apparaissent deux fois | Vidéo fausse | Décider tôt comment les effets entrent dans la capture (US-004) |
| Transcription locale trop lente ou trop lourde | Sous-titres inutilisables | Modèle de transcription de petite taille ; mesurer avant US-012 |
| Écoute globale du clavier vue comme suspecte (antivirus) | Outil bloqué | Signature du programme d'installation avant toute diffusion |
| Mot de passe visible dans l'affichage des touches | Fuite d'un secret dans une vidéo publiée | Masquage dans les champs de mot de passe (US-003) |
| Nom et apparence trop proches de Mouzz | Litige de marque si diffusion | Nom et identité propres avant toute diffusion |
