# Spécification – Wouzz – US-006 Retrouver la vidéo à la fin

> Produit par `/pulse:spec` le 2026-12-06 à partir de `US-006-retrouver-la-video-a-la-fin.md` (même dossier) et de `docs/prd.md`.
> Une spec par user story. Groupe : Enregistrer une vidéo (`aidd_docs/tasks/enregistrer-une-video/`) · Plan associé : `PLAN-SPEC-US-006-retrouver-la-video-a-la-fin.md` (même dossier).
> La spec décrit **ce que** l'outil doit permettre, du point de vue de l'utilisateur. Le **comment** (pile, stockage, fichiers) est décidé dans le plan.
> Une question sans réponse s'écrit `TBD: <question précise>` à l'endroit concerné. Une spec verrouillée se lit sans se réécrire : un changement passe par une nouvelle US et sa spec.

**Statut** : verrouillée le 2026-12-06

## 1. Intention

- **Ce que l'utilisateur pourra faire** : dès l'arrêt d'un enregistrement, le créateur voit sa vidéo dans une fenêtre de fin (nom, durée), l'ouvre, l'affiche dans son dossier ou la renomme, sans jamais perdre ni écraser une vidéo.
- **User story** : US-006 – Retrouver la vidéo à la fin
- **S'appuie sur** : `SPEC-US-004-enregistrer-l-ecran-avec-les-effets.md` (même dossier : vidéo, dossier `Vidéos\Wouzz`, nommage par date et heure sans écrasement)
- **Remplace ou complète** : aucune

## 2. Périmètre

**Inclus**
- La fenêtre de fin d'enregistrement : nom et durée de la vidéo, « Ouvrir », « Afficher dans le dossier », « Renommer ».
- Le renommage, refusé avec un message clair si le nom est déjà pris ou contient des caractères interdits.

