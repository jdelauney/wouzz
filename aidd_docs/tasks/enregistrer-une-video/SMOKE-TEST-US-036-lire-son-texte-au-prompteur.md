# Fiche de test – US-036 – Lire son texte au prompteur

**Contrôles automatiques (lancés par l'assistant)** : formatage, clippy, Biome, types et toute la suite de tests au vert (`pulse-aidd preuve`, 2026-12-11).

## Avant de commencer

- Wouzz lancé (`npm run tauri dev`). Pour la vérification « absent de la vidéo », l'installeur est préférable (`npm run tauri build`), car la sécurité de la page n'est complète qu'avec lui.
- Préparez dans le Bloc-notes un texte fictif d'environ 140 mots (un faux script « Créer une facture dans Atelier Compta »), et un second texte de plus de 20 000 caractères (un paragraphe recopié jusqu'à cette taille).

## Ouvrir et écrire

- [ ] Clic gauche sur l'icône de Wouzz : l'entrée **Prompteur** est juste au-dessus de **Réglages**. Cliquez dessus : une fenêtre sombre « Prompteur » s'ouvre au centre, au premier plan, sans bouton dans la barre des tâches.
- [ ] Recliquez sur **Prompteur** dans le panneau : toujours une seule fenêtre, ramenée devant.
- [ ] Prompteur vide : « Écrivez ou collez votre texte » s'affiche et **Lire** est grisé. Tapez seulement des espaces : **Lire** reste grisé.
- [ ] Tapez `<script>alert(1)</script> Bonjour !` : le texte s'affiche tel quel, aucune alerte.
- [ ] Déplacez la fenêtre par son titre ; essayez de l'agrandir par un bord ou un coin.

## La limite de 20 000 caractères

- [ ] Effacez tout, collez le texte de plus de 20 000 caractères : compteur « 20 000 / 20 000 » en rouge et « Limite atteinte ».
- [ ] Placez le curseur **au début** du texte et tapez « ABC », puis allez voir la fin du texte : la fin est intacte, « ABC » n'est pas ajouté.
- [ ] Effacez tout et collez le texte de 140 mots.

## Lire

- [ ] Tapez au début du texte `# Introduction`, plus loin `## La suite`, un mot en `**gras**` et un commentaire `<!-- respirer -->` sur sa propre ligne. Cliquez **Lire**.
- [ ] Le texte est mis en forme. **Aucun bouton** n'est visible, sauf la petite icône en bas à droite. Passer la souris dessus ne l'ouvre pas.
- [ ] **Espace** : compte à rebours de 3 s, puis la lecture part. **Espace** : pause. **Espace** : elle reprend au même endroit.
- [ ] Cliquez sur l'icône : une barre de petits boutons apparaît (Lecture, Début, vitesse, taille, section, temps, plein écran, Écrire). Elle est collée tout en bas de la fenêtre et remplace l'icône. La croix, à droite, la cache ; Échap aussi.
- [ ] Touches : **↑ ↓** vitesse, **← →** mot par mot, **Page préc. / suiv.** section, **Début** retour au début, **M** miroir, **F11** plein écran. La molette déplace le texte, et la lecture reprend 2 s après.
- [ ] À 140 mots/min, un texte de 140 mots prend un peu plus d'une minute : les pauses de ponctuation s'ajoutent, comme dans « prompter ».

## Les préférences, dans Réglages > Prompteur

Gardez le prompteur ouvert en vue Lire à côté des Réglages : chaque changement s'y voit aussitôt.

- [ ] Granularité **Karaoké** : la couleur balaie chaque mot de gauche à droite. **Mot par mot** : trois couleurs (lu, courant, à venir). **Ligne – calques** : un bandeau fixe sur la ligne lue.
- [ ] Surligneur (Mot par mot) : activé, portée mot puis bloc, couleur, contraste auto.
- [ ] Mouvement **Fondu** : un paragraphe à la fois, y compris loin dans un texte long.
- [ ] Police, taille, interligne, lignes, marges, couleurs, alignement, estompage, ligne de repère, miroir, compte à rebours : chacun change la lecture.
- [ ] **Opacité de la fenêtre** à 50 % : on voit l'écran à travers le prompteur ; les petites commandes restent opaques.
- [ ] **Opacité du fond** à 0 % : seul le texte reste devant l'écran, aussi en mode Ligne. **Opacité du texte** à 50 % : le texte s'atténue, pas le fond.
- [ ] **Revenir aux valeurs d'origine** remet tout comme au départ.

## Le raccourci Ctrl + Alt + Pavé 5

- [ ] Compte à rebours à 0 s dans les Réglages. Cliquez sur **Début**, puis cliquez dans le Bloc-notes. Appuyez sur **Ctrl + Alt + Pavé 5** : le texte défile, le Bloc-notes garde le focus. Encore : pause au même endroit. Encore : reprise.
- [ ] Cliquez **Écrire**, revenez au Bloc-notes, Ctrl + Alt + Pavé 5 : rien ne se passe. Fermez le prompteur par sa croix, Ctrl + Alt + Pavé 5 : rien, aucune fenêtre ne s'ouvre.
- [ ] Réglages > Raccourcis : « Prompteur : lire ou mettre en pause » est listé, et se change comme les autres.
- [ ] **Ctrl + Alt + Début** : la lecture revient au début, même depuis une autre application.

## Jamais dans la vidéo

- [ ] Rouvrez le prompteur en vue Lire, au milieu de l'écran. Cochez **Afficher la frappe** dans le panneau, lancez un enregistrement. Pendant l'enregistrement : Ctrl + Alt + Pavé 5, attendez 10 s, Ctrl + Alt + Pavé 5 ; cliquez dans le prompteur, Espace deux fois ; **Écrire**, tapez « test », **Lire** ; puis tapez « abc » dans le Bloc-notes. Arrêtez.
- [ ] Ouvrez la vidéo dans `Vidéos\Wouzz\` : le prompteur et son texte n'apparaissent **jamais** (on voit ce qu'il y avait dessous) ; le bandeau des touches ne montre ni « Espace », ni « test », mais montre bien « abc ».

## Mémorisé

- [ ] Tapez « Bonjour ! Aujourd'hui, on crée une facture. », réglez 160 mots/min et 60 px, déplacez et agrandissez la fenêtre, lisez jusqu'au milieu, fermez avec **Échap**. Quittez Wouzz, relancez, rouvrez le prompteur : même texte, même place, même taille de fenêtre ; en vue Lire, 160, 60 px et la lecture reprend où elle était.
- [ ] Tapez un mot, fermez par **Alt + F4** : à la réouverture, le mot est là. Même chose avec **Quitter** dans le panneau, prompteur ouvert.

## Fichier abîmé (facultatif)

- [ ] Wouzz fermé, ouvrez `%APPDATA%\Wouzz\prompter.json` dans le Bloc-notes et remplacez tout par `abc`. Relancez Wouzz, ouvrez le prompteur : il s'ouvre vide, sans plantage.

## Résultat

- Toutes les cases cochées : US-036 validée. Sinon, notez l'étape et ce que vous avez vu.
