# Spécification – Wouzz – US-001 Repérer le curseur grâce à un anneau

> Produit par `/pulse:spec` le 2026-12-06 à partir de `US-001-reperer-le-curseur-grace-a-un-anneau.md` (même dossier) et de `docs/prd.md`.
> Une spec par user story. Groupe : Mettre le curseur en évidence (`aidd_docs/tasks/curseur-en-evidence/`) · Plan associé : `PLAN-SPEC-US-001-reperer-le-curseur-grace-a-un-anneau.md` (même dossier).
> La spec décrit **ce que** l'outil doit permettre, du point de vue de l'utilisateur. Le **comment** (pile, stockage, fichiers) est décidé dans le plan.
> Une question sans réponse s'écrit `TBD: <question précise>` à l'endroit concerné. Une spec verrouillée se lit sans se réécrire : un changement passe par une nouvelle US et sa spec.

**Statut** : verrouillée le 2026-12-06

## 1. Intention

- **Ce que l'utilisateur pourra faire** : le créateur voit un anneau entourer en permanence son curseur, sur tous ses écrans, et peut couper ou réactiver les effets depuis l'icône près de l'horloge.
- **User story** : US-001 – Repérer le curseur grâce à un anneau
- **S'appuie sur** : aucune (première spec du projet)
- **Remplace ou complète** : aucune

## 2. Périmètre

**Inclus**
- L'anneau qui entoure le curseur et le suit, sur un ou plusieurs écrans.
- Les clics et la saisie qui passent « à travers » l'anneau, comme s'il n'existait pas.
- L'icône de Wouzz près de l'horloge, et son menu avec « Couper les effets » / « Activer les effets ».

**Hors objectifs** (volontairement exclus)
- Couleur, taille et style de l'anneau réglables (US-016).
- Pulsation de l'anneau (non prévue).
- Enregistrement de l'écran (US-004) ; effets de clic (US-002) ; affichage des touches (US-003).
- Accueil du premier lancement et mémorisation des réglages (US-007).

## 3. Ce que l'utilisateur voit et fait

| Écran | Qui y accède | Ce qu'on y voit | Ce qu'on y fait | Présentation (choisie par la personne) |
|---|---|---|---|---|
| L'anneau autour du curseur | le créateur (et le spectateur, dans les vidéos) | un anneau violet bordé d'un liseré sombre, centré sur le curseur, lisible sur fond clair comme sombre (`docs/design.md` § 9) | rien : il suit le curseur | sans objet |
| L'icône près de l'horloge et son menu | le créateur | l'icône de Wouzz dans la zone de notification ; au clic, un menu court | choisir « Couper les effets » ou « Activer les effets » (un seul des deux, selon l'état) | sans objet |

