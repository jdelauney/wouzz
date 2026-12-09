# Fiche de test – US-017 – Créer ses préréglages

> À faire par vous, dans l'application, comme un futur utilisateur. Durée : environ 30 minutes.
> L'assistant a déjà lancé les contrôles automatiques (règles du code et types : 0 erreur · toute la suite de tests : verte, dont les noms refusés (vide, pris sans tenir compte des majuscules, trop long, caractère de contrôle), 20 préréglages au plus, l'entrée abîmée écartée seule, « Tutoriel » protégé, un préréglage choisi qui pose tous ses réglages, « (modifié) » levé puis baissé, « Rétablir » qui suit l'actif, la suppression de l'actif qui rend « Tutoriel » actif, la bulle caméra et le son du PC gardés après une relance) : vous n'avez aucune commande à taper.

- **Ce que cette US apporte** : une rubrique « Préréglages » en tête des Réglages. Vous y enregistrez vos réglages sous un nom, puis vous les retrouvez dans la liste et dans le panneau. Un clic passe d'un préréglage à l'autre. Un changement fait apparaître « (modifié) », que « Mettre à jour » enregistre. Vous pouvez renommer et supprimer un préréglage ; « Tutoriel » reste intact.
- **Date** : 2026-12-07
- **Documents** : [la spec](SPEC-US-017-creer-ses-prereglages.md) · [le plan](PLAN-SPEC-US-017-creer-ses-prereglages.md) · [le rapport de relecture](revues/PLAN-SPEC-US-017-creer-ses-prereglages/US-2026-12-07.md)

## Avant de commencer

