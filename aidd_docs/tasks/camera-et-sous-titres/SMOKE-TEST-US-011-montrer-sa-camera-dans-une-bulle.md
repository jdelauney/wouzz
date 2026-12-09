# Fiche de test – US-011 – Montrer sa caméra dans une bulle

> À faire par vous, dans l'application, comme un futur utilisateur. Durée : environ 25 minutes.
> L'assistant a déjà lancé les contrôles automatiques (règles du code et types : 0 erreur · toute la suite de tests : verte) : vous n'avez aucune commande à taper.

- **Ce que cette US apporte** : l'interrupteur « Bulle caméra » du panneau de l'icône (ou Ctrl + Maj + C) montre votre webcam, en miroir, dans un médaillon rond que la vidéo montre aussi ; vous le déplacez à la souris et le redimensionnez à la molette ; il garde sa place d'un lancement à l'autre ; la caméra se choisit dans Réglages > Bulle caméra (caméras virtuelles comprises) ; si elle est indisponible, la bulle prend la caméra par défaut ; sans webcam utilisable, une petite fenêtre (absente de la vidéo) dit quoi faire.
- **Date** : 2026-12-09 (mise à jour pour l'installeur du 2026-12-09, 12:41 : T73, T74, T77 et corrections du test groupé)
- **Documents** : [la spec](SPEC-US-011-montrer-sa-camera-dans-une-bulle.md) · [le plan](PLAN-SPEC-US-011-montrer-sa-camera-dans-une-bulle.md) · [le rapport de relecture](revues/PLAN-SPEC-US-011-montrer-sa-camera-dans-une-bulle/US-2026-12-07.md)

## Avant de commencer

- **Ouvrir l'application** : Wouzz installé depuis l'installeur du 2026-12-09 (12:41). Attendez l'icône Wouzz près de l'horloge.
- **Au lancement, les effets sont coupés** : allumez-les depuis le panneau de l'icône (clic sur l'icône, interrupteur « Effets »).
- **Ce qu'il vous faut** : une webcam ; NVIDIA Broadcast (ou une autre caméra virtuelle) ; le Bloc-notes ; l'application Windows « Caméra » ; si possible un second écran, idéalement à une autre échelle (100 % et 150 %).

## Les étapes

### Étape 1 – Aucune demande d'accès, bulle ronde en miroir (critère 1) — à faire en premier

