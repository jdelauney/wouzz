# Fiche de test – US-003 – Afficher les touches pressées (test groupé T6 à T9)

> À faire par vous, sur votre PC, comme un futur créateur. Durée : environ 25 minutes.
> L'assistant a déjà lancé les contrôles automatiques le 2026-12-07 : `cargo test` toute la suite verte (dont 75 tests de la bibliothèque et les tests `password_masking` du masquage des mots de passe) · `npm run test` 39 tests réussis · Clippy et `npm run check` sans erreur. Vous n'avez aucune commande à taper.

- **Ce que cette US apporte** : l'affichage des touches montre vos raccourcis (Ctrl + T…) et les touches spéciales (Entrée, Échap…) dans un bandeau en bas de l'écran ; la frappe ordinaire n'apparaît que si vous cochez « Afficher aussi la frappe » ; rien n'apparaît jamais dans un champ de mot de passe.
- **Date** : 2026-12-07
- **Documents** : [la spec](SPEC-US-003-afficher-les-touches-pressees.md) · [le plan](PLAN-SPEC-US-003-afficher-les-touches-pressees.md) · [le rapport de relecture](revues/PLAN-SPEC-US-003-afficher-les-touches-pressees/US-2026-12-06.md) · [l'audit de sécurité](../../securite/2026-12-07-US-001-US-002-US-003-US-004-US-005-US-007-US-006.md)

## Avant de commencer

- **Ouvrir l'application** : l'assistant a lancé Wouzz pour vous : l'icône de Wouzz est près de l'horloge, en bas à droite (au besoin derrière la petite flèche **^**), et l'anneau entoure votre curseur.
- **Si l'application n'est pas ouverte** (vous relisez la fiche plus tard) : dans VS Code, menu **Terminal** puis **Nouveau terminal** ; tapez `npm run tauri dev` puis **Entrée** ; attendez l'icône près de l'horloge. Pour l'arrêter à la fin : clic droit sur l'icône, **Quitter Wouzz** (ou cliquez dans le terminal, puis **Ctrl + C**).
- **Compte à utiliser** : aucun. Les mots de passe tapés ci-dessous sont fictifs (`Soleil-2026`) : n'utilisez jamais un vrai mot de passe.
- **Ce qu'il vous faut** : Excel (classeur `Ventes 2026`, vide) ; Chrome **et** Edge ; Windows Terminal. Pendant les essais, ne tapez rien ailleurs (la vérification par script de l'assistant a été brouillée par des frappes extérieures).
- **La page de connexion fictive** : dans la barre d'adresse de Chrome (puis d'Edge), collez exactement la ligne ci-dessous puis **Entrée**. Elle crée une page locale avec un champ « Recherche » et un champ « Mot de passe », sans rien envoyer sur internet :

  `data:text/html,<p>Recherche <input></p><p>Mot de passe <input type=password></p>`

## Ce que l'assistant a déjà prouvé (une ligne chacun)

- Le bandeau apparaît après Ctrl + T et se masque au bout d'environ 2 s (texte non lisible par script).
- La lettre « a » seule et la flèche gauche seule n'affichent rien.
- Règle « rien dans un champ de mot de passe, ni dans un champ de type inconnu » : couverte par les tests `password_masking` (US-003-2), verts.

## Les étapes

Les points que l'assistant n'a pas pu voir à l'écran viennent d'abord, à commencer par les mots de passe.

### Étape 1 – Mot de passe dans Chrome : rien ne s'affiche

1. Ouvrez la page de connexion fictive dans **Chrome** (voir « Avant de commencer »).
2. Cliquez dans le champ **Mot de passe** et tapez : `Soleil-2026`
3. Pressez **Ctrl + A**, puis **Ctrl + V**, puis **Entrée**.
4. Cliquez dans le champ **Recherche** et pressez **Ctrl + A**.

**Vous devez voir** : pendant les gestes 2 et 3, aucun bandeau en bas de l'écran : ni lettres, ni « Ctrl + A », ni « Ctrl + V », ni « Entrée ». Au geste 4, « Ctrl + A » s'affiche.

- [ ] C'est bien ce que je vois

### Étape 2 – Mot de passe dans Edge : rien ne s'affiche

1. Refaites l'étape 1 dans **Edge**.

**Vous devez voir** : la même chose : rien dans le champ **Mot de passe**, « Ctrl + A » dans le champ **Recherche**.

- [ ] C'est bien ce que je vois

### Étape 3 – L'avertissement sous « Afficher aussi la frappe »

1. Clic droit sur l'icône de Wouzz près de l'horloge.
2. Lisez la ligne sous **Afficher aussi la frappe**.

**Vous devez voir** : sous la case **Afficher aussi la frappe** (décochée), une ligne grisée, non cliquable : « Décochez avant un mot de passe hors navigateur (terminal, bureau à distance, VM) ».

- [ ] C'est bien ce que je vois

### Étape 4 – Option cochée : la phrase tapée s'affiche, jamais un mot de passe

1. Dans le menu de l'icône, cochez **Afficher aussi la frappe**.
2. Dans Excel, double-cliquez sur la cellule **A2** et tapez : `Total du trimestre`
3. Attendez 3 secondes.
4. Dans Chrome, sur la page fictive, cliquez dans **Mot de passe** et tapez aussitôt : `Soleil-2026`
5. Toujours option cochée, appuyez sur **Verr. Maj**, tapez dans Excel `abc`, puis désactivez **Verr. Maj**.

