# Fiche de test – US-010 – Annoter l'écran

> À faire par vous, dans l'application, comme un futur utilisateur. Durée : environ 15 minutes.
> L'assistant a déjà lancé les contrôles automatiques (règles du code et types : 0 erreur · toute la suite de tests : verte, dont le masquage des mots de passe) : vous n'avez aucune commande à taper.

- **Ce que cette US apporte** : effets allumés, Ctrl + Maj + D maintenu, vous dessinez en rouge corail sur n'importe quel écran ; relâché, les clics passent et les traits restent ; Échap les efface ; la vidéo les montre.
- **Date** : 2026-12-07
- **Documents** : [la spec](SPEC-US-010-annoter-l-ecran.md) · [le plan](PLAN-SPEC-US-010-annoter-l-ecran.md) · [le rapport de relecture](revues/PLAN-SPEC-US-010-annoter-l-ecran/US-2026-12-07.md)

## Avant de commencer

- **Ouvrir l'application** : Wouzz installé depuis l'installeur du 2026-12-09 (12:41). Attendez l'icône Wouzz près de l'horloge.
- **Au lancement, les effets sont coupés** : allumez-les depuis l'icône avant l'étape 1.
- **Réglages > Annotations > « Effacer après »** doit valoir **Jamais** pour cette fiche (l'effacement automatique se teste avec l'US-030).
- **Compte à utiliser** : aucun
- **Ce qu'il vous faut** : un classeur Excel fictif « Ventes 2026 » (un total en F12, un titre en ligne 1) ; un site de test avec un champ de mot de passe ; si possible un second écran.

## Les étapes

### Étape 1 – Dessiner un cercle (critère 1)

1. Vérifiez que les effets sont activés (icône Wouzz près de l'horloge).
2. Dans Excel, maintenez **Ctrl + Maj + D**.
3. Sans relâcher, maintenez le bouton gauche et entourez la cellule **F12**.

**Vous devez voir** : le curseur devient un crayon ; un cercle rouge corail bordé de sombre suit la souris ; F12 n'est pas sélectionnée ; aucune onde de clic n'apparaît au début du trait ; « Ctrl + Maj + D » n'apparaît pas dans le bandeau des touches.

- [ ] C'est bien ce que je vois

### Étape 2 – Cliquer sans dessiner (critère 3)

1. Relâchez le bouton, puis **Ctrl + Maj + D**.
2. Cliquez sur la cellule **B3**.

**Vous devez voir** : le curseur redevient une flèche ; B3 est sélectionnée ; rien n'est dessiné ; le cercle reste affiché.

- [ ] C'est bien ce que je vois

### Étape 3 – Relâcher en plein trait

1. Maintenez **Ctrl + Maj + D** et commencez un trait ; relâchez **Ctrl + Maj + D** en gardant le bouton de la souris enfoncé.

**Vous devez voir** : le trait s'arrête là ; la souris redevient normale.

- [ ] C'est bien ce que je vois

### Étape 4 – Tout effacer par Échap (critère 2)

1. Tracez un second trait sous le titre (Ctrl + Maj + D maintenu, tracé, relâché).
2. Pressez **Échap**.
3. Sans aucun trait, ouvrez **Format de cellule** (**Ctrl + 1**) puis pressez **Échap**.

**Vous devez voir** : les deux traits disparaissent ensemble, Excel ne réagit pas ; ensuite, la boîte « Format de cellule » se ferme.

- [ ] C'est bien ce que je vois

### Étape 5 – Échap dans un champ de mot de passe

1. Dessinez un trait, cliquez dans le champ de mot de passe du site de test, pressez **Échap**.
2. Tapez quelques lettres fictives.

**Vous devez voir** : le trait disparaît ; le bandeau des touches n'affiche rien, ni pour Échap ni pour les lettres.

- [ ] C'est bien ce que je vois

### Étape 6 – Ctrl + Échap intact

1. Avec un trait à l'écran, pressez **Ctrl + Échap**.

**Vous devez voir** : le menu Démarrer s'ouvre ; le trait reste.

- [ ] C'est bien ce que je vois

### Étape 7 – Pendant un enregistrement (critère 1)

1. Pressez **Ctrl + Maj + R**, entourez F12, attendez 3 secondes, pressez **Échap**, puis **Ctrl + Maj + R** pour arrêter.
2. Ouvrez la vidéo (dossier Vidéos\Wouzz).

**Vous devez voir** : la vidéo montre le cercle, puis l'écran sans annotation.

- [ ] C'est bien ce que je vois

### Étape 8 – Avec le projecteur

1. Pressez **Ctrl + Maj + S**, puis dessinez un trait dans la zone assombrie.

**Vous devez voir** : le trait est net, au-dessus du voile ; l'anneau et le bandeau des touches restent au-dessus du trait.

- [ ] C'est bien ce que je vois

### Étape 9 – Effets coupés

1. Avec un cercle autour de F12, coupez les effets depuis l'icône près de l'horloge.
2. Maintenez **Ctrl + Maj + D** et tracez.
3. Réactivez les effets.

**Vous devez voir** : le cercle disparaît ; rien n'est dessiné et le clic agit dans Excel.

- [ ] C'est bien ce que je vois

### Étape 10 – Deux écrans (si possible)

1. Maintenez **Ctrl + Maj + D** et soulignez un titre sur le second écran.
2. Commencez un trait sur l'écran 1 et prolongez-le sur l'écran 2.

**Vous devez voir** : le trait apparaît sur le second écran ; le trait commencé sur l'écran 1 y reste.

- [ ] C'est bien ce que je vois

### Étape 11 – Fluidité

1. Dessinez sans arrêt pendant une minute (écran 4K ou deux écrans si possible), puis bougez la souris normalement.

**Vous devez voir** : le trait suit la souris sans saccade ni retard visible.

- [ ] C'est bien ce que je vois

### Étape 12 – Raccourci déjà pris (facultatif)

1. Quittez Wouzz. Lancez un outil qui réserve Ctrl + Maj + D, puis relancez Wouzz.

**Vous devez voir** : une notification « Raccourci indisponible » dit que Ctrl + Maj + D est pris ; Ctrl + Maj + R et Ctrl + Maj + S marchent toujours.

- [ ] C'est bien ce que je vois

## Si quelque chose ne va pas

- Notez le numéro de l'étape et ce que vous voyez à la place ; une capture d'écran aide beaucoup.
- Répondez « Non, il y a un problème » à la question de l'assistant, en citant l'étape : il s'occupe de la correction et vous redonne la fiche à refaire.
