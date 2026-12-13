# Brief – Wouzz

> Produit par `/pulse:nouveau` le 2026-12-06. Ce document raconte l'idée **avec des mots simples, accessibles à tous**.

## En une phrase

Un outil Windows tout-en-un, prêt en un clic, pour enregistrer des tutoriels soignés sans bricoler OBS et ses plugins.

## Le problème aujourd'hui

- Comment ça se passe aujourd'hui : Mouzz (mouzz.dev), l'outil de référence pour mettre le curseur en évidence et enregistrer des tutoriels, n'existe que sur Mac. Sous Windows, les créateurs bricolent avec OBS et des plugins.
- Ce qui coince : plusieurs outils à assembler et à configurer, une installation fragile, des réglages à refaire.
- Ce que ça coûte : du temps de préparation avant chaque enregistrement (non chiffré).

## Les acteurs

| Acteur | Qui est-ce ? | Ce qu'il veut |
|---|---|---|
| Créateur | Vous d'abord ; plus tard, d'autres créateurs de tutoriels et formateurs sous Windows 11 | Enregistrer un tutoriel lisible (curseur, clics, touches visibles) en un clic, sans configuration |
| Spectateur | La personne qui regarde le tutoriel | Suivre facilement où regarder et ce qui est tapé |

## L'histoire (domain storytelling)

Il était une fois **mouzz-windows**, un outil qui guide l'œil du spectateur pendant un tutoriel enregistré sous Windows…

- Le créateur installe l'outil et choisit le préréglage « Tutoriel » au premier lancement
  - aucun autre réglage n'est nécessaire pour commencer
- Le créateur démarre un enregistrement depuis l'icône près de l'horloge ou par un raccourci
  - une barre flottante affiche le chrono et permet d'arrêter
- Pendant l'enregistrement, l'outil entoure le curseur, montre chaque clic et affiche les touches pressées
  - ces effets sont incrustés dans la vidéo
- Le créateur parle dans son micro ; sa voix est enregistrée avec l'écran
- Le créateur zoome, annote, montre sa caméra (première version et suivantes)
- Le créateur arrête l'enregistrement et retrouve sa vidéo MP4
  - plus tard : avec des sous-titres en français, générés sur le PC, exportables en .srt
- Le spectateur regarde le tutoriel et sait toujours où regarder

## Le vocabulaire du projet

Les mots du métier et leur définition commune sont dans le glossaire : `aidd_docs/memory/glossary.md`.

## Décisions prises

**Décidé par vous**

- ✔ Cible : vous d'abord, puis d'autres créateurs de tutoriels et formateurs sous Windows – « pour moi uniquement pour l'instant »
- ✔ Promesse : « un seul outil qui fait tout, prêt en un clic »
- ✔ Nom de l'app : **Wouzz**
- ✔ Toutes les fonctions de Mouzz Pro, sans version gratuite séparée
- ✔ Pas de vente pour l'instant, pas de site web
- ✔ Code ouvert dans un dépôt GitHub public, sous licence MIT (décidé le 2026-12-13 ; privé jusque-là)
- ✔ Tout reste sur le PC, transcription des sous-titres comprise
- ✔ Windows 11 seulement ; app et sous-titres en français ; pas d'échéance
- ✔ Les 7 écrans : premier lancement, icône près de l'horloge, effets à l'écran, barre d'enregistrement, bulle caméra, fin d'enregistrement, réglages
- ✔ Apparence souhaitée : sobre, précis, discret ; références : Mouzz (mouzz.dev), Loom
- ✔ Les effets sont incrustés pendant l'enregistrement, sans montage après
- ✔ La transcription doit tourner assez vite sur un PC sans carte graphique dédiée
- ✔ L'affichage des touches ne doit jamais révéler un mot de passe tapé pendant un enregistrement
- ✔ Les fenêtres de contrôle de Wouzz (icône et son menu, barre d'enregistrement, réglages, accueil, fin d'enregistrement) n'apparaissent jamais dans les vidéos

**Proposé par Pulse, accepté**

- ✔ Première version = anneau, clics, touches, enregistrement MP4 avec effets et micro, fin d'enregistrement, préréglage « Tutoriel » – le minimum pour remplacer OBS et ses plugins
- ✔ Réglages par défaut : 1080p à 30 images par seconde, vidéos rangées dans `Vidéos\Wouzz`
- ✔ L'affichage des touches se masque dans les champs de mot de passe

## Hypothèses à vérifier

- [ ] Des réglages par défaut bien choisis conviennent à la plupart des tutoriels – noter chaque réglage modifié pendant vos premiers enregistrements
- [ ] D'autres créateurs préféreraient cet outil à OBS gratuit – le montrer à 3 créateurs ou formateurs

## Questions ouvertes

- [ ] La première version compte 7 US Indispensables (au-delà de 6, risque d'inachèvement) : gardées toutes les 7 par choix ; à revoir si la réalisation traîne (US-006 pourrait passer en Essentiel)
- [ ] « Wouzz » reste très proche de « Mouzz », marque d'un autre éditeur : vérifier le nom et l'identité avant toute diffusion publique

## Ce que serait une réussite

- Dans un mois, si l'outil marche, on constate que : vous enregistrez vos tutoriels sans ouvrir OBS, en lançant l'enregistrement en un clic.
