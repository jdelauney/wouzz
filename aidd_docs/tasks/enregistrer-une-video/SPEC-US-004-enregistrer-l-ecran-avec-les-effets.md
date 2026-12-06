# Spécification – Wouzz – US-004 Enregistrer l'écran avec les effets

> Produit par `/pulse:spec` le 2026-12-06 à partir de `US-004-enregistrer-l-ecran-avec-les-effets.md` (même dossier) et de `docs/prd.md`.
> Une spec par user story. Groupe : Enregistrer une vidéo (`aidd_docs/tasks/enregistrer-une-video/`) · Plan associé : `PLAN-SPEC-US-004-enregistrer-l-ecran-avec-les-effets.md` (même dossier).
> La spec décrit **ce que** l'outil doit permettre, du point de vue de l'utilisateur. Le **comment** (pile, stockage, fichiers) est décidé dans le plan.
> Une question sans réponse s'écrit `TBD: <question précise>` à l'endroit concerné. Une spec verrouillée se lit sans se réécrire : un changement passe par une nouvelle US et sa spec.

**Statut** : verrouillée le 2026-12-06

## 1. Intention

- **Ce que l'utilisateur pourra faire** : le créateur démarre un enregistrement en un clic depuis l'icône près de l'horloge, l'arrête depuis une barre flottante, et obtient une vidéo MP4 en 1080p de son écran, effets compris, sans aucune fenêtre de contrôle de Wouzz.
- **User story** : US-004 – Enregistrer l'écran avec les effets
- **S'appuie sur** : `SPEC-US-001-reperer-le-curseur-grace-a-un-anneau.md` (anneau, icône et son menu), `SPEC-US-002-voir-chaque-clic.md` (effets de clic), `SPEC-US-003-afficher-les-touches-pressees.md` (affichage des touches) — dossier `aidd_docs/tasks/curseur-en-evidence/`
- **Remplace ou complète** : aucune

## 2. Périmètre

**Inclus**
- « Démarrer l'enregistrement » dans le menu de l'icône, un compte à rebours de 3 secondes, puis l'enregistrement de l'écran où se trouve le curseur.
- La barre d'enregistrement : voyant, « REC », chrono, bouton « Arrêter ».
- Une vidéo MP4 en 1080p, à 30 images par seconde, avec l'anneau, les effets de clic et l'affichage des touches, sans aucune fenêtre de contrôle.
- L'arrêt propre quand le disque se remplit, la vidéo déjà enregistrée étant gardée.

**Hors objectifs** (volontairement exclus)
- Le son : micro (US-005), son du PC (US-014).
- La pause (US-015) ; le choix de la qualité (US-024) ; le choix d'une fenêtre ou d'une zone précise (non prévu).
- La fenêtre de fin d'enregistrement, avec « Ouvrir » et « Renommer » (US-006) : ici, la vidéo se retrouve dans `Vidéos\Wouzz`.
- Les raccourcis personnalisés (US-018).

## 3. Ce que l'utilisateur voit et fait

| Écran | Qui y accède | Ce qu'on y voit | Ce qu'on y fait | Présentation (choisie par la personne) |
|---|---|---|---|---|
| Le menu de l'icône près de l'horloge | le créateur | « Démarrer l'enregistrement » en tête du menu, remplacé par « Arrêter l'enregistrement » pendant l'enregistrement (US-001 pour le reste) | démarrer, arrêter | sans objet |
| Le compte à rebours | le créateur | « 3 », « 2 », « 1 » au centre de l'écran qui va être enregistré | attendre | sans objet |
| La barre d'enregistrement | le créateur (jamais dans la vidéo) | un voyant violet qui pulse lentement, « REC », le chrono « 00:00 » en chasse fixe, un bouton « Arrêter » (`docs/design.md` § 9) ; en haut au centre de l'écran enregistré, déplaçable à la souris | arrêter ; la déplacer | sans objet |
| Le message d'arrêt pour disque plein | le créateur | une notification Windows : pourquoi l'enregistrement s'est arrêté (ou n'a pas démarré), et où se trouve la vidéo gardée | la lire | sans objet |

