# Spécification – Wouzz – US-009 Zoomer en direct

> Produit par `/pulse:spec` le 2026-12-07 à partir de `US-009-zoomer-en-direct.md` (même dossier) et de `docs/prd.md`.
> Une spec par user story. Groupe : Montrer en direct (`aidd_docs/tasks/montrer-en-direct/`) · Plan associé : `PLAN-SPEC-US-009-zoomer-en-direct.md` (même dossier).
> La spec décrit **ce que** l'outil doit permettre, du point de vue de l'utilisateur. Le **comment** (pile, stockage, fichiers) est décidé dans le plan.
> Une question sans réponse s'écrit `TBD: <question précise>` à l'endroit concerné. Une spec verrouillée se lit sans se réécrire : un changement passe par une nouvelle US et sa spec.

**Statut** : verrouillée le 2026-12-07

## 1. Intention

- **Ce que l'utilisateur pourra faire** : d'un raccourci, le créateur grossit l'écran autour de son curseur pour montrer un petit détail ; l'image grossie suit la souris, se règle à la molette entre 1,5 et 4 fois, et s'enregistre dans la vidéo telle qu'il la voit.
- **User story** : US-009 – Zoomer en direct
- **S'appuie sur** : `aidd_docs/tasks/curseur-en-evidence/SPEC-US-001-reperer-le-curseur-grace-a-un-anneau.md` (anneau, état des effets) · `aidd_docs/tasks/enregistrer-une-video/SPEC-US-004-enregistrer-l-ecran-avec-les-effets.md` (vidéo de l'écran du curseur) · `aidd_docs/tasks/curseur-en-evidence/SPEC-US-008-assombrir-l-ecran-autour-du-curseur.md` (raccourci qui allume et éteint, notification si pris)
- **Remplace ou complète** : aucune

## 2. Périmètre

**Inclus**
- Activer et arrêter le zoom en direct par un raccourci, en douceur.
- Une image grossie qui suit le curseur.
- Le grossissement réglé à la molette, entre 1,5 et 4 fois.
- Le zoom dans la vidéo, tel que le créateur le voit.

**Hors objectifs** (volontairement exclus)
- Zoom automatique au clic (US-025) ; loupe (US-019).
- Choix du raccourci (US-018) ; grossissement par défaut réglable (US-016).
- Interrupteur du zoom dans le panneau de l'icône (le zoom est une action à la demande, pilotée par son raccourci).

## 3. Ce que l'utilisateur voit et fait

| Écran | Qui y accède | Ce qu'on y voit | Ce qu'on y fait | Présentation (choisie par la personne) |
|---|---|---|---|---|
| Le zoom en direct | le créateur (et le spectateur, dans les vidéos) | l'écran du curseur grossi autour du curseur, anneau et effets compris | le raccourci l'active et l'arrête ; la souris déplace la zone grossie ; la molette, raccourci maintenu, change le grossissement | sans objet |

**Maquettes** : sans maquette, suivre ces choix

**Situations à prévoir** : en attente — sans objet · rien à afficher — effets coupés : le zoom s'arrête et le raccourci n'active rien · échec — raccourci déjà pris : une notification le dit une fois au lancement · sur téléphone — sans objet

**Parcours principal**

```mermaid
flowchart LR
    A[Écran normal] -->|raccourci| B[Écran grossi 2 fois autour du curseur]
    B -->|souris| B
    B -->|raccourci maintenu + molette| C[Grossissement 1,5 à 4 fois]
    C -->|raccourci| A
```

## 4. Informations manipulées

### Zoom en direct

| Information | Obligatoire | Règle | Exemple |
|---|---|---|---|
| Actif | oui | actif ou non ; inactif au lancement | actif |
| Grossissement | oui | de 1,5 à 4 fois, par pas de 0,5 ; 2 fois au premier usage | 2,5 fois |
| Raccourci | oui | Ctrl + Maj + G par défaut (modifiable avec US-018) | Ctrl + Maj + G |

