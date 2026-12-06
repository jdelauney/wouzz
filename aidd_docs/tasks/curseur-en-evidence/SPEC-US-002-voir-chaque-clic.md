# Spécification – Wouzz – US-002 Voir chaque clic

> Produit par `/pulse:spec` le 2026-12-06 à partir de `US-002-voir-chaque-clic.md` (même dossier) et de `docs/prd.md`.
> Une spec par user story. Groupe : Mettre le curseur en évidence (`aidd_docs/tasks/curseur-en-evidence/`) · Plan associé : `PLAN-SPEC-US-002-voir-chaque-clic.md` (même dossier).
> La spec décrit **ce que** l'outil doit permettre, du point de vue de l'utilisateur. Le **comment** (pile, stockage, fichiers) est décidé dans le plan.
> Une question sans réponse s'écrit `TBD: <question précise>` à l'endroit concerné. Une spec verrouillée se lit sans se réécrire : un changement passe par une nouvelle US et sa spec.

**Statut** : verrouillée le 2026-12-06

## 1. Intention

- **Ce que l'utilisateur pourra faire** : chaque clic du créateur est marqué à l'écran par un effet de clic bref, différent pour le clic gauche et le clic droit, pour que le spectateur voie où et comment il clique.
- **User story** : US-002 – Voir chaque clic
- **S'appuie sur** : `aidd_docs/tasks/curseur-en-evidence/SPEC-US-001-reperer-le-curseur-grace-a-un-anneau.md` (anneau, état des effets, icône près de l'horloge)
- **Remplace ou complète** : aucune

## 2. Périmètre

**Inclus**
- Un effet de clic à l'endroit exact de chaque clic gauche et de chaque clic droit.
- Deux effets qui se distinguent l'un de l'autre.
- Des clics qui atteignent toujours l'application visée, double-clic compris.

**Hors objectifs** (volontairement exclus)
- Sons de clic (US-022).
- Choix des styles et des couleurs des effets (US-016).
- Zoom automatique au clic (US-025).

## 3. Ce que l'utilisateur voit et fait

| Écran | Qui y accède | Ce qu'on y voit | Ce qu'on y fait | Présentation (choisie par la personne) |
|---|---|---|---|---|
| L'effet de clic | le créateur (et le spectateur, dans les vidéos) | une onde qui part de l'endroit du clic et s'efface en moins d'une seconde ; pour le clic gauche, une onde violette ; pour le clic droit, une onde ambre à double cercle | rien : il apparaît à chaque clic | sans objet |