**Maquettes** : à voir (`/pulse:ui maquettes`) — la barre d'enregistrement

**Situations à prévoir** : en attente — le compte à rebours, puis la barre qui compte · rien à afficher — sans objet · échec — disque plein : arrêt, vidéo gardée, message · sur téléphone — sans objet

**Parcours principal**

```mermaid
flowchart LR
    A[Menu de l'icône] -->|Démarrer l'enregistrement| B[Compte à rebours 3 s]
    B --> C[Barre REC 00:00]
    C -->|Arrêter| D[Vidéo MP4 dans Vidéos\Wouzz]
```

## 4. Informations manipulées

### Vidéo

| Information | Obligatoire | Règle | Exemple |
|---|---|---|---|
| Fichier | oui | MP4, rangé dans `Vidéos\Wouzz` | `Vidéos\Wouzz\2026-12-06 14-32.mp4` |
| Nom | oui | date et heure du démarrage, `AAAA-MM-JJ HH-MM` ; jamais d'écrasement d'une vidéo existante (règle de US-006, appliquée dès la création du fichier) | `2026-12-06 14-32.mp4` |
| Image | oui | l'écran où se trouvait le curseur au démarrage, en 1080p, 30 images par seconde, effets et curseur compris, sans fenêtre de contrôle | 1920 × 1080 |
| Durée | oui | du premier instant après le compte à rebours jusqu'à « Arrêter » | 4 min 12 s |

