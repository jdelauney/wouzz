# Spécification – Wouzz – US-008 Assombrir l'écran autour du curseur (projecteur)

> Produit par `/pulse:spec` le 2026-12-07 à partir de `US-008-assombrir-l-ecran-autour-du-curseur.md` (même dossier) et de `docs/prd.md`.
> Une spec par user story. Groupe : Mettre le curseur en évidence (`aidd_docs/tasks/curseur-en-evidence/`) · Plan associé : `PLAN-SPEC-US-008-assombrir-l-ecran-autour-du-curseur.md` (même dossier).
> La spec décrit **ce que** l'outil doit permettre, du point de vue de l'utilisateur. Le **comment** (pile, stockage, fichiers) est décidé dans le plan.
> Une question sans réponse s'écrit `TBD: <question précise>` à l'endroit concerné. Une spec verrouillée se lit sans se réécrire : un changement passe par une nouvelle US et sa spec.

**Statut** : verrouillée le 2026-12-07

## 1. Intention

- **Ce que l'utilisateur pourra faire** : d'un raccourci, le créateur assombrit tout l'écran sauf un cercle lumineux autour du curseur, qui le suit, pour concentrer le regard du spectateur ; le même raccourci rend l'écran normal.
- **User story** : US-008 – Assombrir l'écran autour du curseur (projecteur)
- **S'appuie sur** : `aidd_docs/tasks/curseur-en-evidence/SPEC-US-001-reperer-le-curseur-grace-a-un-anneau.md` (anneau, état des effets, clics qui traversent) · `aidd_docs/tasks/enregistrer-une-video/SPEC-US-004-enregistrer-l-ecran-avec-les-effets.md` (effets incrustés dans la vidéo, raccourci Ctrl + Maj + R)
- **Remplace ou complète** : aucune

## 2. Périmètre

**Inclus**
- Allumer et éteindre le projecteur par un raccourci clavier, à tout moment, pendant un enregistrement comme en dehors.
- Un cercle lumineux autour du curseur, qui suit la souris ; le reste de l'écran assombri.
- Des clics qui atteignent toujours l'application sous l'effet, dans la zone assombrie comme dans le cercle.
- Le projecteur visible dans la vidéo quand il est allumé pendant un enregistrement.

**Hors objectifs** (volontairement exclus)
- Formes barre horizontale et barre verticale, taille du cercle et intensité de l'assombrissement réglables (US-016).
- Interrupteur du projecteur dans le panneau de l'icône (US-028).
- Choix du raccourci (US-018).
- Mode Focus, qui assombrit tout sauf la fenêtre active (US-020).

## 3. Ce que l'utilisateur voit et fait

| Écran | Qui y accède | Ce qu'on y voit | Ce qu'on y fait | Présentation (choisie par la personne) |
|---|---|---|---|---|
| Le projecteur | le créateur (et le spectateur, dans les vidéos) | l'écran assombri, sauf un cercle net autour du curseur ; l'anneau reste visible au centre | le raccourci l'allume et l'éteint ; la souris déplace le cercle | sans objet |

