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

- [ ] Cliquez **Lire** : texte clair en grand sur fond sombre, ligne pointillée au tiers haut ; en bas **Lecture**, **Recommencer**, « − 140 mots/min + », « A− 40 px A+ », **Écrire**. Le focus est sur **Lecture**.
- [ ] Cliquez **Lecture** et chronométrez : le texte de 140 mots défile en environ **1 minute**, de façon fluide. **Pause** fige ; **Lecture** reprend au même endroit.
- [ ] **Ralentir** jusqu'à 60 puis **Accélérer** jusqu'à 300 : chaque bouton se grise à sa borne. Même chose pour la taille (24 et 72). Pendant la lecture, changer la vitesse ou la taille ne fait pas sauter le texte.
- [ ] À la fin du texte : le défilement s'arrête, le bouton devient **Relire**, **Recommencer** est proposé.

## Le raccourci Ctrl + Alt + Pavé 5

- [ ] Remettez 140, cliquez **Recommencer**, puis cliquez dans le Bloc-notes. Appuyez sur **Ctrl + Alt + Pavé 5** : le texte défile, le Bloc-notes garde le focus. Encore : pause au même endroit. Encore : reprise.
- [ ] Cliquez **Écrire**, revenez au Bloc-notes, Ctrl + Alt + Pavé 5 : rien ne se passe. Fermez le prompteur par sa croix, Ctrl + Alt + Pavé 5 : rien, aucune fenêtre ne s'ouvre.
- [ ] Réglages > Raccourcis : « Prompteur : lire ou mettre en pause » est listé, et se change comme les autres.

## Jamais dans la vidéo

- [ ] Rouvrez le prompteur en vue Lire, au milieu de l'écran. Cochez **Afficher la frappe** dans le panneau, lancez un enregistrement. Pendant l'enregistrement : Ctrl + Alt + Pavé 5, attendez 10 s, Ctrl + Alt + Pavé 5 ; cliquez dans le prompteur, Espace deux fois ; **Écrire**, tapez « test », **Lire** ; puis tapez « abc » dans le Bloc-notes. Arrêtez.
- [ ] Ouvrez la vidéo dans `Vidéos\Wouzz\` : le prompteur et son texte n'apparaissent **jamais** (on voit ce qu'il y avait dessous) ; le bandeau des touches ne montre ni « Espace », ni « test », mais montre bien « abc ».

## Mémorisé

- [ ] Tapez « Bonjour ! Aujourd'hui, on crée une facture. », réglez 160 mots/min et 48 px, fermez avec **Échap**. Quittez Wouzz, relancez, rouvrez le prompteur : même texte ; en vue Lire, 160 et 48.
- [ ] Tapez un mot, fermez par **Alt + F4** : à la réouverture, le mot est là.

## Fichier abîmé (facultatif)

- [ ] Wouzz fermé, ouvrez `%APPDATA%\Wouzz\prompter.json` dans le Bloc-notes et remplacez tout par `{"text":"x","speedWpm":999,"textSize":40}`. Relancez Wouzz, ouvrez le prompteur : il s'ouvre vide, à 140 et 40, sans plantage.

## Résultat

- Toutes les cases cochées : US-036 validée. Sinon, notez l'étape et ce que vous avez vu.