**Qui peut** : consulter le créateur (fichier dans son dossier Vidéos) · ajouter le créateur, en enregistrant · modifier — (aucune modification par Wouzz après l'arrêt) · supprimer le créateur, hors de Wouzz (Explorateur)

### État de l'enregistrement

| Information | Obligatoire | Règle | Exemple |
|---|---|---|---|
| État | oui | prêt, compte à rebours, en cours, arrêt | en cours |
| Chrono | oui | minutes et secondes écoulées depuis la fin du compte à rebours | 04:12 |

**Qui peut** : consulter le créateur (barre) · modifier le créateur (démarrer, arrêter) · ajouter — · supprimer —

## 5. Règles métier

- La vidéo montre exactement ce que voit le créateur, effets compris (anneau, clics, touches), mais jamais les fenêtres de contrôle de Wouzz (icône et son menu, barre d'enregistrement, réglages, accueil, fin d'enregistrement). — US-004
- L'écran enregistré est celui où se trouve le curseur au démarrage. — US-004
- La vidéo est un MP4 en 1080p à 30 images par seconde. — US-004, brief (réglages par défaut)
- 🔒 Quand l'espace disque manque, l'enregistrement s'arrête et tout ce qui a été enregistré jusque-là reste lisible dans la vidéo gardée. — US-004
- Chaque vidéo est rangée dans `Vidéos\Wouzz`, nommée par sa date et son heure, sans jamais écraser une vidéo existante. — US-006 (appliquée dès la création du fichier)
- La barre d'enregistrement s'affiche en haut au centre de l'écran enregistré et se déplace à la souris. — décidé par vous
- Le message « disque plein » est une notification Windows. — décidé par vous
- Pendant l'enregistrement, le menu de l'icône propose « Arrêter l'enregistrement ». — ajout Pulse accepté
- Ctrl + Maj + R démarre l'enregistrement, et l'arrête s'il est en cours. — ajout Pulse accepté
- « Quitter Wouzz » pendant un enregistrement l'arrête d'abord et garde la vidéo. — ajout Pulse accepté
- Si l'espace libre est déjà insuffisant au démarrage, l'enregistrement ne démarre pas et une notification l'explique. — ajout Pulse accepté
- Un écran qui n'est pas en 16:9 garde ses proportions dans la vidéo, à 1080 pixels de haut. — ajout Pulse accepté

## 6. Scénarios

```gherkin
# language: fr
Fonctionnalité: Enregistrer l'écran avec les effets

  Règle: La vidéo montre l'écran et les effets, jamais les fenêtres de contrôle

    @US-004-1 @manuel
    Exemple: Enregistrement de 4 minutes : une vidéo MP4 en 1080p avec l'anneau, les clics et les touches
      Étant donné les effets activés
      Quand Claire choisit « Démarrer l'enregistrement », montre son tableau croisé pendant 4 minutes avec des clics et Ctrl + T, puis clique sur « Arrêter »
      Alors une vidéo MP4 en 1080p d'environ 4 minutes se trouve dans `Vidéos\Wouzz`
      Et on y voit l'anneau, les ondes des clics et « Ctrl + T »

    @US-004-2 @manuel
    Exemple: Barre d'enregistrement et menu de l'icône ouverts pendant l'enregistrement : absents de la vidéo
      Étant donné un enregistrement en cours
      Quand Claire ouvre le menu de l'icône près de l'horloge, le referme, et que la barre d'enregistrement reste affichée
      Alors la vidéo ne montre ni la barre, ni le menu
      Mais elle montre l'anneau et les clics

    @US-004-1 @manuel
    Exemple: Compte à rebours : il n'apparaît pas dans la vidéo
      Étant donné les effets activés
      Quand Claire choisit « Démarrer l'enregistrement »
      Alors « 3 », « 2 », « 1 » s'affichent, puis la barre montre « REC 00:00 »
      Et la vidéo commence après le « 1 »

  Règle: L'écran enregistré est celui où se trouve le curseur au démarrage

    @US-004-4 @manuel
    Exemple: Deux écrans, curseur sur le second : c'est le second écran qui est enregistré
      Étant donné un PC relié à deux écrans et le curseur sur le second écran
      Quand Claire démarre un enregistrement depuis l'icône
      Alors la vidéo montre le second écran

    @US-004-1 @manuel
    Exemple: Écran de 1920 × 1200 : la vidéo garde ses proportions
      Étant donné un écran de 1920 × 1200
      Quand Claire enregistre 10 secondes
      Alors la vidéo mesure 1728 × 1080, sans image déformée ni coupée

  Règle: Le créateur démarre et arrête d'un clic ou d'un raccourci

    @US-004-1 @manuel
    Exemple: Ctrl + Maj + R : démarre, puis arrête l'enregistrement
      Étant donné les effets activés et aucun enregistrement en cours
      Quand Claire presse Ctrl + Maj + R, attend 10 secondes, puis presse de nouveau Ctrl + Maj + R
      Alors une vidéo d'environ 10 secondes se trouve dans `Vidéos\Wouzz`

    @US-004-1 @manuel
    Exemple: Arrêt depuis le menu de l'icône
      Étant donné un enregistrement en cours
      Quand Claire choisit « Arrêter l'enregistrement » dans le menu de l'icône
      Alors l'enregistrement s'arrête et la vidéo se trouve dans `Vidéos\Wouzz`

    @US-004-1 @manuel
    Exemple: Quitter Wouzz pendant un enregistrement : la vidéo est gardée
      Étant donné un enregistrement en cours depuis 1 minute
      Quand Claire choisit « Quitter Wouzz »
      Alors la vidéo d'environ 1 minute se trouve dans `Vidéos\Wouzz` et se lit jusqu'au bout

  Règle: Quand l'espace disque manque, l'enregistrement s'arrête et la vidéo déjà enregistrée est gardée

    @US-004-3 @integration
    Exemple: Disque plein après 3 minutes : arrêt, vidéo de 3 minutes lisible, message
      Étant donné un enregistrement en cours depuis 3 minutes
      Quand l'espace libre du disque devient insuffisant
      Alors l'enregistrement s'arrête
      Et la vidéo des 3 premières minutes est gardée dans `Vidéos\Wouzz` et se lit jusqu'au bout
      Et une notification Windows explique que le disque est plein

    @US-004-3 @integration
    Exemple: Disque déjà plein au démarrage : l'enregistrement ne démarre pas
      Étant donné un disque dont l'espace libre est déjà insuffisant
      Quand Claire choisit « Démarrer l'enregistrement »
      Alors aucun enregistrement ne démarre et aucune vidéo n'est créée
      Et une notification Windows explique que le disque est plein

  Règle: Chaque vidéo est rangée dans Vidéos\Wouzz, nommée par sa date et son heure, sans écraser une vidéo existante

    @US-004-1 @integration
    Exemple: Démarrage le 6 décembre 2026 à 14 h 32 : vidéo « 2026-12-06 14-32.mp4 »
      Étant donné nous sommes le 6 décembre 2026 à 14 h 32
      Quand Claire démarre puis arrête un enregistrement
      Alors la vidéo « Vidéos\Wouzz\2026-12-06 14-32.mp4 » existe

    @US-004-1 @integration
    Exemple: Deux enregistrements dans la même minute : le premier n'est pas écrasé
      Étant donné la vidéo « 2026-12-06 14-32.mp4 » déjà dans `Vidéos\Wouzz`
      Quand Claire démarre puis arrête un nouvel enregistrement à 14 h 32
      Alors « 2026-12-06 14-32.mp4 » est intacte
      Et la nouvelle vidéo porte un autre nom, « 2026-12-06 14-32 (2).mp4 »
```

## 7. Données personnelles et accès (obligatoire)

1. **Quelles données personnelles sont nécessaires ?** L'image de l'écran du créateur, qui peut montrer des informations personnelles : elle est nécessaire, c'est la vidéo. Seul l'écran du curseur est enregistré (pas les autres écrans). La vidéo reste sur le PC, dans `Vidéos\Wouzz` : aucun envoi réseau.
2. **Qui a le droit de voir quoi ?** Le créateur seul, sur sa session Windows ; il décide lui-même de partager une vidéo, hors de Wouzz.
3. **Que vit l'utilisateur qui remplit mal un formulaire ?** Sans objet : aucun formulaire dans cette US.

## 8. Ajouts proposés par Pulse

| Détail | Proposition | Pourquoi ça compte | Décision |
|---|---|---|---|
| Arrêter depuis le menu | Pendant l'enregistrement, le menu de l'icône propose « Arrêter l'enregistrement » à la place de « Démarrer » | Un second moyen d'arrêter si la barre est hors de vue | accepté |
| Raccourci | Un raccourci démarre et arrête l'enregistrement : Ctrl + Maj + R | « Prêt en un clic ou un raccourci » (PRD § 4) | accepté |
| Quitter pendant l'enregistrement | « Quitter Wouzz » pendant un enregistrement l'arrête d'abord et garde la vidéo | Aucune vidéo perdue par un mauvais clic | accepté |
| Disque déjà plein | Si l'espace libre est déjà insuffisant au démarrage, l'enregistrement ne démarre pas et un message l'explique | Évite une vidéo vide de quelques secondes | accepté |
| Proportions | Un écran qui n'est pas en 16:9 (1920 × 1200, ultra-large) garde ses proportions, à 1080 pixels de haut | Une image déformée ou coupée rendrait le tutoriel faux | accepté |

## 9. Terminé quand

- Le créateur démarre un enregistrement d'un clic, voit la barre compter, l'arrête, et trouve sa vidéo MP4 dans `Vidéos\Wouzz`.
- La vidéo montre son écran avec l'anneau, les clics et les touches, sans aucune fenêtre de contrôle de Wouzz.
- Un disque plein arrête l'enregistrement sans perdre ce qui a été enregistré, avec un message clair.

## 10. Questions en suspens

- aucune