- **Ouvrir l'application** : Wouzz installé depuis l'installeur du 2026-12-09 (12:41). Attendez l'icône Wouzz près de l'horloge.
- **Effets coupés au lancement** (décision du test groupé) : allumez le général **Effets** dans le panneau après chaque lancement pour voir les effets ; choisir un préréglage ne le rallume pas forcément.
- **Mettre vos vrais fichiers de côté** : Wouzz fermé, renommez dans `%APPDATA%\Wouzz\` `settings.json` en `settings.garde.json` et `presets.json` (s'il existe) en `presets.garde.json`. Au lancement, terminez l'accueil.
- **Compte à utiliser** : aucun
- **Ce qu'il vous faut** : une webcam ; un lecteur vidéo.

## Les étapes

### Étape 1 – Créer « Formation en salle » (critère 1)

1. Icône > **Réglages**. La rubrique **Préréglages** est ouverte.
2. Allumez le projecteur, réglez le zoom de départ sur 2,5×, allumez la bulle caméra.
3. Dans **Nom**, tapez `Formation en salle`, cliquez **Enregistrer mes réglages**.
4. Ouvrez le panneau.

**Vous devez voir** : 1. « Tutoriel » seul, « Actif », et une invitation à enregistrer vos réglages ; 3. « Formation en salle » dans la liste, « Actif », sans « (modifié) », et le champ vidé ; 4. « Formation en salle » en tête du panneau et dans sa liste déroulante.

### Étape 2 – Noms refusés (critère 3)

Tapez chacun dans **Nom**, puis **Enregistrer mes réglages** : rien ; `tutoriel` ; `  formation en salle  ` ; `abcdefghijabcdefghijabcdefghijabcdefghija` (41 caractères).

**Vous devez voir** : à chaque fois, un message sous le champ (« Donnez un nom… », « Ce nom est déjà pris… », « Ce nom est trop long : 40 caractères au plus. »), la saisie gardée, aucun préréglage créé ni changé.

### Étape 3 – Vingt au plus (critère 3)

1. Créez `P1`, `P2`… jusqu'à afficher « 20 sur 20 préréglages. » (« Tutoriel » compris).
2. Essayez `Atelier`. Puis supprimez les `P…` (étape 7).

**Vous devez voir** : « 20 préréglages au plus sont possibles, « Tutoriel » compris. Supprimez-en un d'abord. »

### Étape 4 – Choisir dans le panneau (critère 2)

1. Panneau : choisissez **Tutoriel**, puis **Formation en salle**.

**Vous devez voir** : avec « Tutoriel », anneau, clics et touches du Tutoriel, projecteur et bulle éteints, aussitôt ; avec « Formation en salle », projecteur et bulle rallumés, zoom de départ à 2,5×.

### Étape 5 – Relance (critère 2)

1. « Formation en salle » actif, quittez Wouzz depuis son icône, relancez.
2. Changez la couleur de l'anneau, cliquez **Mettre à jour** (Réglages > Préréglages). Choisissez **Tutoriel** puis **Formation en salle**.

**Vous devez voir** : 1. « Formation en salle » en tête, sans « (modifié) » ; projecteur allumé ; la bulle caméra et le son du PC restent coupés au lancement (règle de Wouzz) ; 2. après le nouveau choix, la nouvelle couleur est là **et la bulle caméra revient** (elle n'a pas été effacée du préréglage).

### Étape 6 – « (modifié) », « Mettre à jour », « Rétablir » (critère 2)

1. Changez la taille de l'anneau.
2. Cliquez **Mettre à jour**.
3. Changez encore la couleur de l'anneau, puis **Rétablir** dans la rubrique Anneau.
4. Rubrique Préréglages ouverte, coupez un effet depuis le panneau.
5. Choisissez **Tutoriel**, changez une couleur.

**Vous devez voir** : 1. « Formation en salle (modifié) » dans le panneau et « Actif (modifié) » dans la liste ; 2. « (modifié) » disparaît ; 3. la couleur revient à celle de « Formation en salle », pas à celle du Tutoriel ; 4. « (modifié) » apparaît aussi dans la liste ouverte ; 5. « Tutoriel (modifié) », sans bouton « Mettre à jour ».

### Étape 7 – Renommer et supprimer (critère 1)

1. Sur « Formation en salle », **Renommer** en `Formation`. Puis essayez de le renommer `Tutoriel`.
2. Regardez la ligne « Tutoriel ».
3. Sur « Formation » (actif), **Supprimer**, puis **Annuler** ; recommencez et confirmez.

**Vous devez voir** : 1. « Formation » dans la liste et le panneau ; puis « Ce nom est déjà pris… » sur la ligne, ancien nom gardé ; 2. ni « Renommer » ni « Supprimer » ; 3. « Supprimer le préréglage Formation ? » avec un bouton rouge ; « Annuler » ne supprime rien ; après confirmation, « Formation » disparaît partout et « Tutoriel » devient actif, sans « (modifié) ».

### Étape 8 – Pendant un enregistrement

1. Recréez `Formation en salle`. Lancez un enregistrement.
2. Dans le panneau, choisissez **Tutoriel** puis **Formation en salle**. Arrêtez.

**Vous devez voir** : les effets changent aussitôt, la vidéo montre le changement, l'enregistrement continue sans à-coup, et la bulle ne saute pas de façon gênante.

### Étape 9 – `presets.json` abîmé (critère 3)

1. Quittez Wouzz. Ouvrez `%APPDATA%\Wouzz\presets.json` dans le Bloc-notes, remplacez tout par `{ pas du json`, enregistrez. Relancez.
2. Recréez `Formation en salle`.

**Vous devez voir** : 1. une notification « Préréglages écartés » ; « Tutoriel » seul et actif ; le fichier abîmé gardé en `presets.json.abime` ; 2. la création marche.

Pour finir, Wouzz fermé : supprimez `settings.json`, `presets.json` et `presets.json.abime`, puis remettez `settings.garde.json` et `presets.garde.json` à leur nom d'origine.

## Choix faits par Pulse, à confirmer

- Le préréglage créé devient actif, sans « (modifié) ».
- Au lancement, la bulle caméra reste coupée et le son du PC décoché quel que soit le préréglage actif ; tant que vous n'y touchez pas, « Mettre à jour » garde leurs valeurs enregistrées.
- « (modifié) » est calculé : revenir à la main à la valeur d'origine le fait disparaître.
- « Choisir » est permis pendant un enregistrement ; créer, mettre à jour, renommer et supprimer y sont refusés.
- « Mettre à jour » se trouve seulement dans la liste des Réglages ; le panneau ne fait que choisir.
- La rubrique « Préréglages » est ouverte par défaut ; le renommage et la confirmation de suppression se font dans la ligne, sans fenêtre ; pas de confirmation pour renommer.
- Les 20 préréglages comptent « Tutoriel » (19 des vôtres).
- Libellés : « Actif (modifié) », « Renommer », « Supprimer », « Annuler », les messages de refus et « Préréglages écartés ».

## Résultat

- [ ] Tout est conforme
- [ ] Problème constaté (décrivez l'étape et ce que vous avez vu) :
