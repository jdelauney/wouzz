# Fiche de test – US-012 – Générer les sous-titres

> À faire par vous, dans l'application, comme un futur utilisateur. Durée : environ 35 minutes.
> L'assistant a déjà lancé les contrôles automatiques (règles du code et types : 0 erreur · toute la suite de tests : verte, 281 tests Rust et 61 vitest) et une vraie transcription de 60 s de voix avec le modèle : vous n'avez aucune commande à taper.

- **Ce que cette US apporte** : l'interrupteur « Sous-titres » du panneau de l'icône fait écrire, à l'arrêt, un fichier `.srt` en français à côté de la vidéo, calculé sur le PC sans Internet ; la première fois, une petite fenêtre propose de télécharger le modèle (environ 190 Mo) ; la fenêtre de fin suit la transcription et permet de l'annuler.
- **Date** : 2026-12-07
- **Documents** : [la spec](SPEC-US-012-generer-les-sous-titres.md) · [le plan](PLAN-SPEC-US-012-generer-les-sous-titres.md) · [le rapport de relecture](revues/PLAN-SPEC-US-012-generer-les-sous-titres/US-2026-12-07.md)

## Avant de commencer

- **Ouvrir l'application** : Wouzz installé depuis l'installeur du 2026-12-09 (12:41). Attendez l'icône Wouzz près de l'horloge.
- **Depuis les US-027 à US-029**, « Sous-titres » et « Son du PC » sont des interrupteurs du **panneau** qui s'ouvre au clic sur l'icône ; le menu (clic droit) ne garde qu'Enregistrer, Réglages et Quitter.
- **Attention** : `wouzz.exe` est installé dans `%LOCALAPPDATA%\Wouzz`, à côté du dossier `models` : ne touchez qu'au fichier du modèle.
- **Compte à utiliser** : aucun
- **Ce qu'il vous faut** : un micro ; un texte français à lire (une minute) ; une vidéo qui parle (YouTube ou autre) ; l'Explorateur ouvert sur `%LOCALAPPDATA%\Wouzz\models` (tapez-le dans la barre d'adresse) ; un lecteur qui affiche les `.srt` (VLC, Films et TV).
- **Le modèle** : `ggml-small-q5_1.bin` est déjà dans ce dossier. On le **renomme**, on ne l'efface jamais.

## Les étapes

### Étape 1 – Premier allumage : téléchargement annoncé (critère 2)

1. Quittez Wouzz (clic droit sur l'icône, **Quitter**).
2. Dans le dossier des modèles, renommez `ggml-small-q5_1.bin` en `ggml-small-q5_1.bin.garde`.
3. Relancez Wouzz, cliquez sur l'icône et allumez **Sous-titres** dans le panneau.

**Vous devez voir** : une petite fenêtre qui annonce le téléchargement, **environ 190 Mo**, avec **Télécharger** et **Annuler** ; rien ne se télécharge encore. **Annuler** : l'interrupteur **Sous-titres** reste éteint.

### Étape 2 – Premier allumage hors ligne (critère 2)

1. Activez le mode Avion (**Win + A**, tuile **Mode Avion**).
2. Dans le panneau de l'icône, allumez **Sous-titres**, puis **Télécharger**.

**Vous devez voir** : un message qui dit qu'une connexion est nécessaire une seule fois ; rien n'est gardé dans le dossier ; l'interrupteur reste éteint.

### Étape 3 – Téléchargement réel (premier essai réel)

1. Désactivez le mode Avion.
2. Dans le panneau de l'icône, allumez **Sous-titres**, puis **Télécharger**.

**Vous devez voir** : l'avancement, puis la fenêtre qui se ferme ; dans le panneau, **Sous-titres** est allumé ; dans le dossier, `ggml-small-q5_1.bin` est de retour (environ 190 Mo) et aucun fichier `.part` ne reste. En cas d'échec, notez le message, puis redonnez son nom d'origine au fichier `.garde`.

### Étape 4 – Cas nominal (critère 1)

1. **Sous-titres** allumé, démarrez un enregistrement avec le micro.
2. Dites « On insère un tableau croisé dynamique. », puis lisez votre texte pendant une minute. Arrêtez.

**Vous devez voir** : sous le nom de la vidéo, **Transcription… n %** qui avance, puis **Sous-titres créés** ; dans `Vidéos\Wouzz`, un `.srt` du même nom que la vidéo. Dans le lecteur, « tableau croisé dynamique » est bien écrit et la phrase s'affiche à une demi-seconde près. **Notez la durée de la transcription** : elle doit rester sous la durée de la vidéo (l'assistant a mesuré 6 s puis 50 s pour une minute, écart non expliqué).

### Étape 5 – Renommage (critère 1)

1. Dans la fenêtre de fin, renommez la vidéo **TCD – épisode 2** (tiret long).

**Vous devez voir** : `TCD – épisode 2.mp4` et `TCD – épisode 2.srt` côte à côte.

### Étape 6 – Annuler à 30 % (critère 1)

1. Enregistrez au moins 3 minutes en parlant, arrêtez.
2. À **Transcription… 30 %**, cliquez **Annuler**.

**Vous devez voir** : **Transcription annulée** ; aucun nouveau `.srt` ; la vidéo se lit normalement.

### Étape 7 – Nouvel enregistrement pendant une transcription (critère 1)

1. Arrêtez un long enregistrement sans annuler ; pendant **Transcription…**, lancez tout de suite un nouvel enregistrement, puis arrêtez-le.

**Vous devez voir** : le nouvel enregistrement démarre normalement ; sa transcription attend son tour (**Transcription… 0 %**), puis passe à son tour.

### Étape 8 – Quitter pendant une transcription (critère 1)

1. Pendant **Transcription…**, clic droit sur l'icône, **Quitter**. Relancez Wouzz.

**Vous devez voir** : aucun `.srt` partiel à côté de la vidéo ; aucun `.pcm` dans `%TEMP%\Wouzz` après le relancement ; **Sous-titres** toujours allumé.

### Étape 9 – Enregistrer sans voix, sans son du PC (critère 3)

1. **Son du PC** éteint, **Sous-titres** allumé. Débranchez ou coupez le micro, lancez un enregistrement.
2. À l'avertissement du micro, cliquez **Enregistrer sans voix**, puis arrêtez.

**Vous devez voir** : **Aucune parole détectée** dans la fenêtre de fin ; aucun `.srt`.

### Étape 10 – Une minute de silence (critère 3)

1. Micro branché, enregistrez une minute sans parler ni taper, arrêtez.

**Vous devez voir** : **Aucune parole détectée** et aucun `.srt`. Si une phrase inventée apparaît (du type « Sous-titres réalisés par… ») avec un `.srt`, notez-la : le seuil de silence n'a jamais été mesuré sur un vrai silence.

### Étape 11 – Son du PC, et sous-titres éteints (critère 1)

1. Allumez **Son du PC** et **Sous-titres**. Faites jouer une vidéo qui parle, taisez-vous, arrêtez.
2. Éteignez **Sous-titres**, enregistrez quelques secondes en parlant, arrêtez.

**Vous devez voir** : 1. **Aucune parole détectée** (seule votre voix est transcrite, pas le son du PC) ; 2. aucune ligne **Transcription…** et aucun `.srt`.

### Étape 12 – Mode Avion une fois le modèle présent (critère 2)

1. Activez le mode Avion, allumez **Sous-titres**, enregistrez une minute en parlant, arrêtez. Désactivez le mode Avion.

**Vous devez voir** : **Transcription… n %** puis **Sous-titres créés**, et le `.srt`.

### Étape 13 – Remettre en ordre

1. Quittez Wouzz. Dans le dossier des modèles, gardez un seul `ggml-small-q5_1.bin` (environ 190 Mo) ; si l'étape 3 a échoué, redonnez son nom au fichier `.garde`.

## Choix faits par Pulse, à confirmer

- Fermer la fenêtre de fin n'annule pas la transcription : le `.srt` arrive quand même.
- La taille annoncée est « environ 190 Mo » (la spec disait 470 Mo, avant votre choix de `small-q5_1`).
- L'interrupteur **Sous-titres** reste éteint tant que le modèle n'est pas posé ; au lancement, il démarre éteint si le modèle a disparu.
- Un `.srt` déjà présent sous le même nom n'est jamais écrasé : message « n'a pas pu être écrit », l'ancien reste.
- Seuil de silence : 0,6 (valeur par défaut de whisper.cpp).

## Résultat

- [ ] Tout est conforme
- [ ] Problème constaté (décrivez l'étape et ce que vous avez vu) :
