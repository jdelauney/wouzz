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
| **Optionnel** (Could) | La cerise sur le gâteau, si le temps le permet. | Loupe (US-019) · mode Focus (US-020) · traînée du curseur (US-021) · sons de clic (US-022) · secouer pour localiser (US-023) · qualité 720p/4K et 60 i/s (US-024) · zoom auto au clic (US-025) · sous-titres en direct (US-026) | Pulse, accepté |
| **En attente** (Won't, cette fois) | Bonne idée, mais pas maintenant. | Site web de présentation · licence et vente · Windows 10 · app en anglais · sous-titres multilingues · transcription par un service en ligne · ouverture du code (open source) · alertes pendant l'enregistrement (micro débranché) dans la barre d'enregistrement plutôt qu'en notification Windows, visible dans la vidéo | vous |

### Définition de la première version

La première version est la plus petite **réellement utilisable** par de vrais utilisateurs. Elle contient toutes les fonctionnalités **Indispensables**, et elles seules.

> La première version est prête quand : sur un PC Windows 11 neuf, vous installez l'outil, choisissez « Tutoriel », lancez un enregistrement d'un clic, et obtenez un MP4 où l'on voit l'anneau du curseur, les clics, les touches pressées, et où l'on entend votre voix.

## 6. Contraintes

- **Données personnelles** : vos vidéos contiennent votre écran, votre voix et votre visage. Tout reste sur le PC : aucun envoi réseau, transcription comprise. L'affichage des touches ne doit jamais révéler un mot de passe.
- **Budget mensuel pour les services** : non précisé : le coût de chaque option se montre au choix des outils (a priori aucun service en ligne).
- **Délai** : aucune échéance.
- **Appareils** : PC sous Windows 11, un ou plusieurs écrans.
- **Être trouvé** : non : pas de site web pour l'instant, rien dans Google.
- **Confidentialité des vidéos** : les fenêtres de contrôle de Wouzz (icône et son menu, barre d'enregistrement, réglages, accueil, fin d'enregistrement) n'apparaissent jamais dans les vidéos ; les effets, eux, y apparaissent.
- **Matériel** : la transcription doit tourner assez vite sur un PC sans carte graphique dédiée.
- **Autres** : app nommée **Wouzz** ; app et sous-titres en français ; code dans un dépôt GitHub privé ; « Wouzz » reste proche de « Mouzz », marque d'un autre éditeur (à vérifier avant toute diffusion).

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
