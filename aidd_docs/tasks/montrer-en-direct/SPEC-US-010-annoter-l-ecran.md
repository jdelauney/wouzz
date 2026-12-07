# Spécification – Wouzz – US-010 Annoter l'écran

> Produit par `/pulse:spec` le 2026-12-07 à partir de `US-010-annoter-l-ecran.md` (même dossier) et de `docs/prd.md`.
> Une spec par user story. Groupe : Montrer en direct (`aidd_docs/tasks/montrer-en-direct/`) · Plan associé : `PLAN-SPEC-US-010-annoter-l-ecran.md` (même dossier).
> La spec décrit **ce que** l'outil doit permettre, du point de vue de l'utilisateur. Le **comment** (pile, stockage, fichiers) est décidé dans le plan.
> Une question sans réponse s'écrit `TBD: <question précise>` à l'endroit concerné. Une spec verrouillée se lit sans se réécrire : un changement passe par une nouvelle US et sa spec.

**Statut** : verrouillée le 2026-12-07

## 1. Intention

- **Ce que l'utilisateur pourra faire** : en maintenant un raccourci, le créateur dessine à la souris directement sur l'écran pour entourer ou souligner ce dont il parle ; ses traits restent visibles, à l'écran comme dans la vidéo, jusqu'à ce qu'il les efface d'une touche.
- **User story** : US-010 – Annoter l'écran
- **S'appuie sur** : `aidd_docs/tasks/curseur-en-evidence/SPEC-US-001-reperer-le-curseur-grace-a-un-anneau.md` (état des effets, clics qui traversent) · `aidd_docs/tasks/enregistrer-une-video/SPEC-US-004-enregistrer-l-ecran-avec-les-effets.md` (effets incrustés dans la vidéo) · `aidd_docs/tasks/curseur-en-evidence/SPEC-US-008-assombrir-l-ecran-autour-du-curseur.md` (raccourcis de Wouzz, notification si pris)
- **Remplace ou complète** : aucune

## 2. Périmètre

**Inclus**
- Dessiner un trait à main levée en maintenant le raccourci d'annotation.
- Garder les traits à l'écran après avoir relâché le raccourci.
- Tout effacer d'une touche.
- Les annotations dans la vidéo.

**Hors objectifs** (volontairement exclus)
- Surligneur, texte, flèches, repères numérotés (Optionnel, à créer).
- Choix de la couleur et de l'épaisseur (US-016) ; choix du raccourci (US-018).
- Effacer un seul trait.

## 3. Ce que l'utilisateur voit et fait

| Écran | Qui y accède | Ce qu'on y voit | Ce qu'on y fait | Présentation (choisie par la personne) |
|---|---|---|---|---|
| Les annotations | le créateur (et le spectateur, dans les vidéos) | les traits dessinés, par-dessus toutes les applications ; pendant que le raccourci est maintenu, un curseur de crayon | maintenir le raccourci et tracer ; relâcher ; Échap efface tout | sans objet |

**Maquettes** : sans maquette, suivre ces choix

**Situations à prévoir** : en attente — sans objet · rien à afficher — aucune annotation : Échap agit normalement dans l'application · échec — raccourci déjà pris : une notification le dit une fois au lancement · sur téléphone — sans objet

**Parcours principal**

```mermaid
flowchart LR
    A[Souris normale] -->|raccourci maintenu| B[Mode dessin]
    B -->|tracer| C[Trait à l'écran]
    C -->|raccourci relâché| D[Souris normale, traits visibles]
    D -->|Échap| A
```

## 4. Informations manipulées

### Annotation

| Information | Obligatoire | Règle | Exemple |
|---|---|---|---|
| Tracé | oui | la suite des positions du curseur entre l'appui et le relâchement du bouton gauche | un cercle autour de la cellule F12 |
| Couleur et épaisseur | oui | rouge corail de l'identité (`--rouge-500`), 4 px, liseré sombre ; réglables avec US-016 | rouge corail, 4 px |
| Écran | oui | l'écran où le trait est dessiné | écran principal |

