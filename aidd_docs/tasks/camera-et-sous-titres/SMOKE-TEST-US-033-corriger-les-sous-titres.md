# Fiche de test – US-033 – Corriger les sous-titres avant de les incruster

> À faire par vous, dans l'application, comme un futur utilisateur. Durée : environ 25 minutes.
> L'assistant a déjà lancé les contrôles automatiques (règles du code et types : 0 erreur · toute la suite de tests : verte, dont l'écriture du `.srt` avec les heures inchangées, la phrase vidée retirée et les numéros refaits, la limite de deux lignes de 42 caractères, le `.srt` verrouillé laissé intact, « Remplacer partout » (sans résultat, trop long), la transcription de départ gardée une seule fois et qui suit le renommage, une transcription d'une autre vidéo ignorée, l'avertissement de fermeture et ses trois boutons, « Écouter » qui règle l'instant du lecteur) : vous n'avez aucune commande à taper.

- **Ce que cette US apporte** : « Corriger les sous-titres », dans la fenêtre de fin, ouvre un éditeur : une ligne par phrase, un lecteur de la vidéo en haut, « Écouter » pour réentendre une phrase, « Remplacer partout » pour un mot mal transcrit, « Revenir au texte d'origine », « Enregistrer ». Le `.srt` et la version sous-titrée reprennent les corrections.
- **Date** : 2026-12-09
- **Documents** : [la spec](SPEC-US-033-corriger-les-sous-titres.md) · [le plan](PLAN-SPEC-US-033-corriger-les-sous-titres.md) · [le rapport de relecture](revues/PLAN-SPEC-US-033-corriger-les-sous-titres/US-2026-12-09.md)

## Avant de commencer

- **Ouvrir l'application** : **l'installeur généré** (obligatoire pour l'étape 2 : la règle de sécurité du lecteur ne s'applique pas en `tauri dev`). Attendez l'icône Wouzz près de l'horloge.
- **Compte à utiliser** : aucun
- **Ce qu'il vous faut** : un micro ; le Bloc-notes ; un lecteur vidéo.
- **Préparer la vidéo** : faites un enregistrement d'environ 2 minutes, sous-titres activés. Dites trois fois, à des moments différents, « tableau croisé dynamique » (la transcription écrira peut-être « dinamique » : sinon, choisissez un autre mot répété), et dites « euh voilà » vers 1 min 10. Attendez « Sous-titres créés » dans la fenêtre de fin.

## Les étapes

### Étape 1 – Ouvrir l'éditeur et corriger une phrase (critère 1)

