# Fiche de test – US-028 – Couper un effet à la fois

> À faire par vous, dans l'application, comme un futur utilisateur. Durée : environ 20 minutes.
> L'assistant a déjà lancé les contrôles automatiques (règles du code et types : 0 erreur · toute la suite de tests : verte, dont « un effet est montré seulement si le général et son interrupteur sont actifs », « le général ne change jamais les interrupteurs », « départ selon le préréglage » et « Ctrl + Maj + S change l'interrupteur du projecteur ») : vous n'avez aucune commande à taper.

- **Ce que cette US apporte** : dans le panneau de l'icône, sous l'interrupteur général « Effets », un interrupteur par effet : « Anneau », « Effets de clic », « Affichage des touches » (avec « Afficher la frappe » juste dessous), « Projecteur », « Bulle caméra ». Chacun coupe ou rétablit son effet aussitôt, vidéo comprise ; le général les grise sans changer leur position ; à la relance, le préréglage décide.
- **Date** : 2026-12-07
- **Documents** : [la spec](SPEC-US-028-couper-un-effet-a-la-fois.md) · [le plan](PLAN-SPEC-US-028-couper-un-effet-a-la-fois.md) · [le rapport de relecture](revues/PLAN-SPEC-US-028-couper-un-effet-a-la-fois/US-2026-12-07.md)

## Avant de commencer

- **Ouvrir l'application** : Wouzz installé depuis l'installeur du 2026-12-09 (12:41). Attendez l'icône Wouzz près de l'horloge, puis cliquez dessus pour ouvrir le panneau.
- **Au lancement, le général « Effets » est coupé** (décision du test groupé) : allumez-le avant l'étape 1. Les interrupteurs par effet, eux, suivent toujours le préréglage.
- **Compte à utiliser** : aucun
- **Ce qu'il vous faut** : une webcam (étape 5) ; un lecteur vidéo (VLC ou Films et TV).

## Les étapes

### Étape 1 – Couper « Effets de clic » (critère 1)

1. Ouvrez le panneau.
2. Coupez **Effets de clic**, fermez le panneau, cliquez (gauche puis droit) à plusieurs endroits du bureau.
3. Appuyez sur **Ctrl + C**.

**Vous devez voir** : 1. sous **Effets** : **Anneau**, **Effets de clic**, **Affichage des touches**, **Afficher la frappe**, **Projecteur**, **Bulle caméra** ; les trois premiers actifs, **Projecteur** et **Bulle caméra** coupés ; 2. aucune onde au clic, l'anneau suit le curseur ; 3. le bandeau affiche le raccourci.

### Étape 2 – Général coupé puis rétabli (critère 2)

1. **Effets de clic** toujours coupé, coupez l'interrupteur général **Effets**.
2. Rétablissez-le.

**Vous devez voir** : 1. l'anneau disparaît ; les lignes restent à leur place, libellés grisés (gris lisible, pas presque invisible), non cliquables ; **Effets de clic** reste coupé ; 2. l'anneau et le bandeau reviennent, toujours aucune onde au clic.

### Étape 3 – « Afficher la frappe » reste toujours cliquable (sécurité)

1. Coupez **Affichage des touches**, puis le général **Effets**, et cliquez **Afficher la frappe**.

**Vous devez voir** : **Afficher la frappe** jamais grisée, son interrupteur change à chaque clic ; les autres lignes d'effets sont grisées (libellé et aide). Son avertissement dit « Coupez… ».

### Étape 4 – Projecteur et Ctrl + Maj + S

1. Panneau fermé, appuyez sur **Ctrl + Maj + S**, puis ouvrez le panneau.
2. Coupez **Projecteur** dans le panneau.
3. Coupez le général **Effets**, appuyez sur **Ctrl + Maj + S**, regardez le panneau, puis rétablissez **Effets**.

**Vous devez voir** : 1. l'écran s'assombrit sauf autour du curseur, **Projecteur** actif dans le panneau ; 2. l'écran redevient normal (en fondu) ; 3. rien ne s'assombrit, mais la ligne **Projecteur** (grisée) passe sur actif ; au rétablissement, le projecteur apparaît.

### Étape 5 – Bulle caméra

1. Webcam branchée, activez **Bulle caméra**.
2. Coupez le général **Effets**, puis rétablissez-le.
3. Désactivez la webcam (ou débranchez-la), coupez puis réactivez **Bulle caméra**.

**Vous devez voir** : 1. la ligne grisée environ 1 s, puis votre visage dans la bulle ; Wouzz ne se fige jamais ; 2. la bulle disparaît (voyant de la webcam éteint), la ligne reste active, la bulle revient ; 3. le message « caméra indisponible » de US-011, et l'interrupteur revient sur coupé.

### Étape 6 – Anneau coupé pendant un enregistrement (critère 3)

1. Cliquez **Enregistrer** dans le panneau, bougez la souris quelques secondes.
2. Rouvrez le panneau, coupez **Anneau**, bougez encore la souris, puis arrêtez.
3. Lisez la vidéo.

**Vous devez voir** : l'anneau disparaît aussitôt à l'écran, le reste inchangé ; dans la vidéo, l'anneau présent au début puis absent dès l'instant où il a été coupé ; aucun panneau dans la vidéo.

### Étape 7 – Relance (critère 4)

1. Laissez **Effets de clic** coupé, **Projecteur** et **Bulle caméra** actifs.
2. **Quitter** depuis le panneau, relancez Wouzz, ouvrez le panneau.

**Vous devez voir** : le général **Effets** coupé ; **Anneau**, **Effets de clic**, **Affichage des touches** actifs (préréglage « Tutoriel »), grisés tant que le général est coupé ; **Projecteur** et **Bulle caméra** coupés ; ni projecteur ni bulle à l'écran.

## Choix faits par Pulse, à confirmer

- Libellé « Afficher la frappe » gardé (US-027) ; le glossaire déconseille « frappe » : un libellé comme « Montrer aussi le texte tapé » serait plus clair.
- « Afficher la frappe » toujours cliquable, même effets ou touches coupés : on peut toujours la couper avant de taper un mot de passe.
- Effets coupés, Ctrl + Maj + S change l'interrupteur du projecteur sans rien montrer (US-008 disait « rien ne s'allume ») ; le projecteur apparaît au rétablissement du général.
- Pendant l'accueil, seul le général est coupé ; les interrupteurs par effet partent selon le préréglage.

## Résultat

- [ ] Tout est conforme
- [ ] Problème constaté (décrivez l'étape et ce que vous avez vu) :