**Qui peut** : consulter le créateur et le spectateur (l'écran grossi) · ajouter — · modifier le créateur (raccourci, molette) · supprimer —

## 5. Règles métier

- Le zoom suit le curseur et s'enregistre dans la vidéo tel que le créateur le voit. — US-009
- Le grossissement va de 1,5 à 4 fois, réglé à la molette avec le raccourci. — US-009
- Le zoom s'active et s'arrête en douceur. — US-009 (exemple)
- ~~Pendant le zoom, un clic atteint ce qui est sous le curseur à l'écran grossi.~~ Remplacée le 2026-12-07 (Q1 du plan, décidé par vous) : pendant le zoom, un clic ramène d'abord l'écran à la normale, en douceur ; il n'atteint pas l'application. Raison : Windows n'envoie un clic à l'élément grossi qu'à une application signée `uiAccess`.
- Le raccourci par défaut est Ctrl + Maj + G. — décidé par vous
- Couper les effets arrête aussi le zoom ; le raccourci n'active rien tant qu'ils sont coupés. — décidé par vous
- Seul l'écran du curseur est grossi ; le zoom suit le curseur d'un écran à l'autre. — ajout Pulse accepté
- Près d'un bord, la zone grossie s'arrête au bord de l'écran, sans bande noire. — ajout Pulse accepté
- La molette tournée avec le raccourci n'est pas transmise à l'application. — ajout Pulse accepté
- Le dernier grossissement choisi est repris au zoom suivant, jusqu'à la fermeture de Wouzz. — ajout Pulse accepté
- Un raccourci déjà pris par une autre application est signalé une fois, par une notification Windows, au lancement. — ajout Pulse accepté

## 6. Scénarios

```gherkin
# language: fr
Fonctionnalité: Zoomer en direct

  Règle: Le zoom suit le curseur et s'enregistre dans la vidéo tel que le créateur le voit

    @US-009-1 @manuel
    Exemple: Raccourci pressé : l'écran grossit deux fois autour du curseur
      Étant donné les effets activés et Karim dans les options de Word
      Quand Karim presse Ctrl + Maj + G
      Alors l'écran grossit en douceur, deux fois, autour de la case « Afficher les marques de mise en forme »

    @US-009-1 @manuel
    Exemple: Souris déplacée pendant le zoom : la zone grossie suit le curseur
      Étant donné le zoom actif
      Quand Karim déplace le curseur vers le bouton « OK »
      Alors la zone grossie suit le curseur jusqu'au bouton « OK »

    @US-009-1 @manuel
    Exemple: Raccourci pressé une seconde fois : l'écran revient à la normale en douceur
      Étant donné le zoom actif
      Quand Karim presse à nouveau le raccourci du zoom
      Alors l'écran revient à la normale, en douceur

    @US-009-3 @manuel
    Exemple: Zoom pendant un enregistrement : la vidéo le montre comme à l'écran
      Étant donné un enregistrement en cours
      Quand Karim zoome sur la case à cocher, puis arrête le zoom
      Alors la vidéo montre l'écran grossi autour de la case, puis l'écran normal

  Règle: Le grossissement va de 1,5 à 4 fois, réglé à la molette avec le raccourci

    @US-009-2 @manuel
    Exemple: Molette vers l'avant, raccourci maintenu : le grossissement augmente
      Étant donné le zoom actif à 2 fois
      Quand Karim tourne la molette d'un cran vers l'avant en maintenant Ctrl + Maj
      Alors l'écran est grossi 2,5 fois

    @US-009-2 @manuel
    Plan du scénario: Le grossissement reste entre 1,5 et 4 fois
      Étant donné le zoom actif à <avant> fois
      Quand Karim tourne la molette d'un cran <sens> en maintenant Ctrl + Maj
      Alors l'écran reste grossi <après> fois

      Exemples:
        | avant | sens          | après |
        | 4     | vers l'avant  | 4     |
        | 1,5   | vers l'arrière| 1,5   |
  # Règle remplacée le 2026-12-07 (Q1 du plan) : le clic ramène d'abord l'écran à la normale
  Règle: Pendant le zoom, un clic ramène d'abord l'écran à la normale

    @US-009-1 @manuel
    Exemple: Clic pendant le zoom : l'écran revient à la normale, rien n'est coché
      Étant donné le zoom actif à 2 fois sur les options de Word
      Quand Karim clique sur la case « Afficher les marques de mise en forme » grossie
      Alors l'écran revient à la normale, en douceur
      Et la case n'est pas cochée

  Règle: Le zoom suit l'écran du curseur et l'état des effets

    @US-009-1 @manuel
    Exemple: Curseur près du bord : aucune bande noire
      Étant donné le zoom actif à 3 fois
      Quand Karim place le curseur dans le coin en bas à droite de l'écran
      Alors la zone grossie s'arrête au bord de l'écran, sans bande noire

    @US-009-1 @manuel
    Exemple: Curseur passé sur le second écran : le zoom le suit
      Étant donné un PC relié à deux écrans et le zoom actif sur l'écran principal
      Quand Karim fait passer le curseur sur le second écran
      Alors le second écran est grossi autour du curseur et l'écran principal redevient normal

    @US-009-2 @manuel
    Exemple: Molette avec Ctrl + Maj dans une page web : la page ne bouge pas
      Étant donné le zoom actif sur une page web
      Quand Karim tourne la molette en maintenant Ctrl + Maj
      Alors seul le grossissement change, la page ne défile pas

    @US-009-2 @manuel
    Exemple: Zoom relancé : le dernier grossissement est repris
      Étant donné Karim a réglé le zoom à 3 fois puis l'a arrêté
      Quand Karim presse de nouveau Ctrl + Maj + G
      Alors l'écran est grossi 3 fois

    @US-009-1 @manuel
    Exemple: Effets coupés : le zoom s'arrête et le raccourci n'active rien
      Étant donné le zoom actif
      Quand Karim coupe les effets depuis l'icône près de l'horloge
      Alors l'écran revient à la normale
      Et Ctrl + Maj + G n'active plus le zoom tant que les effets restent coupés
```

## 7. Données personnelles et accès (obligatoire)

1. **Quelles données personnelles sont nécessaires ?** Aucune. La position du curseur sert seulement à placer la zone grossie, sans être gardée.
2. **Qui a le droit de voir quoi ?** Le créateur sur son PC ; l'écran grossi est visible de tous ceux qui voient l'écran, et dans les vidéos enregistrées pendant le zoom.
3. **Que vit l'utilisateur qui remplit mal un formulaire ?** Sans objet : aucun formulaire dans cette US.

## 8. Ajouts proposés par Pulse

| Détail | Proposition | Pourquoi ça compte | Décision |
|---|---|---|---|
| Écrans | Seul l'écran du curseur est grossi ; passer sur un autre écran déplace le zoom avec lui | La vidéo enregistre un écran à la fois | accepté |
| Bords | Près d'un bord, la zone grossie s'arrête au bord de l'écran, sans bande noire | Une bande noire dans la vidéo fait penser à un défaut | accepté |
| Molette | La molette tournée avec le raccourci n'est pas transmise à l'application | Sinon la page défile ou Excel zoome en même temps | accepté |
| Mémoire | Le dernier grossissement choisi est repris au zoom suivant, jusqu'à la fermeture de Wouzz | Karim règle 3 fois une fois pour tout son tutoriel | accepté |
| Raccourci déjà pris | Une notification Windows le dit une fois au lancement | Comme pour Ctrl + Maj + R et Ctrl + Maj + S | accepté |

## 9. Terminé quand

- Un raccourci grossit l'écran autour du curseur, en douceur, et l'image grossie suit la souris ; le même raccourci la ramène à la normale.
- La molette, raccourci maintenu, règle le grossissement entre 1,5 et 4 fois.
- La vidéo montre le zoom exactement comme le créateur l'a vu.

## 10. Questions en suspens

- aucune