1. Dans la fenêtre de fin, cliquez **Corriger les sous-titres**.
2. Corrigez un mot dans une phrase, cliquez **Enregistrer**.
3. Ouvrez le `.srt` de la vidéo (`Vidéos\Wouzz\`) dans le Bloc-notes.
4. Dans la fenêtre de fin, cliquez **Créer une version sous-titrée**, puis ouvrez la vidéo produite.

**Vous devez voir** : 1. une fenêtre à part : le lecteur en haut, une ligne par phrase (heure et texte modifiable) ; 2. « Corrections enregistrées. » ; 3. la correction, les mêmes heures qu'avant ; 4. le mot corrigé incrusté dans l'image (le retard de 2 à 3 s des sous-titres incrustés est connu et en cours d'analyse : ne notez que le texte).

### Étape 2 – Réécouter une phrase (critère 1)

1. Cliquez **Écouter** sur une phrase vers 01:00, puis sur une autre.

**Vous devez voir** : le lecteur saute à chaque phrase et la lit, avec le son, sans message d'erreur. (Si un message dit que la vidéo ne peut pas être lue, notez-le : la règle de sécurité du lecteur bloque peut-être la lecture.)

### Étape 3 – Remplacer un mot partout (critère 1)

1. Dans **Chercher**, tapez le mot répété ; dans **Remplacer par**, sa bonne orthographe ; cliquez **Remplacer partout**.
2. Cherchez `zzz`, cliquez **Remplacer partout**.
3. Remplacez un mot court par un texte d'environ 90 caractères.
4. Cliquez **Enregistrer**.

**Vous devez voir** : 1. les phrases corrigées et « N phrases corrigées » ; 2. « Aucune phrase ne contient « zzz ». » ; 3. la phrase signalée et laissée telle quelle ; 4. l'enregistrement réussit.

### Étape 4 – Vider une phrase (critère 2)

1. Effacez tout le texte de « euh voilà », cliquez **Enregistrer**.
2. Ouvrez le `.srt` dans le Bloc-notes, puis recréez la version sous-titrée.

**Vous devez voir** : la phrase disparaît de l'éditeur, du `.srt` (numéros sans trou, heures des autres phrases inchangées) et de la vidéo.

### Étape 5 – Revenir au texte d'origine

1. Cliquez **Revenir au texte d'origine**, puis **Annuler**.
2. Recommencez et confirmez.
3. Fermez avec **Ne pas enregistrer**.

**Vous devez voir** : 1. rien ne change ; 2. la transcription de départ revient (avec « euh voilà » et le mot mal écrit) ; 3. le `.srt` garde vos corrections.

### Étape 6 – Fermer sans enregistrer (critère 3)

1. Modifiez une phrase, puis essayez tour à tour **Fermer**, Échap, la croix et Alt + F4 ; à chaque fois, cliquez **Annuler**.
2. Fermez encore, cliquez **Enregistrer** dans la boîte.
3. Tapez trois lignes dans une phrase (Entrée entre les lignes), cliquez **Enregistrer**.

**Vous devez voir** : 1. chaque fois « Vos corrections ne sont pas enregistrées. » avec **Enregistrer**, **Ne pas enregistrer**, **Annuler** ; l'éditeur reste ouvert ; 2. l'éditeur se ferme, le `.srt` contient la correction ; 3. un message sous la phrase, rien n'est perdu.

### Étape 7 – `.srt` en lecture seule (critère 3)

1. Éditeur ouvert, modifiez une phrase. Dans l'Explorateur, clic droit sur le `.srt` > Propriétés > cochez **Lecture seule**.
2. Cliquez **Enregistrer**.
3. Décochez **Lecture seule**, cliquez **Enregistrer**.

**Vous devez voir** : 2. un message dit que les sous-titres n'ont pas pu être enregistrés, votre correction reste dans l'éditeur, le `.srt` est intact ; 3. l'enregistrement réussit.

### Étape 8 – Vidéo renommée

1. Fermez l'éditeur. Renommez la vidéo dans la fenêtre de fin (« TCD – épisode 1 »).
2. Rouvrez l'éditeur, cliquez **Écouter**, puis **Revenir au texte d'origine** et confirmez.

**Vous devez voir** : la vidéo se lit et la transcription de départ revient.

### Étape 9 – Toutes les phrases vidées

1. Videz toutes les phrases, enregistrez, fermez, puis rouvrez l'éditeur.

**Vous devez voir** : l'éditeur s'ouvre sans phrase, et **Revenir au texte d'origine** remet la transcription. Enregistrez-la pour retrouver vos sous-titres.

### Étape 10 – L'éditeur n'est jamais dans la vidéo

1. Lancez un enregistrement court, l'éditeur ouvert à l'écran.

**Vous devez voir** : l'éditeur absent de la vidéo.

## Fiche du cambrioleur (audit de sécurité de fin de série)

Rapport : [audit du 2026-12-09](../../securite/2026-12-09-US-008-a-US-033.md).

| # | Test | Résultat attendu |
|---|---|---|
| 1 | Affichage des touches avec « Afficher aussi la frappe », enregistrer ; taper un mot de passe fictif dans le champ mot de passe d'une page de connexion du navigateur ; molette en maintenant le raccourci d'annotation (Ctrl + Maj + D), puis Échap avec des traits à l'écran. | Aucun caractère du mot de passe dans le MP4 ; la molette change la forme sans s'afficher ni faire défiler ; Échap efface ; hors de Wouzz les touches arrivent normalement. |
| 2 | Pendant un enregistrement, ouvrir le panneau de l'icône, les Réglages, « Choisir un dossier », la fenêtre du modèle de sous-titres ; après l'arrêt, ouvrir l'éditeur des sous-titres avec la bulle caméra visible et enregistrer à nouveau. | Aucune fenêtre de contrôle ni boîte Windows dans le MP4 ; seuls la bulle et les effets. |
| 3 | Wouzz fermé, renommer `%LOCALAPPDATA%\Wouzz\models` en `models.garde` (ne pas l'effacer). Lancer le téléchargement du modèle, couper le Wi-Fi vers 30 % ; recommencer et laisser finir (Moniteur de ressources, onglet Réseau). Puis, Wouzz fermé, supprimer le nouveau dossier `models` et renommer `models.garde` en `models`. | Coupure : message « interrompu », ni `.bin` ni `.bin.part` ; fin : un seul `ggml-small-q5_1.bin` de 190 085 487 octets, hôtes Hugging Face / CDN en HTTPS seulement. |

## Gestes à vérifier après l'audit

1. **Bulle caméra** (garde de navigation ajoutée) : allumez la bulle caméra. **Vous devez voir** : l'image de la webcam, comme avant.
2. **Transcriptions de départ effacées** : corrigez et enregistrez les sous-titres d'une vidéo de test, fermez Wouzz, supprimez cette vidéo et son `.srt`, relancez Wouzz. **Vous devez voir** : dans `%LOCALAPPDATA%\Wouzz\captions-origin\` et `captions-origin-videos\`, plus aucun fichier pour cette vidéo.
3. **Remplacement trop long** : dans l'éditeur, essayez de taper plus de 84 caractères dans « Chercher ». **Vous devez voir** : la saisie s'arrête à 84 caractères.
4. **Désinstallation** : à la toute fin des tests, désinstallez Wouzz (Paramètres > Applications). **Notez** ce qui reste dans `%APPDATA%\Wouzz` et `%LOCALAPPDATA%\Wouzz` (le modèle compris) : à décider ensuite.

## Choix faits par Pulse, à confirmer

- « Écouter » est un bouton par phrase : cliquer le texte sert à le corriger.
- « Remplacer partout » respecte les majuscules et remplace le texte exact, même à l'intérieur d'un mot plus long.
- La transcription de départ est rangée dans `%LOCALAPPDATA%\Wouzz\captions-origin\`, pas à côté de la vidéo ; elle n'est jamais nettoyée quand la vidéo est supprimée.
- Un seul éditeur à la fois ; le bouton n'apparaît qu'une fois les sous-titres créés.
- Réécrire le `.srt` abandonne les blocs illisibles et l'écrit en UTF-8.
- Quitter Wouzz depuis l'icône avec des corrections non enregistrées ne prévient pas.
- Décidé par vous (Q1) : une vidéo ouverte dans l'éditeur reste lisible par les fenêtres de Wouzz jusqu'à leur fermeture (Tauri ne sait pas la retirer).

## Résultat

- [ ] Tout est conforme
- [ ] Problème constaté (décrivez l'étape et ce que vous avez vu) :