**Maquettes** : sans maquette, suivre ces choix (effets à l'écran décrits par `docs/design.md` § 9)

**Situations à prévoir** : en attente — sans objet · rien à afficher — effets coupés depuis l'icône : aucun effet de clic · échec — sans objet · sur téléphone — sans objet

**Parcours principal**

```mermaid
flowchart LR
    A[Effets actifs] -->|clic gauche| B[Onde du clic gauche]
    A -->|clic droit| C[Effet du clic droit]
    B -->|moins d'une seconde| A
    C -->|moins d'une seconde| A
```

## 4. Informations manipulées

### Clic

| Information | Obligatoire | Règle | Exemple |
|---|---|---|---|
| Type de clic | oui | gauche ou droit | droit |
| Endroit | oui | position du curseur au moment du clic, sur n'importe quel écran | cellule C7 d'Excel |

**Qui peut** : consulter le créateur et le spectateur (l'effet à l'écran) · ajouter — (chaque clic produit son effet, rien n'est gardé) · modifier — · supprimer —

## 5. Règles métier

- Le clic gauche et le clic droit ont deux effets distincts, brefs, à l'endroit exact du clic. — US-002
- Les clics atteignent toujours l'application visée, comme si l'effet n'existait pas. — US-002
- Le clic gauche fait une onde violette ; le clic droit, une onde ambre à double cercle (différente par la couleur et par la forme). — décidé par vous
- « Couper les effets » coupe aussi les effets de clic. — ajout Pulse accepté
- Un clic maintenu (glisser-déposer, sélection) montre son effet à l'appui seulement. — ajout Pulse accepté
- Le clic de la molette ne montre aucun effet. — ajout Pulse accepté

## 6. Scénarios

```gherkin
# language: fr
Fonctionnalité: Voir chaque clic

  Règle: Le clic gauche et le clic droit ont deux effets distincts, brefs, à l'endroit exact du clic

    @US-002-1 @manuel
    Exemple: Clic gauche sur une cellule : une onde apparaît puis s'efface en moins d'une seconde
      Étant donné les effets activés
      Quand Claire fait un clic gauche sur la cellule C7 de son classeur « Ventes 2026 »
      Alors une onde apparaît sous le curseur, sur la cellule C7
      Et elle disparaît en moins d'une seconde

    @US-002-2 @manuel
    Exemple: Clic droit sur une cellule : l'effet se distingue de celui du clic gauche
      Étant donné les effets activés
      Quand Claire fait un clic droit sur la cellule C7 pour ouvrir « Format de cellule »
      Alors une onde ambre à double cercle apparaît sous le curseur, différente de l'onde violette du clic gauche
      Et le menu contextuel d'Excel s'ouvre normalement

    @US-002-1 @manuel
    Exemple: Clic sur le second écran : l'onde apparaît sur cet écran
      Étant donné un PC relié à deux écrans et les effets activés
      Quand Claire clique sur un bouton du second écran
      Alors l'onde apparaît à l'endroit du clic, sur le second écran

  Règle: Les clics atteignent toujours l'application visée

    @US-002-3 @manuel
    Exemple: Double-clic sur un fichier : deux ondes, et le fichier s'ouvre
      Étant donné les effets activés et l'Explorateur ouvert sur le dossier « Documents »
      Quand Claire double-clique sur « Budget.xlsx »
      Alors deux ondes apparaissent, une par clic
      Et le classeur « Budget.xlsx » s'ouvre

    @US-002-1 @manuel
    Exemple: Effets coupés : aucun effet de clic
      Étant donné les effets coupés depuis l'icône près de l'horloge
      Quand Claire fait un clic gauche sur la cellule C7
      Alors aucune onde n'apparaît

    @US-002-3 @manuel
    Exemple: Glisser-déposer d'un fichier : une seule onde, à l'appui
      Étant donné les effets activés et l'Explorateur ouvert sur le dossier « Documents »
      Quand Claire fait glisser « Budget.xlsx » vers le dossier « Archives »
      Alors une seule onde apparaît, là où Claire a appuyé
      Et le fichier est déplacé dans « Archives »

    @US-002-1 @manuel
    Exemple: Clic de la molette : aucun effet
      Étant donné les effets activés et le navigateur ouvert
      Quand Claire clique avec la molette sur un lien
      Alors aucune onde n'apparaît
      Et le lien s'ouvre dans un nouvel onglet
```

## 7. Données personnelles et accès (obligatoire)

1. **Quelles données personnelles sont nécessaires ?** Aucune. Le type et l'endroit du clic servent seulement à dessiner l'effet, sans être gardés.
2. **Qui a le droit de voir quoi ?** Le créateur sur son PC ; l'effet est visible de tous ceux qui voient l'écran (et, plus tard, dans les vidéos).
3. **Que vit l'utilisateur qui remplit mal un formulaire ?** Sans objet : aucun formulaire dans cette US.

## 8. Ajouts proposés par Pulse

| Détail | Proposition | Pourquoi ça compte | Décision |
|---|---|---|---|
| Effets coupés | « Couper les effets » (US-001) coupe aussi les effets de clic | Un seul geste pour un écran propre | accepté |
| Clic maintenu | Un clic maintenu (glisser-déposer, sélection) montre l'effet à l'appui seulement | Un effet répété pendant le glisser masquerait ce qu'on déplace | accepté |
| Clic du milieu | Le clic de la molette ne montre aucun effet | Rare dans un tutoriel ; l'US ne parle que des clics gauche et droit | accepté |

## 9. Terminé quand

- Chaque clic gauche du créateur est marqué par une onde à l'endroit exact du clic, qui s'efface en moins d'une seconde.
- Un clic droit montre un effet que le spectateur distingue au premier coup d'œil.
- Les clics et les double-clics fonctionnent dans l'application visée comme sans Wouzz.

## 10. Questions en suspens

- aucune
