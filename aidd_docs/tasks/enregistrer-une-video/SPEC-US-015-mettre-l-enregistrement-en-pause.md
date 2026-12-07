# Spécification – Wouzz – US-015 Mettre l'enregistrement en pause

> Produit par `/pulse:spec` le 2026-12-07 à partir de `US-015-mettre-l-enregistrement-en-pause.md` (même dossier) et de `docs/prd.md`.
> Une spec par user story. Groupe : Enregistrer une vidéo (`aidd_docs/tasks/enregistrer-une-video/`) · Plan associé : `PLAN-SPEC-US-015-mettre-l-enregistrement-en-pause.md` (même dossier).
> La spec décrit **ce que** l'outil doit permettre, du point de vue de l'utilisateur. Le **comment** (pile, stockage, fichiers) est décidé dans le plan.
> Une question sans réponse s'écrit `TBD: <question précise>` à l'endroit concerné. Une spec verrouillée se lit sans se réécrire : un changement passe par une nouvelle US et sa spec.

**Statut** : verrouillée le 2026-12-07

## 1. Intention

- **Ce que l'utilisateur pourra faire** : depuis la barre d'enregistrement, le créateur met l'enregistrement en pause pour préparer l'étape suivante, puis le reprend ; la vidéo passe directement d'avant la pause à après, sans rien de l'entre-deux, ni image ni son.
- **User story** : US-015 – Mettre l'enregistrement en pause
- **S'appuie sur** : `SPEC-US-004-enregistrer-l-ecran-avec-les-effets.md` (même dossier : barre d'enregistrement, chrono, « Arrêter », menu de l'icône, Ctrl + Maj + R) · `SPEC-US-005-ajouter-la-voix-du-micro.md` (voix synchronisée) · `SPEC-US-014-ajouter-le-son-du-pc.md` (son du PC) · `SPEC-US-006-retrouver-la-video-a-la-fin.md` (fenêtre de fin)
- **Remplace ou complète** : aucune

## 2. Périmètre

**Inclus**
- Un bouton « Pause » dans la barre d'enregistrement, qui devient « Reprendre » pendant la pause.
- Rien de la pause dans la vidéo, ni image, ni voix, ni son du PC.
- L'état « En pause » clairement visible, chrono figé.
- « Arrêter » pendant la pause : la vidéo contient ce qui précède la pause.

**Hors objectifs** (volontairement exclus)
- Raccourci de pause personnalisable (US-018).
- Couper un passage après coup (montage) : non prévu.

## 3. Ce que l'utilisateur voit et fait

| Écran | Qui y accède | Ce qu'on y voit | Ce qu'on y fait | Présentation (choisie par la personne) |
|---|---|---|---|---|
| La barre d'enregistrement (US-004), enrichie | le créateur (jamais dans la vidéo) | en cours : voyant violet qui pulse, « REC », chrono, bouton « Pause », micro, « Arrêter » ; en pause : voyant ambre fixe, « PAUSE », chrono figé, bouton « Reprendre » | mettre en pause, reprendre, arrêter | sans objet |

**Maquettes** : sans maquette, suivre ces choix (le bouton « Pause » reprend le style du bouton « Arrêter » de la pilule retenue : `docs/design/maquettes/US-004-enregistrer-l-ecran-avec-les-effets/retenue/`)

**Situations à prévoir** : en attente — sans objet · rien à afficher — sans objet · échec — sans objet · sur téléphone — sans objet

**Parcours principal**

```mermaid
flowchart LR
    A[REC, chrono qui avance] -->|Pause| B[PAUSE, chrono figé]
    B -->|Reprendre| A
    B -->|Arrêter| C[Vidéo : ce qui précède la pause]
    A -->|Arrêter| D[Vidéo complète, sans les pauses]
```

## 4. Informations manipulées

### Enregistrement

| Information | Obligatoire | Règle | Exemple |
|---|---|---|---|
| État | oui | en cours ou en pause | en pause |
| Chrono | oui | durée enregistrée, pauses non comptées ; figé pendant la pause | 03:40 |
| Durée de la vidéo | oui | égale au chrono à l'arrêt (pauses retirées) | 3 min 40 s |

**Qui peut** : consulter le créateur (barre) · modifier le créateur (pause, reprendre, arrêter) · ajouter — · supprimer —

## 5. Règles métier

- Rien de ce qui se passe pendant la pause n'apparaît dans la vidéo, ni image ni son. — US-015
- 🔒 La durée de la vidéo est égale au temps enregistré hors pauses, et le son reste synchronisé avec l'image après chaque reprise. — US-015
- En pause, le chrono est figé et l'état « En pause » est clairement visible. — US-015
- « Arrêter » pendant la pause crée la vidéo avec ce qui précède la pause. — US-015
- Pendant un enregistrement, le menu de l'icône propose aussi « Mettre en pause » ou « Reprendre ». — ajout Pulse accepté
- Pendant la pause, Ctrl + Maj + R arrête l'enregistrement, comme « Arrêter ». — ajout Pulse accepté
- « Reprendre » lance un compte à rebours de 3 secondes, comme au démarrage, absent de la vidéo. — ajout Pulse accepté