**Maquettes** : sans maquette, suivre ces choix (apparence de l'anneau fixée par `docs/design.md`)

**Situations à prévoir** : en attente — sans objet · rien à afficher — effets coupés : aucun anneau, l'icône reste près de l'horloge · échec — sans objet · sur téléphone — sans objet (Windows 11 seulement)

**Parcours principal**

```mermaid
flowchart LR
    A[Wouzz lancé, effets actifs] -->|déplace la souris| B[L'anneau suit le curseur]
    B -->|clic sur l'icône près de l'horloge| C[Menu : Couper les effets]
    C -->|Couper les effets| D[Plus d'anneau]
    D -->|Activer les effets| B
```

## 4. Informations manipulées

### État des effets

| Information | Obligatoire | Règle | Exemple |
|---|---|---|---|
| Effets actifs | oui | activés ou coupés ; un seul état à la fois | activés |

**Qui peut** : consulter le créateur (présence de l'anneau, libellé du menu) · ajouter — · modifier le créateur, depuis le menu de l'icône · supprimer —

## 5. Règles métier

- L'anneau suit le curseur sur tous les écrans, sans jamais gêner les clics ni la saisie. — US-001
- Le créateur coupe et réactive les effets depuis le menu de l'icône près de l'horloge. — US-001
- Au lancement de Wouzz, les effets sont activés. — ajout Pulse accepté
- Le menu de l'icône propose aussi « Quitter Wouzz », qui ferme l'outil et retire l'anneau. — ajout Pulse accepté
- L'anneau reste visible au-dessus de toutes les fenêtres, barre des tâches et menu Démarrer compris. — ajout Pulse accepté
- L'anneau disparaît quand Windows masque le curseur, et revient avec lui. — ajout Pulse accepté

## 6. Scénarios

```gherkin
# language: fr
Fonctionnalité: Repérer le curseur grâce à un anneau

  Règle: L'anneau suit le curseur sur tous les écrans

    @US-001-1 @manuel
    Exemple: Claire déplace la souris : l'anneau suit le curseur sans décalage
      Étant donné Wouzz lancé et les effets activés
      Et Claire ouvre son classeur Excel « Ventes 2026 »
      Quand Claire déplace la souris de la cellule A1 à la cellule F12
      Alors un anneau entoure le curseur pendant tout le déplacement, sans retard visible

    @US-001-3 @manuel
    Exemple: Deux écrans : l'anneau passe sur le second écran avec le curseur
      Étant donné un PC relié à deux écrans et les effets activés
      Quand Claire glisse le curseur de l'écran principal vers le second écran
      Alors l'anneau entoure le curseur sur le second écran

    @US-001-1 @manuel
    Exemple: Lancement de Wouzz : l'anneau est là d'emblée
      Étant donné Wouzz fermé
      Quand Claire lance Wouzz
      Alors l'icône apparaît près de l'horloge
      Et un anneau entoure le curseur

    @US-001-1 @manuel
    Exemple: Menu Démarrer ouvert : l'anneau reste visible au-dessus
      Étant donné les effets activés
      Quand Claire ouvre le menu Démarrer et pose le curseur sur « Paramètres »
      Alors l'anneau entoure le curseur, par-dessus le menu Démarrer

    @US-001-1 @manuel
    Exemple: Curseur masqué par Windows : l'anneau disparaît avec lui
      Étant donné les effets activés et une vidéo lue en plein écran dans le lecteur Films et TV
      Quand Windows masque le curseur après quelques secondes sans mouvement
      Alors l'anneau disparaît
      Et il réapparaît dès que Claire bouge la souris

  Règle: L'anneau ne gêne jamais les clics ni la saisie

    @US-001-2 @manuel
    Exemple: Clic sur un bouton sous l'anneau : le clic atteint le bouton
      Étant donné les effets activés et le curseur posé sur le bouton « Insertion » du ruban d'Excel
      Quand Claire clique
      Alors l'onglet « Insertion » s'ouvre comme si l'anneau n'existait pas

    @US-001-2 @manuel
    Exemple: Saisie dans une cellule sous l'anneau : le texte s'écrit normalement
      Étant donné les effets activés et le curseur posé sur la cellule B4
      Quand Claire double-clique sur B4 et tape « 1250 »
      Alors la cellule B4 contient « 1250 »

  Règle: Le créateur coupe et réactive les effets depuis l'icône près de l'horloge

    @US-001-4 @manuel
    Exemple: Couper les effets : l'anneau disparaît
      Étant donné les effets activés
      Quand Claire choisit « Couper les effets » dans le menu de l'icône près de l'horloge
      Alors l'anneau disparaît
      Et le menu propose désormais « Activer les effets »

    @US-001-4 @manuel
    Exemple: Réactiver les effets : l'anneau réapparaît
      Étant donné les effets coupés
      Quand Claire choisit « Activer les effets » dans le menu de l'icône
      Alors l'anneau entoure de nouveau le curseur

    @US-001-4 @manuel
    Exemple: Quitter Wouzz : l'icône et l'anneau disparaissent
      Étant donné les effets activés
      Quand Claire choisit « Quitter Wouzz » dans le menu de l'icône
      Alors l'icône disparaît de la zone de notification
      Et l'anneau disparaît
```

## 7. Données personnelles et accès (obligatoire)

1. **Quelles données personnelles sont nécessaires ?** Aucune. La position du curseur sert seulement à placer l'anneau, sur le PC, sans être gardée.
2. **Qui a le droit de voir quoi ?** Le créateur seul utilise Wouzz sur son PC ; l'anneau est visible de tous ceux qui voient l'écran (et, plus tard, dans les vidéos).
3. **Que vit l'utilisateur qui remplit mal un formulaire ?** Sans objet : aucun formulaire dans cette US.

## 8. Ajouts proposés par Pulse

| Détail | Proposition | Pourquoi ça compte | Décision |
|---|---|---|---|
| Lancement | Au lancement de Wouzz, les effets sont activés | Sans accueil (US-007, plus tard), l'anneau doit être là dès le démarrage | accepté |
| Quitter | Le menu de l'icône propose aussi « Quitter Wouzz » | Sans fenêtre principale, c'est le seul moyen simple de fermer l'outil | accepté |
| Au-dessus de tout | L'anneau reste visible au-dessus de toutes les fenêtres, barre des tâches et menu Démarrer compris | Un anneau qui disparaît derrière le menu Démarrer perd le spectateur | accepté |
| Curseur masqué | L'anneau disparaît quand Windows masque le curseur (vidéo en plein écran, frappe dans certains éditeurs), et revient avec lui | Un anneau autour de rien attire l'œil au mauvais endroit | accepté |

## 9. Terminé quand

- Le créateur voit un anneau entourer son curseur, sur chacun de ses écrans, qui le suit sans retard visible.
- Ses clics et sa saisie fonctionnent sous l'anneau comme sans lui.
- Il coupe et réactive l'anneau depuis le menu de l'icône près de l'horloge.

## 10. Questions en suspens

- aucune