**Hors objectifs** (volontairement exclus)
- La lecture intégrée, le montage, le partage en ligne (hors périmètre du PRD).
- Le choix du dossier des vidéos (US-016).
- La suppression de la vidéo depuis Wouzz (non prévue ; l'Explorateur le permet).

## 3. Ce que l'utilisateur voit et fait

| Écran | Qui y accède | Ce qu'on y voit | Ce qu'on y fait | Présentation (choisie par la personne) |
|---|---|---|---|---|
| La fenêtre de fin d'enregistrement | le créateur, à l'arrêt d'un enregistrement | « 2026-12-06 14-32.mp4 · 4 min 12 s » ; « Ouvrir », « Afficher dans le dossier », « Renommer » | ouvrir, afficher dans le dossier, renommer, fermer (« Fermer » ou Échap) | renommage directement dans la fenêtre de fin : le nom devient un champ modifiable |

**Maquettes** : à voir (`/pulse:ui maquettes`) — la fenêtre de fin d'enregistrement

**Situations à prévoir** : en attente — la vidéo se termine d'écrire : « Finalisation de la vidéo… », boutons inactifs · rien à afficher — sans objet · échec — nom refusé : message, ancien nom gardé ; vidéo introuvable (supprimée entre-temps) : message · sur téléphone — sans objet

**Parcours principal**

```mermaid
flowchart LR
    A[Arrêter l'enregistrement] --> B[Fenêtre de fin : nom et durée]
    B -->|Renommer| C[Nouveau nom]
    B -->|Ouvrir| D[Lecteur vidéo de Windows]
    B -->|Afficher dans le dossier| E[Explorateur sur Vidéos\Wouzz]
```

## 4. Informations manipulées

### Vidéo (vue depuis la fenêtre de fin)

| Information | Obligatoire | Règle | Exemple |
|---|---|---|---|
| Nom | oui | sans `\ / : * ? " < > \|`, non vide, unique dans `Vidéos\Wouzz` ; l'extension `.mp4` est gardée | « TCD – épisode 1 » |
| Durée | oui | en minutes et secondes | 4 min 12 s |

**Qui peut** : consulter le créateur · ajouter — (créée par l'enregistrement, US-004) · modifier le créateur, son nom seulement · supprimer —

## 5. Règles métier

- Chaque vidéo est rangée dans `Vidéos\Wouzz`, nommée par sa date et son heure, sans jamais écraser une vidéo existante. — US-006 (appliquée dès la création par US-004)
- 🔒 Un renommage n'écrase jamais une autre vidéo et ne perd jamais la vidéo : en cas de refus, elle garde son ancien nom. — US-006
- Un nom déjà pris ou contenant des caractères interdits est refusé, avec un message qui dit pourquoi. — US-006
- Le renommage se fait directement dans la fenêtre de fin : le nom devient un champ modifiable. — décidé par vous
- Tant que la vidéo se termine d'écrire, la fenêtre affiche « Finalisation de la vidéo… », boutons inactifs. — ajout Pulse accepté
- Une vidéo déplacée ou supprimée entre-temps : « Ouvrir » et « Renommer » le disent clairement. — ajout Pulse accepté
- La fenêtre reste ouverte jusqu'à « Fermer » ou Échap. — ajout Pulse accepté

## 6. Scénarios

```gherkin
# language: fr
Fonctionnalité: Retrouver la vidéo à la fin

  Règle: À l'arrêt, une fenêtre montre la vidéo et permet de l'ouvrir ou de la retrouver

    @US-006-1 @manuel
    Exemple: Arrêt d'un enregistrement de 4 min 12 s : la fenêtre de fin montre son nom et sa durée
      Étant donné un enregistrement démarré le 6 décembre 2026 à 14 h 32
      Quand Claire l'arrête après 4 minutes 12 secondes
      Alors une fenêtre affiche « 2026-12-06 14-32.mp4 · 4 min 12 s »
      Et propose « Ouvrir », « Afficher dans le dossier » et « Renommer »

    @US-006-1 @manuel
    Exemple: « Ouvrir » : la vidéo se lit dans le lecteur de Windows
      Étant donné la fenêtre de fin de « 2026-12-06 14-32.mp4 »
      Quand Claire clique sur « Ouvrir »
      Alors la vidéo se lit dans le lecteur vidéo par défaut de Windows

    @US-006-1 @manuel
    Exemple: « Afficher dans le dossier » : l'Explorateur montre la vidéo sélectionnée
      Étant donné la fenêtre de fin de « 2026-12-06 14-32.mp4 »
      Quand Claire clique sur « Afficher dans le dossier »
      Alors l'Explorateur s'ouvre sur `Vidéos\Wouzz`, la vidéo sélectionnée

    @US-006-1 @manuel
    Exemple: Vidéo encore en finalisation : boutons inactifs
      Étant donné Claire vient d'arrêter un enregistrement de 30 minutes
      Quand la fenêtre de fin s'affiche alors que la vidéo se termine d'écrire
      Alors elle affiche « Finalisation de la vidéo… » et ses boutons sont inactifs
      Et ils deviennent actifs dès que la vidéo est prête

    @US-006-1 @integration
    Exemple: Vidéo supprimée entre-temps : « Ouvrir » le dit clairement
      Étant donné la fenêtre de fin de « 2026-12-06 14-32.mp4 »
      Et la vidéo supprimée depuis l'Explorateur
      Quand Claire clique sur « Ouvrir »
      Alors un message explique que la vidéo est introuvable dans `Vidéos\Wouzz`

  Règle: Un renommage n'écrase jamais une vidéo et ne la perd jamais

    @US-006-2 @integration
    Exemple: Renommer en « TCD – épisode 1 » : le fichier porte le nouveau nom
      Étant donné la vidéo « 2026-12-06 14-32.mp4 » dans `Vidéos\Wouzz`
      Quand Claire la renomme « TCD – épisode 1 »
      Alors le fichier s'appelle « TCD – épisode 1.mp4 »
      Et « 2026-12-06 14-32.mp4 » n'existe plus

    @US-006-3 @integration
    Exemple: Nom déjà pris : refusé, la vidéo garde son ancien nom
      Étant donné les vidéos « 2026-12-06 14-32.mp4 » et « TCD – épisode 1.mp4 » dans `Vidéos\Wouzz`
      Quand Claire renomme « 2026-12-06 14-32.mp4 » en « TCD – épisode 1 »
      Alors un message explique que ce nom est déjà pris
      Et les deux vidéos sont intactes, sous leurs noms d'origine

    @US-006-3 @integration
    Plan du scénario: Nom avec un caractère interdit : refusé, ancien nom gardé
      Étant donné la vidéo « 2026-12-06 14-32.mp4 » dans `Vidéos\Wouzz`
      Quand Claire la renomme « <nom> »
      Alors un message explique que les caractères \ / : * ? " < > | sont interdits
      Et la vidéo garde le nom « 2026-12-06 14-32.mp4 »

      Exemples:
        | nom              |
        | TCD : épisode 1  |
        | Ventes/2026      |
        | Pourquoi ?       |

    @US-006-3 @integration
    Exemple: Nom vide : refusé, ancien nom gardé
      Étant donné la vidéo « 2026-12-06 14-32.mp4 »
      Quand Claire efface le nom et valide
      Alors un message demande un nom
      Et la vidéo garde le nom « 2026-12-06 14-32.mp4 »
```

## 7. Données personnelles et accès (obligatoire)

1. **Quelles données personnelles sont nécessaires ?** Aucune de plus que la vidéo de US-004 ; le nom choisi par le créateur reste sur son PC.
2. **Qui a le droit de voir quoi ?** Le créateur seul, sur sa session Windows.
3. **Que vit l'utilisateur qui remplit mal un formulaire ?** Un nom vide, déjà pris ou avec un caractère interdit : un message clair sous le champ dit pourquoi, la vidéo garde son ancien nom, le champ reste ouvert pour corriger.

## 8. Ajouts proposés par Pulse

| Détail | Proposition | Pourquoi ça compte | Décision |
|---|---|---|---|
| Finalisation | Tant que la vidéo se termine d'écrire, la fenêtre affiche « Finalisation de la vidéo… », boutons inactifs | Ouvrir une vidéo pas encore finie donnerait un fichier illisible | accepté |
| Vidéo introuvable | Si la vidéo a été déplacée ou supprimée entre-temps, « Ouvrir » et « Renommer » le disent clairement | Évite une erreur incompréhensible | accepté |
| Fermeture | La fenêtre se ferme avec « Fermer » ou Échap, et reste ouverte tant qu'on ne la ferme pas | Le créateur la retrouve après avoir vérifié sa vidéo | accepté |

## 9. Terminé quand

- À l'arrêt d'un enregistrement, le créateur voit le nom et la durée de sa vidéo, l'ouvre ou la retrouve dans son dossier en un clic.
- Il renomme sa vidéo ; un nom refusé lui est expliqué et la vidéo garde son ancien nom.
- Aucune vidéo n'est jamais écrasée ni perdue.

## 10. Questions en suspens

- aucune
