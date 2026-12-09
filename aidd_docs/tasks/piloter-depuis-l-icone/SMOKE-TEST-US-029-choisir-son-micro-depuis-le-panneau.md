# Fiche de test – US-029 – Choisir son micro depuis le panneau

> À faire par vous, dans l'application, comme un futur utilisateur. Durée : environ 25 minutes.
> L'assistant a déjà lancé les contrôles automatiques (règles du code et types : 0 erreur · toute la suite de tests : verte, dont le choix limité aux micros de la liste, les noms en double distingués, l'ancien `settings.json` lu, le micro choisi absent remplacé par le défaut avec sa notification, et « Aucun micro trouvé ») : vous n'avez aucune commande à taper.

- **Ce que cette US apporte** : dans le panneau de l'icône, une ligne « Micro » : « Micro par défaut de Windows » en tête, puis les micros branchés, avec une petite jauge. Le micro choisi enregistre la voix de la vidéo suivante et reste choisi à la relance ; s'il manque, le micro par défaut prend le relais et une notification prévient ; sans micro, « Aucun micro trouvé ».
- **Date** : 2026-12-07
- **Documents** : [la spec](SPEC-US-029-choisir-son-micro-depuis-le-panneau.md) · [le plan](PLAN-SPEC-US-029-choisir-son-micro-depuis-le-panneau.md) · [le rapport de relecture](revues/PLAN-SPEC-US-029-choisir-son-micro-depuis-le-panneau/US-2026-12-07.md)

## Avant de commencer

- **Ouvrir l'application** : Wouzz installé depuis l'installeur du 2026-12-09 (12:41). Attendez l'icône Wouzz près de l'horloge, cliquez dessus pour ouvrir le panneau.
- **Étape 1** : renommer `settings.json` remet aussi à zéro vos autres réglages (caméra choisie, raccourcis, délai d'effacement…) ; remettez `settings.garde.json` à la fin.
- **Compte à utiliser** : aucun
- **Ce qu'il vous faut** : deux micros branchés, par exemple le micro d'une webcam (ici « Micro de la webcam ») et un micro USB ou un casque (ici « Micro USB ») ; un lecteur vidéo.

## Les étapes

### Étape 1 – La ligne « Micro » (critère 1)

1. Wouzz fermé, renommez `%APPDATA%\Wouzz\settings.json` en `settings.garde.json` (pour partir d'un réglage neuf). Lancez Wouzz, terminez l'accueil, ouvrez le panneau.
2. Cliquez la liste **Micro** ; essayez aussi au clavier (Tab jusqu'à elle, flèches, Entrée, Échap).

**Vous devez voir** : 1. **Micro par défaut de Windows** choisi ; 2. la liste entière, « Micro par défaut de Windows » en tête puis vos deux micros, sans coupure en bas du panneau (sinon, notez-le : c'est le point à surveiller).

### Étape 2 – La jauge (critère 1)

1. Choisissez **Micro USB**, parlez dedans, puis tapotez le micro de la webcam.
2. Fermez le panneau.

**Vous devez voir** : 1. la jauge bouge quand vous parlez au micro USB, presque pas pour la webcam ; 2. l'indicateur « micro utilisé » de Windows (près de l'horloge) disparaît dans la seconde.

### Étape 3 – La vidéo avec le bon micro, et la relance (critère 1)

1. **Micro USB** choisi, cliquez **Enregistrer**, dites « test du micro USB » loin de la webcam, arrêtez, lisez la vidéo.
2. Quittez Wouzz depuis le panneau, relancez-le, ouvrez le panneau.

**Vous devez voir** : 1. la voix claire, prise par le micro USB ; 2. **Micro USB** toujours choisi.

### Étape 4 – Choisir pendant un enregistrement (critère 2)

1. **Micro de la webcam** choisi, lancez un enregistrement et parlez.
2. Rouvrez le panneau, choisissez **Micro USB**, parlez encore, arrêtez. Puis faites un second enregistrement court.

**Vous devez voir** : 2. pas de jauge, « au prochain enregistrement » sous la liste ; toute la voix de la première vidéo vient de la webcam ; la seconde vidéo, du micro USB.

### Étape 5 – Deux appuis rapides sur Ctrl + Maj + R (point corrigé)

1. Panneau ouvert, appuyez deux fois rapidement sur **Ctrl + Maj + R**, puis rouvrez le panneau pendant le compte à rebours.

**Vous devez voir** : un seul enregistrement ; pas de jauge dans le panneau pendant le compte à rebours.

### Étape 6 – Micro débranché, puis rebranché (critère 3)

1. **Micro USB** choisi, panneau ouvert, débranchez-le.
2. Cliquez **Enregistrer**, parlez, arrêtez.
3. Rebranchez-le, panneau ouvert.

**Vous devez voir** : 1. en une ou deux secondes, « Micro USB (absent) » et la note « Introuvable : le micro par défaut de Windows sera utilisé. » ; 2. une notification « Micro introuvable » : « « Micro USB » est introuvable : la voix est enregistrée avec le micro par défaut de Windows. », une seule fois, et la vidéo a la voix du micro par défaut ; 3. le micro réapparaît sans « (absent) », toujours choisi, sans rouvrir le panneau.

### Étape 7 – Aucun micro (critère 4)

1. Débranchez ou désactivez tous les micros (**Paramètres > Système > Son**), ouvrez le panneau.
2. Cliquez **Enregistrer**.

**Vous devez voir** : 1. « Aucun micro trouvé » à la place de la liste ; 2. l'avertissement de Wouzz qui propose d'enregistrer sans voix ; accepté, l'enregistrement démarre sans voix.

Remettez ensuite vos micros et, si vous le voulez, votre ancien `settings.garde.json` (Wouzz fermé).

## Choix faits par Pulse, à confirmer

- « au prochain enregistrement » s'affiche pendant tout l'enregistrement, et pas seulement après un changement de micro (spec § 3).
- Libellés « (absent) » et « Introuvable : le micro par défaut de Windows sera utilisé. ».
- Un micro présent mais pris par un autre programme est annoncé lui aussi comme « introuvable » (la voix part bien sur le micro par défaut).
- Le choix du micro est écrit dans `settings.json` sur le fil de l'interface, comme « Sous-titres » (attente de quelques millisecondes).

## Résultat

- [ ] Tout est conforme
- [ ] Problème constaté (décrivez l'étape et ce que vous avez vu) :