**Qui peut** : consulter le créateur et le spectateur (à l'écran, dans la vidéo) · ajouter le créateur (raccourci maintenu) · modifier — · supprimer le créateur (Échap, tout à la fois)

### Raccourci d'annotation

| Information | Obligatoire | Règle | Exemple |
|---|---|---|---|
| Combinaison | oui | Ctrl + Maj + D, maintenus (modifiable avec US-018) | Ctrl + Maj + D |

## 5. Règles métier

- Tant que le créateur maintient le raccourci d'annotation, la souris dessine au lieu de cliquer ; en le relâchant, la souris redevient normale. — US-010
- Les annotations restent visibles après le relâchement, jusqu'à Échap, qui les efface toutes. — US-010
- Les annotations apparaissent dans la vidéo comme à l'écran. — US-010
- Le raccourci d'annotation est Ctrl + Maj + D, maintenus ; le trait est rouge corail, 4 px. — décidé par vous
- Échap n'est retenu par Wouzz que s'il y a des annotations à l'écran ; sinon il agit normalement dans l'application. — ajout Pulse accepté
- Couper les effets efface les annotations ; le raccourci ne dessine rien tant qu'ils sont coupés. — ajout Pulse accepté
- On peut dessiner sur n'importe quel écran ; un trait reste sur l'écran où il a commencé. — ajout Pulse accepté
- Un raccourci déjà pris par une autre application est signalé une fois, par une notification Windows, au lancement. — ajout Pulse accepté

## 6. Scénarios

```gherkin
# language: fr
Fonctionnalité: Annoter l'écran

  Règle: Tant que le raccourci est maintenu, la souris dessine au lieu de cliquer

    @US-010-1 @manuel
    Exemple: Raccourci maintenu : un cercle tracé autour du total apparaît
      Étant donné les effets activés et Claire dans son classeur « Ventes 2026 »
      Quand Claire maintient Ctrl + Maj + D et trace un cercle autour de la cellule F12
      Alors un cercle rouge corail apparaît autour de la cellule F12
      Et la cellule F12 n'est pas sélectionnée

    @US-010-3 @manuel
    Exemple: Raccourci relâché : le clic atteint Excel et ne dessine rien
      Étant donné Claire a relâché le raccourci d'annotation
      Quand Claire clique sur la cellule B3
      Alors la cellule B3 est sélectionnée
      Et aucun trait n'apparaît

  Règle: Les annotations restent visibles jusqu'à Échap, qui les efface toutes

    @US-010-2 @manuel
    Exemple: Deux traits puis Échap : tout disparaît
      Étant donné un cercle autour de F12 et un trait sous le titre
      Quand Claire presse Échap
      Alors les deux annotations disparaissent

    @US-010-1 @manuel
    Exemple: Raccourci relâché : les traits restent visibles
      Étant donné Claire a tracé un cercle autour de F12
      Quand Claire relâche le raccourci d'annotation et continue d'expliquer
      Alors le cercle reste visible autour de F12

  Règle: Les annotations apparaissent dans la vidéo comme à l'écran

    @US-010-1 @manuel
    Exemple: Annotation pendant un enregistrement : la vidéo la montre
      Étant donné un enregistrement en cours
      Quand Claire entoure la cellule F12, puis presse Échap
      Alors la vidéo montre le cercle autour de F12, puis l'écran sans annotation
    @US-010-2 @manuel
    Exemple: Aucune annotation : Échap ferme la boîte de dialogue d'Excel
      Étant donné aucune annotation à l'écran et la boîte « Format de cellule » ouverte
      Quand Claire presse Échap
      Alors la boîte « Format de cellule » se ferme

    @US-010-2 @manuel
    Exemple: Effets coupés : les annotations disparaissent et le raccourci ne dessine rien
      Étant donné un cercle autour de F12
      Quand Claire coupe les effets depuis l'icône près de l'horloge
      Alors le cercle disparaît
      Et Ctrl + Maj + D maintenu ne dessine rien tant que les effets restent coupés

    @US-010-1 @manuel
    Exemple: Trait sur le second écran : il y reste
      Étant donné un PC relié à deux écrans
      Quand Claire maintient Ctrl + Maj + D et souligne un titre sur le second écran
      Alors le trait apparaît sur le second écran, sous le titre

    @US-010-1 @manuel
    Exemple: Raccourci déjà pris par une autre application : une notification le dit
      Étant donné une autre application qui utilise déjà Ctrl + Maj + D
      Quand Claire lance Wouzz
      Alors une notification Windows dit que le raccourci d'annotation est déjà pris
```

## 7. Données personnelles et accès (obligatoire)

1. **Quelles données personnelles sont nécessaires ?** Aucune. Les traits vivent le temps de leur affichage, sans être gardés.
2. **Qui a le droit de voir quoi ?** Le créateur sur son PC ; les annotations sont visibles de tous ceux qui voient l'écran, et dans les vidéos enregistrées pendant qu'elles sont affichées.
3. **Que vit l'utilisateur qui remplit mal un formulaire ?** Sans objet : aucun formulaire dans cette US.

## 8. Ajouts proposés par Pulse

| Détail | Proposition | Pourquoi ça compte | Décision |
|---|---|---|---|
| Échap | Échap n'est retenu par Wouzz que s'il y a des annotations à l'écran ; sinon il agit normalement dans l'application | Échap ferme souvent une boîte de dialogue : il ne faut pas le voler sans raison | accepté |
| Effets coupés | Couper les effets efface les annotations ; le raccourci ne dessine rien tant qu'ils sont coupés | Un seul geste pour un écran propre, comme pour les autres effets | accepté |
| Plusieurs écrans | On peut dessiner sur n'importe quel écran ; un trait reste sur l'écran où il a commencé | Le créateur montre parfois une fenêtre sur le second écran | accepté |
| Raccourci déjà pris | Une notification Windows le dit une fois au lancement | Comme pour les autres raccourcis de Wouzz | accepté |

## 9. Terminé quand

- Raccourci maintenu, le créateur dessine à la souris un trait visible par-dessus n'importe quelle application.
- Raccourci relâché, les clics atteignent l'application et les traits restent visibles.
- Échap efface toutes les annotations ; la vidéo les montre comme à l'écran.

## 10. Questions en suspens

- aucune