## 6. Scénarios

```gherkin
# language: fr
Fonctionnalité: Mettre l'enregistrement en pause

  Règle: Rien de ce qui se passe pendant la pause n'apparaît dans la vidéo

    @US-015-1 @manuel
    Exemple: Pause pendant l'ouverture d'un classeur : la vidéo passe directement au classeur ouvert
      Étant donné un enregistrement en cours sur le classeur « Ventes 2026 »
      Quand Claire clique sur « Pause », ouvre le classeur « Budget 2027 » qui met 20 secondes à charger, puis clique sur « Reprendre »
      Alors la vidéo passe directement de « Ventes 2026 » à « Budget 2027 » déjà ouvert
      Et on n'entend rien de ce que Claire a dit pendant la pause

  Règle: La durée de la vidéo est égale au temps enregistré hors pauses, et le son reste synchronisé

    @US-015-1 @manuel
    Exemple: 2 minutes, 1 minute de pause, 1 minute : la vidéo dure 3 minutes, voix calée
      Étant donné un enregistrement en cours
      Quand Claire enregistre 2 minutes, met en pause 1 minute, puis enregistre encore 1 minute en parlant
      Alors la vidéo dure 3 minutes
      Et sa voix reste calée sur ses gestes après la reprise

  Règle: En pause, le chrono est figé et l'état est clairement visible

    @US-015-3 @manuel
    Exemple: Pause à 03:40 : la barre montre « PAUSE » et le chrono reste à 03:40
      Étant donné un enregistrement en cours, chrono à 03:40
      Quand Claire clique sur « Pause » et attend 30 secondes
      Alors la barre montre « PAUSE » avec un voyant ambre fixe
      Et le chrono reste à 03:40

  Règle: « Arrêter » pendant la pause crée la vidéo avec ce qui précède la pause

    @US-015-2 @manuel
    Exemple: Arrêter pendant la pause : la vidéo s'arrête à l'instant de la pause
      Étant donné un enregistrement mis en pause à 03:40
      Quand Claire clique sur « Arrêter »
      Alors la fenêtre de fin montre une vidéo de 3 min 40 s
  Règle: La pause se pilote aussi depuis l'icône et le raccourci

    @US-015-1 @manuel
    Exemple: Barre cachée : la pause se fait depuis le menu de l'icône
      Étant donné un enregistrement en cours, la barre cachée sous une fenêtre
      Quand Claire choisit « Mettre en pause » dans le menu de l'icône
      Alors la barre montre « PAUSE »
      Et le menu propose « Reprendre »

    @US-015-2 @manuel
    Exemple: Ctrl + Maj + R pendant la pause : l'enregistrement s'arrête
      Étant donné un enregistrement mis en pause à 03:40
      Quand Claire presse Ctrl + Maj + R
      Alors la fenêtre de fin montre une vidéo de 3 min 40 s

    @US-015-1 @manuel
    Exemple: Reprendre : un compte à rebours de 3 secondes, absent de la vidéo
      Étant donné un enregistrement en pause
      Quand Claire clique sur « Reprendre »
      Alors un compte à rebours « 3 », « 2 », « 1 » s'affiche
      Et la vidéo reprend après le « 1 », sans le compte à rebours
```

## 7. Données personnelles et accès (obligatoire)

1. **Quelles données personnelles sont nécessaires ?** Aucune de plus que la vidéo. La pause protège même la vie privée : rien de ce qui se passe pendant elle n'est capté dans la vidéo.
2. **Qui a le droit de voir quoi ?** Le créateur seul, sur son PC ; la barre n'apparaît jamais dans la vidéo.
3. **Que vit l'utilisateur qui remplit mal un formulaire ?** Sans objet : aucun formulaire dans cette US.

## 8. Ajouts proposés par Pulse

| Détail | Proposition | Pourquoi ça compte | Décision |
|---|---|---|---|
| Menu de l'icône | « Mettre en pause » / « Reprendre » aussi dans le menu de l'icône pendant un enregistrement | La barre peut être cachée sous une fenêtre ou sur un autre écran | accepté |
| Ctrl + Maj + R en pause | Ctrl + Maj + R pendant la pause arrête l'enregistrement, comme « Arrêter » | Le raccourci garde un seul sens : démarrer ou arrêter | accepté |
| Reprise | Reprendre lance un compte à rebours de 3 secondes, comme au démarrage | Le temps de replacer la souris et de reprendre son souffle | accepté |

## 9. Terminé quand

- « Pause » puis « Reprendre » : la vidéo ne contient rien de l'entre-deux, ni image ni son, et reste synchronisée.
- En pause, la barre montre clairement « PAUSE » et le chrono figé.
- « Arrêter » pendant la pause donne une vidéo de ce qui précède la pause.

## 10. Questions en suspens

- aucune
