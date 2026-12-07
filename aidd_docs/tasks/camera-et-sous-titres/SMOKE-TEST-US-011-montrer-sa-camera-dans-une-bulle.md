# Fiche de test – US-011 – Montrer sa caméra dans une bulle

> À faire par vous, dans l'application, comme un futur utilisateur. Durée : environ 25 minutes.
> L'assistant a déjà lancé les contrôles automatiques (règles du code et types : 0 erreur · toute la suite de tests : verte) : vous n'avez aucune commande à taper.

- **Ce que cette US apporte** : la case « Bulle caméra » du menu de l'icône montre votre webcam, en miroir, dans un médaillon rond que la vidéo montre aussi ; vous le déplacez à la souris et le redimensionnez à la molette ; il garde sa place d'un lancement à l'autre ; sans webcam utilisable, une petite fenêtre (absente de la vidéo) dit quoi faire.
- **Date** : 2026-12-07
- **Documents** : [la spec](SPEC-US-011-montrer-sa-camera-dans-une-bulle.md) · [le plan](PLAN-SPEC-US-011-montrer-sa-camera-dans-une-bulle.md) · [le rapport de relecture](revues/PLAN-SPEC-US-011-montrer-sa-camera-dans-une-bulle/US-2026-12-07.md)

## Avant de commencer

- **Ouvrir l'application** : l'assistant l'a lancée pour vous (`npm run tauri dev`). Attendez l'icône Wouzz près de l'horloge.
- **Si l'application n'est pas ouverte** : dans un terminal du dossier du projet, tapez `npm run tauri dev` puis **Entrée** (aucun autre cargo en cours). Pour l'arrêter : **Ctrl + C** dans ce terminal.
- **Compte à utiliser** : aucun
- **Ce qu'il vous faut** : une webcam ; le Bloc-notes ; l'application Windows « Caméra » ; si possible un second écran, idéalement à une autre échelle (par exemple 100 % et 150 %).

## Les étapes

### Étape 1 – Aucune demande d'accès, bulle en miroir (critère 1) — à faire en premier

1. Clic droit sur l'icône Wouzz, cochez **Bulle caméra**.
2. Levez la main droite.

**Vous devez voir** : **aucune demande « utiliser la caméra »** ; un médaillon rond en bas à droite de l'écran (fond sombre un instant, puis votre visage) ; votre main droite du côté droit, comme dans une glace ; le voyant de la webcam allumé. Si une demande d'accès s'affiche, dites-le : c'est le choix de réglage de WebView2 noté dans le plan.

- [ ] C'est bien ce que je vois

### Étape 2 – Glisser et molette, sans voler le clavier (critère 2)

1. Ouvrez le Bloc-notes et tapez quelques mots.
2. Glissez la bulle en bas à gauche. Posez le curseur dessus et tournez la molette vers le haut, puis vers le bas, jusqu'aux extrêmes ; finissez vers 300 px.
3. Retapez quelques mots.

**Vous devez voir** : la bulle suit la souris ; elle grandit vers le haut, rétrécit vers le bas, et s'arrête vers 400 px et 120 px ; vos touches vont toujours au Bloc-notes.

- [ ] C'est bien ce que je vois

### Étape 3 – La bulle dans la vidéo (critère 1)

1. Bulle en bas à gauche, enregistrez une minute, puis ouvrez la vidéo dans `Vidéos\Wouzz\`.

**Vous devez voir** : la bulle dans la vidéo, en bas à gauche, à la même taille, en miroir, bien ronde.

- [ ] C'est bien ce que je vois

### Étape 4 – Gardée d'un lancement à l'autre (critère 2)

1. Quittez Wouzz par le menu de l'icône **juste après** un dernier cran de molette.
2. Relancez Wouzz, ouvrez le menu, puis cochez **Bulle caméra**.

**Vous devez voir** : au relancement, la case est décochée et le voyant éteint ; une fois cochée, la bulle revient en bas à gauche, à la taille du dernier cran.

- [ ] C'est bien ce que je vois

### Étape 5 – Deux écrans (si possible)

1. Glissez la bulle sur l'autre écran, puis revenez.
2. Laissez-la sur le second écran, quittez Wouzz, débranchez cet écran, relancez et cochez la case.

**Vous devez voir** : sur un écran d'une autre échelle, la bulle reste ronde et entière ; écran débranché, elle revient en bas à droite de l'écran restant.

- [ ] C'est bien ce que je vois

### Étape 6 – Effets coupés puis rétablis

1. Bulle active, choisissez **Couper les effets**, puis **Activer les effets**.
2. Effets coupés, cochez **Bulle caméra**, puis rétablissez les effets.

**Vous devez voir** : effets coupés, la bulle disparaît et le voyant s'éteint ; rétablis, elle revient à sa place ; dans le second cas, la case se coche mais la bulle n'apparaît qu'au retour des effets.

- [ ] C'est bien ce que je vois

### Étape 7 – Messages (critère 3)

1. Webcam débranchée (ou désactivée), cochez la case.
2. Application « Caméra » ouverte, cochez la case.
3. Paramètres > Confidentialité et sécurité > Caméra : coupez l'accès des applications de bureau, cochez la case, puis cliquez **Ouvrir les paramètres de la caméra**.
4. Pendant l'un de ces essais, enregistrez quelques secondes.
5. Bulle affichée, débranchez la webcam.

**Vous devez voir** : « Aucune caméra trouvée » ; un message disant que la caméra est utilisée par une autre application ; un message qui explique comment autoriser la caméra, et le bouton ouvre la bonne page de Windows ; à chaque fois aucune bulle et la case décochée ; aucun message dans la vidéo ; webcam débranchée en cours : la bulle se ferme avec « Aucune caméra trouvée ». Remettez ensuite les réglages de Windows comme avant.

- [ ] C'est bien ce que je vois

### Étape 8 – La webcam s'éteint

1. Décochez **Bulle caméra**. Recochez, puis choisissez **Quitter**.

**Vous devez voir** : à chaque fois, le voyant de la webcam s'éteint (quelques secondes au plus).

- [ ] C'est bien ce que je vois

## Si quelque chose ne va pas

- Notez le numéro de l'étape et ce que vous voyez à la place ; une capture d'écran aide beaucoup.
- Répondez « Non, il y a un problème » à la question de l'assistant, en citant l'étape : il s'occupe de la correction et vous redonne la fiche à refaire.