**Maquettes** : sans maquette, suivre ces choix (effets à l'écran décrits par `docs/design.md` § 9)

**Situations à prévoir** : en attente — sans objet · rien à afficher — effets coupés : le raccourci n'allume rien · échec — raccourci déjà pris par une autre application : une notification Windows le dit une fois au lancement · sur téléphone — sans objet

**Parcours principal**

```mermaid
flowchart LR
    A[Écran normal] -->|raccourci| B[Écran assombri, cercle autour du curseur]
    B -->|souris déplacée| B
    B -->|raccourci| A
```

## 4. Informations manipulées

### État du projecteur

| Information | Obligatoire | Règle | Exemple |
|---|---|---|---|
| Allumé | oui | allumé ou éteint ; éteint au lancement de Wouzz | allumé |
| Raccourci | oui | Ctrl + Maj + S par défaut (modifiable avec US-018) | Ctrl + Maj + S |

**Qui peut** : consulter le créateur et le spectateur (l'effet à l'écran) · ajouter — · modifier le créateur (le raccourci l'allume ou l'éteint) · supprimer —

## 5. Règles métier

- Le projecteur s'allume et s'éteint par un raccourci, sans interrompre l'enregistrement. — US-008
- Le cercle suit le curseur ; tout le reste est assombri. — US-008
- Les clics atteignent toujours l'application sous l'effet. — US-008
- Le raccourci par défaut est Ctrl + Maj + S. — décidé par vous
- Le projecteur est toujours éteint au lancement de Wouzz. — ajout Pulse accepté
- Couper les effets éteint aussi le projecteur ; le raccourci n'allume rien tant qu'ils sont coupés. — ajout Pulse accepté
- Avec plusieurs écrans, tous sont assombris ; seul le cercle autour du curseur reste clair. — ajout Pulse accepté
- Le projecteur apparaît et disparaît par un fondu bref (environ 0,2 s). — ajout Pulse accepté
- Un raccourci déjà pris par une autre application est signalé une fois, par une notification Windows, au lancement. — ajout Pulse accepté

## 6. Scénarios

```gherkin
# language: fr
Fonctionnalité: Assombrir l'écran autour du curseur (projecteur)

  Règle: Le projecteur s'allume et s'éteint par un raccourci, sans interrompre l'enregistrement

    @US-008-1 @manuel
    Exemple: Raccourci pressé : l'écran s'assombrit sauf autour du curseur
      Étant donné les effets activés et Claire dans son classeur « Ventes 2026 »
      Quand Claire presse Ctrl + Maj + S
      Alors tout l'écran s'assombrit, sauf un cercle lumineux autour du curseur

    @US-008-2 @manuel
    Exemple: Raccourci pressé une seconde fois : l'écran redevient normal
      Étant donné le projecteur allumé
      Quand Claire presse à nouveau le raccourci du projecteur
      Alors l'écran redevient normal

    @US-008-1 @manuel
    Exemple: Projecteur allumé pendant un enregistrement : il apparaît dans la vidéo, l'enregistrement continue
      Étant donné un enregistrement en cours
      Quand Claire allume le projecteur, montre le bouton « Actualiser » puis l'éteint
      Alors l'enregistrement continue sans interruption
      Et la vidéo montre l'écran assombri autour du bouton « Actualiser », puis l'écran normal

  Règle: Le cercle suit le curseur ; tout le reste est assombri

    @US-008-1 @manuel
    Exemple: Souris déplacée : le cercle suit le curseur
      Étant donné le projecteur allumé
      Quand Claire déplace le curseur vers le ruban d'Excel
      Alors le cercle lumineux suit le curseur jusqu'au ruban

  Règle: Les clics atteignent toujours l'application sous l'effet

    @US-008-3 @manuel
    Exemple: Clic dans la zone assombrie : il atteint l'application
      Étant donné le projecteur allumé
      Quand Claire clique sur l'onglet « Données » d'Excel, dans la zone assombrie
      Alors l'onglet « Données » s'ouvre

    @US-008-3 @manuel
    Exemple: Projecteur allumé avec deux écrans : le second écran est aussi assombri
      Étant donné un PC relié à deux écrans et le projecteur allumé
      Quand Claire place le curseur sur l'écran principal
      Alors le second écran est assombri en entier

  Règle: Le projecteur suit l'état des effets et démarre éteint

    @US-008-2 @manuel
    Exemple: Effets coupés : le projecteur s'éteint et le raccourci n'allume rien
      Étant donné le projecteur allumé
      Quand Claire coupe les effets depuis l'icône près de l'horloge
      Alors l'écran redevient normal
      Et Ctrl + Maj + S n'allume plus le projecteur tant que les effets restent coupés

    @US-008-1 @manuel
    Exemple: Wouzz relancé : le projecteur est éteint
      Étant donné le projecteur allumé quand Claire a quitté Wouzz
      Quand Claire relance Wouzz
      Alors l'écran est normal, sans projecteur

    @US-008-1 @manuel
    Exemple: Raccourci déjà pris par une autre application : une notification le dit
      Étant donné une autre application qui utilise déjà Ctrl + Maj + S
      Quand Claire lance Wouzz
      Alors une notification Windows dit que le raccourci du projecteur est déjà pris
```

## 7. Données personnelles et accès (obligatoire)

1. **Quelles données personnelles sont nécessaires ?** Aucune. La position du curseur sert seulement à dessiner le cercle, sans être gardée.
2. **Qui a le droit de voir quoi ?** Le créateur sur son PC ; l'effet est visible de tous ceux qui voient l'écran, et dans les vidéos enregistrées pendant qu'il est allumé.
3. **Que vit l'utilisateur qui remplit mal un formulaire ?** Sans objet : aucun formulaire dans cette US.

## 8. Ajouts proposés par Pulse

| Détail | Proposition | Pourquoi ça compte | Décision |
|---|---|---|---|
| Au lancement | Le projecteur est toujours éteint au lancement de Wouzz | Ne pas démarrer sur un écran noir sans comprendre pourquoi | accepté |
| Effets coupés | Couper les effets éteint aussi le projecteur, et le raccourci n'allume rien tant qu'ils sont coupés | Un seul geste pour un écran propre, comme pour l'anneau et les clics | accepté |
| Plusieurs écrans | Tous les écrans sont assombris ; seul le cercle autour du curseur reste clair | Le spectateur ne voit qu'un écran, mais le créateur garde une seule règle | accepté |
| Apparition | Un fondu bref (environ 0,2 s) à l'allumage et à l'extinction | Un écran qui passe au noir d'un coup surprend le spectateur | accepté |
| Raccourci déjà pris | Si le raccourci est déjà pris par une autre application, une notification Windows le dit au lancement | Sinon le créateur presse le raccourci sans rien comprendre | accepté |

## 9. Terminé quand

- Un raccourci assombrit tout l'écran sauf un cercle autour du curseur, qui le suit ; le même raccourci rend l'écran normal.
- Les clics fonctionnent dans la zone assombrie comme sans Wouzz.
- Un enregistrement continue sans interruption, et la vidéo montre le projecteur quand il est allumé.

## 10. Questions en suspens

- aucune
