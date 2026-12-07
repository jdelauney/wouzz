# Spécification – Wouzz – US-030 Choisir la forme d'une annotation

> Produit par `/pulse:spec` le 2026-12-07 à partir de `US-030-choisir-la-forme-d-une-annotation.md` (même dossier) et de `docs/prd.md`.
> Une spec par user story. Groupe : Montrer en direct (`aidd_docs/tasks/montrer-en-direct/`) · Plan associé : `PLAN-SPEC-US-030-choisir-la-forme-d-une-annotation.md` (même dossier).
> La spec décrit **ce que** l'outil doit permettre, du point de vue de l'utilisateur. Le **comment** (pile, stockage, fichiers) est décidé dans le plan.
> Une question sans réponse s'écrit `TBD: <question précise>` à l'endroit concerné. Une spec verrouillée se lit sans se réécrire : un changement passe par une nouvelle US et sa spec.

**Statut** : verrouillée le 2026-12-07

## 1. Intention

- **Ce que l'utilisateur pourra faire** : le créateur choisit la forme de ses annotations (libre, ligne, flèche, rectangle aux coins droits ou arrondis, cercle ou ellipse), puis la dessine d'un glisser en maintenant le raccourci d'annotation ; la forme suit la souris pendant le geste et reste affichée, à l'écran et dans la vidéo.
- **User story** : US-030 – Choisir la forme d'une annotation
- **S'appuie sur** : `SPEC-US-010-annoter-l-ecran.md` (raccourci maintenu, Échap, vidéo) · `../regler-et-memoriser/SPEC-US-016-regler-chaque-effet.md` (rubrique Annotations, couleur, épaisseur)
- **Remplace ou complète** : complète la spec de US-010 (le tracé libre devient une forme parmi d'autres)

## 2. Périmètre

**Inclus**
- Six formes : libre, ligne, flèche, rectangle, rectangle arrondi, cercle ou ellipse.
- Choisir la forme.
- Voir la forme suivre la souris pendant le glisser.

**Hors objectifs** (volontairement exclus)
- Surligneur, texte, repères numérotés.
- Déplacer, modifier ou effacer une seule forme.
- Formes remplies.

## 3. Ce que l'utilisateur voit et fait

| Écran | Qui y accède | Ce qu'on y voit | Ce qu'on y fait | Présentation (choisie par la personne) |
|---|---|---|---|---|
| Les annotations | le créateur (et le spectateur, dans les vidéos) | comme US-010 ; pendant le glisser, la forme qui suit la souris | maintenir le raccourci, glisser, relâcher | sans objet |
| Le choix de la forme | le créateur (jamais dans la vidéo) | pendant le maintien du raccourci : les touches 1 à 6 (1 libre, 2 ligne, 3 flèche, 4 rectangle, 5 rectangle arrondi, 6 cercle ou ellipse) ; dans la rubrique « Annotations » des Réglages : la forme choisie, parmi six | presser 1 à 6 sans lâcher le raccourci ; choisir dans les Réglages | touches pendant le maintien, et une liste de six formes dans les Réglages ; sans maquette |

**Maquettes** : sans maquette, suivre ces choix

**Situations à prévoir** : en attente — sans objet · rien à afficher — un clic sans glisser : rien n'est dessiné · échec — sans objet · sur téléphone — sans objet

## 4. Informations manipulées

### Forme d'annotation

| Information | Obligatoire | Règle | Exemple |
|---|---|---|---|
| Forme | oui | libre, ligne, flèche, rectangle, rectangle arrondi, cercle ou ellipse ; libre au premier lancement ; gardée d'un lancement à l'autre ; la même dans les Réglages et au clavier | flèche |
| Tracé | oui | libre : la suite des positions ; ligne et flèche : du point d'appui au point de relâchement, pointe de la flèche à l'arrivée ; rectangle et ellipse : inscrits dans la zone parcourue | flèche du titre vers F12 |
| Contour | oui | couleur, épaisseur et liseré de US-010 et US-016 ; jamais rempli ; coins arrondis d'un rayon proportionné à l'épaisseur | rouge corail, 4 px |

**Qui peut** : consulter le créateur et le spectateur · ajouter le créateur · modifier — · supprimer le créateur (Échap, tout à la fois)

## 5. Règles métier

- Une annotation a une forme parmi : libre, ligne, flèche, rectangle (coins arrondis ou droits), cercle ou ellipse. — US-030
- La forme choisie reste choisie jusqu'au prochain changement. — US-030
- Une forme suit la souris pendant le glisser et reste affichée au relâchement. — US-030
- Un clic sans glisser ne dessine rien. — US-030
- Pendant le maintien du raccourci, les touches 1 à 6 changent la forme et ne parviennent pas à l'application au premier plan. — décision de la personne
- La forme choisie est gardée d'un lancement à l'autre. — décision de la personne
- En mode dessin, le curseur de crayon porte un signe de la forme active. — ajout retenu

## 6. Scénarios

```gherkin
# language: fr
Fonctionnalité: Choisir la forme d'une annotation

  Règle: La forme choisie se dessine d'un glisser

    @US-030-1 @manuel
    Exemple: Rectangle arrondi autour du tableau des ventes
      Étant donné la forme « Rectangle arrondi » choisie
      Quand Nadia maintient Ctrl + Maj + D et glisse d'un coin à l'autre du tableau
      Alors un rectangle aux coins arrondis suit la souris pendant le geste
      Et il reste affiché une fois relâché, à l'écran et dans la vidéo

    @US-030-1 @manuel
    Exemple: Flèche du titre vers la cellule F12
      Étant donné la forme « Flèche » choisie
      Quand Nadia maintient Ctrl + Maj + D et glisse du titre vers F12
      Alors une flèche droite pointe sur F12

  Règle: Les touches 1 à 6 changent la forme pendant le maintien

    @US-030-1 @manuel
    Exemple: Touche 3 pressée en maintenant Ctrl + Maj + D dans Word
      Étant donné Word au premier plan et la forme « Libre »
      Quand Nadia maintient Ctrl + Maj + D et presse 3
      Alors le crayon montre le signe de la flèche
      Et aucun « 3 » n'est écrit dans Word

    @US-030-1 @manuel
    Exemple: Wouzz relancé : la flèche est toujours choisie
      Étant donné la forme « Flèche » choisie
      Quand Nadia relance Wouzz
      Alors la rubrique « Annotations » des Réglages montre « Flèche »

  Règle: Une ellipse s'inscrit dans la zone parcourue

    @US-030-2 @manuel
    Exemple: Glisser en diagonale avec « Cercle ou ellipse »
      Étant donné la forme « Cercle ou ellipse » choisie
      Quand Nadia glisse en diagonale en annotant
      Alors une ellipse inscrite dans la zone parcourue apparaît

  Règle: Un clic sans glisser ne dessine rien

    @US-030-3 @manuel
    Exemple: Clic simple avec « Rectangle »
      Étant donné la forme « Rectangle » choisie
      Quand Nadia clique sans glisser en annotant
      Alors rien n'est dessiné
```

## 7. Données personnelles et accès (obligatoire)

1. **Quelles données personnelles sont nécessaires ?** Aucune : la forme choisie, sur le PC.
2. **Qui a le droit de voir quoi ?** Le créateur, et le spectateur dans la vidéo, voient les formes dessinées ; le choix de la forme n'apparaît jamais dans la vidéo.
3. **Que vit l'utilisateur qui remplit mal un formulaire ?** Sans objet : aucune saisie.

## 8. Ajouts proposés par Pulse

| Détail | Proposition | Pourquoi ça compte | Décision |
|---|---|---|---|
| Curseur | En mode dessin, le curseur de crayon porte un petit signe de la forme active | Savoir ce qu'on va dessiner avant de glisser | retenu |
| Coins arrondis | Rayon fixe des coins, proportionné à l'épaisseur du trait | Un rendu propre sans réglage de plus | retenu |

## 9. Terminé quand

- Le créateur choisit une des six formes et la dessine d'un glisser ; elle suit la souris et reste affichée, à l'écran et dans la vidéo.
- Un clic sans glisser ne dessine rien ; Échap efface tout, comme pour US-010.

## 10. Questions en suspens

Aucune.