1. Pressez **Ctrl + Maj + C** (ou allumez **Bulle caméra** dans le panneau de l'icône).
2. Levez la main droite.

**Vous devez voir** : **aucune demande « utiliser la caméra »** ; un médaillon **rond, sans coins de vidéo qui dépassent**, en bas à droite de l'écran ; votre main droite du côté droit, comme dans une glace ; le voyant de la webcam allumé ; « Ctrl + Maj + C » n'apparaît pas dans le bandeau des touches.

- [ ] C'est bien ce que je vois

### Étape 2 – Choisir la caméra, caméra virtuelle comprise (ajout du test groupé)

1. Ouvrez **Réglages > Bulle caméra** et dépliez la liste « Caméra ».
2. Choisissez **NVIDIA Broadcast** (NVIDIA Broadcast lancé).
3. Revenez à votre webcam habituelle.

**Vous devez voir** : NVIDIA Broadcast est dans la liste, avec votre webcam ; la bulle montre l'image de Broadcast (fond flouté ou remplacé), puis celle de la webcam.

- [ ] C'est bien ce que je vois

### Étape 3 – Glisser et molette, sans voler le clavier (critère 2)

1. Ouvrez le Bloc-notes et tapez quelques mots.
2. Glissez la bulle en bas à gauche. Posez le curseur dessus et tournez la molette vers le haut, puis vers le bas, jusqu'aux extrêmes ; finissez vers 300 px.
3. Retapez quelques mots.

**Vous devez voir** : la bulle suit la souris ; elle grandit vers le haut, rétrécit vers le bas, et s'arrête vers 400 px et 120 px ; vos touches vont toujours au Bloc-notes.

- [ ] C'est bien ce que je vois

### Étape 4 – La bulle dans la vidéo (critère 1)

1. Bulle en bas à gauche, enregistrez une minute, puis ouvrez la vidéo dans `Vidéos\Wouzz\`.

**Vous devez voir** : la bulle dans la vidéo, en bas à gauche, à la même taille, en miroir, bien ronde.

- [ ] C'est bien ce que je vois

### Étape 5 – Gardée d'un lancement à l'autre (critère 2)

1. Quittez Wouzz depuis l'icône **juste après** un dernier cran de molette.
2. Relancez Wouzz, allumez les effets, puis pressez **Ctrl + Maj + C**.

**Vous devez voir** : au relancement, la bulle est éteinte et le voyant aussi ; une fois allumée, la bulle revient en bas à gauche, à la taille du dernier cran.

- [ ] C'est bien ce que je vois

### Étape 6 – Deux écrans (si possible)

1. Glissez la bulle sur l'autre écran, puis revenez.
2. Laissez-la sur le second écran, quittez Wouzz, débranchez cet écran, relancez et allumez la bulle.

**Vous devez voir** : sur un écran d'une autre échelle, la bulle reste ronde et entière ; écran débranché, elle revient en bas à droite de l'écran restant.

- [ ] C'est bien ce que je vois

### Étape 7 – Effets coupés puis rétablis

1. Bulle active, coupez **Effets** dans le panneau, puis rallumez-les.
2. Effets coupés, pressez **Ctrl + Maj + C**, puis rallumez les effets.

**Vous devez voir** : effets coupés, la bulle disparaît et le voyant s'éteint ; rétablis, elle revient à sa place ; Ctrl + Maj + C ne fait rien tant que les effets sont coupés.

- [ ] C'est bien ce que je vois

### Étape 8 – Caméra choisie indisponible, puis messages (critère 3)

1. Choisissez NVIDIA Broadcast dans les Réglages, quittez NVIDIA Broadcast, puis allumez la bulle.
2. Webcam débranchée (ou désactivée) et aucune autre caméra, allumez la bulle.
3. Application « Caméra » ouverte sur votre seule webcam, allumez la bulle.
4. Paramètres > Confidentialité et sécurité > Caméra : coupez l'accès des applications de bureau, allumez la bulle, puis cliquez **Ouvrir les paramètres de la caméra**.
5. Pendant l'un de ces essais, enregistrez quelques secondes.
6. Bulle affichée, débranchez la webcam.

**Vous devez voir** : (1) la bulle s'ouvre avec la caméra par défaut et une notification « Caméra indisponible » le dit ; (2) « Aucune caméra trouvée » ; (3) un message disant que la caméra est utilisée par une autre application ; (4) un message qui explique comment autoriser la caméra, et le bouton ouvre la bonne page de Windows ; de (2) à (4), aucune bulle et l'interrupteur éteint ; aucun message dans la vidéo ; webcam débranchée en cours : la bulle se ferme avec « Aucune caméra trouvée ». Remettez ensuite les réglages de Windows comme avant.

- [ ] C'est bien ce que je vois

### Étape 9 – La webcam s'éteint

1. Pressez **Ctrl + Maj + C** pour éteindre la bulle. Rallumez-la, puis quittez Wouzz depuis l'icône.

**Vous devez voir** : à chaque fois, le voyant de la webcam s'éteint (quelques secondes au plus).

- [ ] C'est bien ce que je vois

## Si quelque chose ne va pas

- Notez le numéro de l'étape et ce que vous voyez à la place ; une capture d'écran aide beaucoup.
- Répondez « Non, il y a un problème » à la question de l'assistant, en citant l'étape : il s'occupe de la correction et vous redonne la fiche à refaire.
