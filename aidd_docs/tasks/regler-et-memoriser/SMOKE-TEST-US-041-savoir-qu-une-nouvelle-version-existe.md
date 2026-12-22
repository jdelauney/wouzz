# Fiche de test – US-041 – Savoir qu'une nouvelle version existe

> À faire par vous, dans l'application. Durée : environ 5 minutes.
> Contrôles déjà lancés : règles du code et types sans erreur · tests Rust réussis · tests de l'interface : 533 sur 534 (un test instable de la rubrique « Raccourcis », que cette US ne modifie pas).

- **Ce que cette US apporte** : Wouzz annonce une nouvelle version, avec un lien vers sa page. Il ne télécharge et n'installe rien.
- **Date** : 2026-12-22
- **Documents** : [la spec](SPEC-US-041-savoir-qu-une-nouvelle-version-existe.md) · [le plan](PLAN-SPEC-US-041-savoir-qu-une-nouvelle-version-existe.md) · [le rapport de relecture](revues/PLAN-SPEC-US-041-savoir-qu-une-nouvelle-version-existe/US-2026-12-22.md)

## Avant de commencer

- **L'application** : l'assistant l'a lancée pour vous. Elle se fait passer pour la version 0.1.0, afin que la 0.2.0 publiée soit annoncée.
- **Si elle n'est pas ouverte, ou pour la relancer** (étape 3) : dans un terminal PowerShell, collez cette ligne.

```powershell
Set-Location "E:\IA-PULSE\tools\wouzz\.claude\worktrees\us-041-savoir-qu-une-nouvelle-version-existe"; $env:CARGO_TARGET_DIR="E:/tmp/wouzz-us041"; $env:CMAKE="C:/Program Files/CMake/bin/cmake.exe"; $env:CARGO_BUILD_JOBS="3"; $env:WOUZZ_DEV_INSTALLED_VERSION="0.1.0"; npm run tauri dev
```

- **Ce qu'il vous faut** : pouvoir couper Internet une minute.

## Les étapes

### Étape 1 – L'annonce et son lien

1. Cliquez sur l'icône **Wouzz**, près de l'horloge (parfois cachée sous la flèche **^**).
2. Cliquez sur **Version 0.2.0 disponible**, juste au-dessus de **Prompteur**.

**Vous devez voir** : votre navigateur s'ouvre sur la page de la version 0.2.0. Aucun téléchargement ne démarre.

- [ ] C'est bien ce que je vois

### Étape 2 – Sans connexion, à la demande

1. Dans le panneau, cliquez sur **Réglages**, puis sur **À propos**, en bas de la liste.
2. Coupez Internet (câble réseau, ou **Wi-Fi** depuis l'icône réseau près de l'horloge).
3. Cliquez sur **Vérifier les mises à jour**.

**Vous devez voir** : « Vérification… », puis « Impossible de vérifier les mises à jour. Vérifiez votre connexion, puis réessayez. » L'annonce disparaît : c'est prévu.

- [ ] C'est bien ce que je vois

### Étape 3 – Sans connexion, au lancement

1. Internet toujours coupé, ouvrez le panneau et cliquez sur **Quitter**.
2. Relancez Wouzz avec la ligne donnée dans « Avant de commencer ».
3. Cliquez sur l'icône **Wouzz**.

**Vous devez voir** : le panneau habituel, sans annonce ni message d'erreur.

4. Rétablissez Internet, puis cliquez sur **Réglages**, **À propos**, **Vérifier les mises à jour**.

**Vous devez voir** : « Version 0.2.0 disponible ».

- [ ] C'est bien ce que je vois

### Étape 4 – Couper la vérification au lancement

1. Dans **À propos**, coupez **Vérifier les mises à jour au lancement**.
2. Quittez Wouzz, relancez-le avec la même ligne, puis ouvrez le panneau.

**Vous devez voir** : aucune annonce. Dans **À propos**, l'interrupteur est resté coupé.

3. Rallumez l'interrupteur, puis quittez Wouzz.

- [ ] C'est bien ce que je vois

## Déjà vu en marche par l'assistant

- « Wouzz est à jour » quand la version installée est la 0.2.0.
- Les treize rubriques des Réglages se voient sans défilement (écran 1920 × 1080, à 100 %).
- Les interrupteurs de « Bulle caméra » et « Prompteur » sont restés alignés.

## Si quelque chose ne va pas

- Notez le numéro de l'étape et ce que vous voyez à la place ; une capture d'écran aide, mais les fenêtres de Wouzz n'y apparaissent pas : prenez plutôt une photo.
- Répondez à l'assistant en citant l'étape : il corrige et vous redonne la fiche.
