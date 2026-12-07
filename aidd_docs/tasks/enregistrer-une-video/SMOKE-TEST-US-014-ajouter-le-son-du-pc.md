# Fiche de test – US-014 – Ajouter le son du PC

> À faire par vous, dans l'application, comme un futur utilisateur. Durée : environ 25 minutes (dont 10 minutes d'enregistrement long, facultatif).
> L'assistant a déjà lancé les contrôles automatiques (règles du code et types : 0 erreur · toute la suite de tests : verte) : vous n'avez aucune commande à taper.

- **Ce que cette US apporte** : la case « Son du PC » du menu de l'icône ajoute à la vidéo le son qui sort du PC (vidéo, alerte, application), mélangé à votre voix et baissé quand vous parlez ; une icône de haut-parleur dans la barre d'enregistrement le signale ; « Enregistrer sans voix » le garde ; sans sortie son, une notification le dit.
- **Date** : 2026-12-07
- **Documents** : [la spec](SPEC-US-014-ajouter-le-son-du-pc.md) · [le plan](PLAN-SPEC-US-014-ajouter-le-son-du-pc.md) · [le rapport de relecture](revues/PLAN-SPEC-US-014-ajouter-le-son-du-pc/US-2026-12-07.md)

## Avant de commencer

- **Ouvrir l'application** : l'assistant l'a lancée pour vous (`npm run tauri dev`). Attendez l'icône Wouzz près de l'horloge (au besoin dans « ^ »).
- **Si l'application n'est pas ouverte** : dans un terminal du dossier du projet, tapez `npm run tauri dev` puis **Entrée** (aucun autre cargo en cours). Pour l'arrêter : **Ctrl + C** dans ce terminal.
- **Compte à utiliser** : aucun
- **Ce qu'il vous faut** : un micro, **un casque** (de préférence), une vidéo avec de la parole ou de la musique dans le navigateur, un son d'alerte (Outlook ou tout bip). Les vidéos s'écoutent dans `Vidéos\Wouzz\` avec le lecteur de Windows.

## Les étapes

### Étape 1 – Case décochée par défaut (critère 2)

1. Clic droit sur l'icône de Wouzz.
2. Démarrez un enregistrement, dites « Test un, deux, trois » pendant que la vidéo du navigateur joue, puis arrêtez.

**Vous devez voir** : « Son du PC » est présent et décoché ; pas d'icône de haut-parleur dans la barre ; dans la vidéo, seulement votre voix.

- [ ] C'est bien ce que je vois

### Étape 2 – Case cochée, avec la voix (critère 1)

1. Cochez « Son du PC ».
2. Enregistrez en commentant pendant que la vidéo joue, et faites retentir l'alerte. Arrêtez et écoutez la vidéo.

**Vous devez voir** : l'icône de haut-parleur dans la barre ; dans la vidéo, votre voix et le son du PC ; le son du PC baisse quand vous parlez et votre voix reste claire ; pas de grésillement quand les deux sont forts. Dites si la frappe au clavier fait aussi baisser le son du PC, et si le réglage vous convient (son du PC à moitié quand vous parlez).

- [ ] C'est bien ce que je vois

### Étape 3 – Rien ne joue pendant 2 minutes (critère 3)

1. « Son du PC » coché, rien ne joue. Enregistrez 2 minutes en parlant, puis arrêtez.

**Vous devez voir** : la vidéo s'ouvre ; votre voix s'entend du début à la fin, sans coupure ni décalage.

- [ ] C'est bien ce que je vois

### Étape 4 – Enregistrer sans voix

1. Débranchez ou désactivez le micro. « Son du PC » coché, démarrez et choisissez « Enregistrer sans voix ».
2. Faites retentir l'alerte, puis arrêtez.

**Vous devez voir** : l'icône de haut-parleur dans la barre ; la vidéo fait entendre l'alerte, sans voix ; aucune notification « Micro débranché ».

- [ ] C'est bien ce que je vois

### Étape 5 – Micro qui ne s'ouvre pas, case cochée

1. Choisissez un micro dans les réglages, puis débranchez-le. « Son du PC » coché, démarrez l'enregistrement normalement (avec la voix). Jouez un son, puis arrêtez.

**Vous devez voir** : la notification « Enregistrement sans voix » ; l'icône de haut-parleur ; la vidéo garde le son du PC.

- [ ] C'est bien ce que je vois

### Étape 6 – Aucune sortie son

1. Dans les paramètres son de Windows, désactivez tous les périphériques de sortie. « Son du PC » coché, démarrez un enregistrement en parlant.
2. Arrêtez, puis réactivez la sortie son.

**Vous devez voir** : une notification « Son du PC indisponible » ; l'enregistrement continue ; pas d'icône de haut-parleur ; la vidéo contient votre voix.

- [ ] C'est bien ce que je vois

### Étape 7 – Casque débranché pendant l'enregistrement

1. Casque branché, « Son du PC » coché, enregistrez. Débranchez le casque en cours, jouez un son, puis arrêtez.

**Vous devez voir** : l'enregistrement ne plante pas ; la vidéo reste lisible et la voix intacte ; le son du PC peut s'arrêter au débranchement (notez ce que vous entendez).

- [ ] C'est bien ce que je vois

### Étape 8 – Case changée pendant un enregistrement, puis relancement

1. « Son du PC » décoché, démarrez un enregistrement. Pendant celui-ci, cochez « Son du PC » dans le menu de l'icône, jouez un son, puis arrêtez.
2. Rouvrez le menu de l'icône.
3. Quittez Wouzz par le menu, puis relancez-le.

**Vous devez voir** : pendant l'enregistrement, le libellé « Son du PC (au prochain enregistrement) », pas d'icône de haut-parleur, le son joué absent de la vidéo ; après l'arrêt, le libellé redevient « Son du PC » et la case reste cochée ; au relancement, la case est décochée.

- [ ] C'est bien ce que je vois

### Étape 9 – Synchronisation longue (facultatif, 10 minutes)

1. « Son du PC » coché, enregistrez 10 minutes pendant qu'une vidéo joue.

**Vous devez voir** : à la 10e minute, le son reste calé sur l'image (une bouche qui parle, un clap).

- [ ] C'est bien ce que je vois

### Étape 10 – Haut-parleurs (à noter)

1. Haut-parleurs allumés (sans casque), micro ouvert, « Son du PC » coché, enregistrez en laissant jouer une vidéo.

**Vous devez voir** : un écho est possible (le micro reprend les haut-parleurs : le son du PC entendu deux fois). Ce n'est pas un défaut ; un casque l'évite. Dites si cet écho vous gêne.

- [ ] C'est bien ce que je vois

## Si quelque chose ne va pas

- Notez le numéro de l'étape et ce que vous voyez à la place ; une capture d'écran aide beaucoup.
- Répondez « Non, il y a un problème » à la question de l'assistant, en citant l'étape : il s'occupe de la correction et vous redonne la fiche à refaire.