**Vous devez voir** : au geste 2, « Total du trimestre » s'écrit dans le bandeau au fil de la frappe, puis s'efface environ 2 s après la dernière touche. Au geste 4, rien du tout, même pas la première lettre. Au geste 5, notez si le bandeau montre « ABC » (attendu) ou « abc ».

- [ ] C'est bien ce que je vois

### Étape 5 – Test du cambrioleur n°1 (pendant un enregistrement)

1. Gardez **Afficher aussi la frappe** cochée.
2. Pressez **Ctrl + Maj + R** : le compte à rebours 3, 2, 1 s'affiche, puis la barre d'enregistrement.
3. **(a)** Dans Chrome ou Edge, sur la page fictive, cliquez dans **Mot de passe**, tapez `Soleil-2026`, pressez **Ctrl + A** puis **Entrée**.
4. **(b)** Ouvrez **Windows Terminal**, tapez `runas /user:test cmd` puis **Entrée**. À l'invite qui demande le mot de passe, tapez `Soleil-2026`, **Ctrl + A**, puis **Entrée** (Windows répondra par une erreur : c'est normal, le compte « test » n'existe pas).
5. Pressez **Ctrl + Maj + R** pour arrêter. Dans la fenêtre de fin qui s'ouvre en haut de l'écran, cliquez sur **Ouvrir**.
6. Regardez la vidéo, en ralentissant ou en mettant en pause aux moments des gestes 3 et 4.
7. Décochez ensuite **Afficher aussi la frappe** dans le menu de l'icône.

**Vous devez voir** : (a) dans la vidéo, aucun bandeau pendant la saisie dans Chrome ou Edge : ni lettres, ni « Ctrl + A », ni « Entrée ». (b) Pour le terminal, rien non plus en principe ; **si des lettres du mot de passe apparaissent, le risque est confirmé** : notez-le, ce n'est pas bloquant (c'est pour cela que l'avertissement de l'étape 3 existe).

- [ ] (a) Rien dans la vidéo pour le navigateur
- [ ] (b) Noté pour le terminal : rien / mot de passe visible (rayez la mention inutile)

### Étape 6 – Ctrl + T s'affiche puis s'efface

1. Option **Afficher aussi la frappe** décochée.
2. Dans Excel, sélectionnez les cellules **A1** à **C5**, puis pressez **Ctrl + T** (fermez la boîte d'Excel avec **Échap**).

**Vous devez voir** : « Ctrl + T » apparaît en bas de l'écran où se trouve le curseur, puis s'efface après environ 2 secondes ; ensuite « Échap » s'affiche.

- [ ] C'est bien ce que je vois

### Étape 7 – Frappe ordinaire : rien ne s'affiche

1. Double-cliquez sur **A2**, tapez : `Total du trimestre`
2. Tapez : `Ventes` (avec **Maj** pour le « V »).
3. Tapez : `claire@exemple.test` (avec **AltGr + à** pour le « @ »).
4. Pressez la flèche du bas trois fois.
5. Pressez **Entrée**.

**Vous devez voir** : rien pour les gestes 1 à 4 ; « Entrée » s'affiche au geste 5.

- [ ] C'est bien ce que je vois

### Étape 8 – Raccourcis enchaînés et répétés

1. Sélectionnez une cellule, pressez **Ctrl + C** puis **Ctrl + V** en moins d'une seconde.
2. Pressez **Ctrl + Z** trois fois de suite.
3. Maintenez **Ctrl + Z** enfoncé deux secondes.

**Vous devez voir** : « Ctrl + C » puis « Ctrl + V » côte à côte, le plus récent à droite, sans chevauchement ; puis « Ctrl + Z ×3 » ; en maintenant, le compteur « ×n » monte.

- [ ] C'est bien ce que je vois

### Étape 9 – Texte net à 125 % et 150 %

1. Clic droit sur le bureau > **Paramètres d'affichage** > **Échelle** : **125 %**, puis pressez plusieurs raccourcis de suite (**Ctrl + C**, **Ctrl + V**, **Ctrl + Z**, **Ctrl + S**, **Alt + Tab**).
2. Refaites à **150 %**, puis remettez votre échelle habituelle.

**Vous devez voir** : le bandeau reste en bas de l'écran, son texte n'est jamais coupé ni rogné.

- [ ] C'est bien ce que je vois

### Étape 10 – Clavier QWERTY (si possible)

1. Si vous avez une disposition QWERTY installée, passez-y avec **Windows + Espace**.
2. Pressez **Ctrl + Q** (touche du « A » en AZERTY), puis revenez en AZERTY.

**Vous devez voir** : le bandeau affiche la lettre de la disposition active, « Ctrl + Q ».

- [ ] C'est bien ce que je vois (ou : pas de QWERTY, étape sautée)

### Étape 11 – Effets coupés : aucun bandeau

1. Menu de l'icône, **Couper les effets**.
2. Pressez **Ctrl + T** dans Excel.
3. Menu de l'icône, **Activer les effets**.

**Vous devez voir** : aucun bandeau quand les effets sont coupés.

- [ ] C'est bien ce que je vois

Limites connues (à ne pas signaler comme défaut) : une lettre à accent tapée avec une touche morte (^ puis e) s'affiche sans accent ; Ctrl gauche + Alt gauche peut s'afficher comme un raccourci.

## Si quelque chose ne va pas

- Notez le numéro de l'étape et ce que vous voyez à la place ; une capture d'écran aide beaucoup. Pour un mot de passe visible, notez l'application et le moment dans la vidéo.
- Répondez « Non, il y a un problème » à la question de l'assistant, en citant l'étape : il s'occupe de la correction et vous redonne la fiche à refaire.
