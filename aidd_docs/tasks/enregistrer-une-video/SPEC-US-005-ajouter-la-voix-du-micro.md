# Spécification – Wouzz – US-005 Ajouter la voix du micro

> Produit par `/pulse:spec` le 2026-12-06 à partir de `US-005-ajouter-la-voix-du-micro.md` (même dossier) et de `docs/prd.md`.
> Une spec par user story. Groupe : Enregistrer une vidéo (`aidd_docs/tasks/enregistrer-une-video/`) · Plan associé : `PLAN-SPEC-US-005-ajouter-la-voix-du-micro.md` (même dossier).
> La spec décrit **ce que** l'outil doit permettre, du point de vue de l'utilisateur. Le **comment** (pile, stockage, fichiers) est décidé dans le plan.
> Une question sans réponse s'écrit `TBD: <question précise>` à l'endroit concerné. Une spec verrouillée se lit sans se réécrire : un changement passe par une nouvelle US et sa spec.

**Statut** : verrouillée le 2026-12-06

## 1. Intention

- **Ce que l'utilisateur pourra faire** : la voix du créateur, captée par le micro par défaut de Windows, s'entend dans la vidéo, synchronisée avec l'image du début à la fin ; sans micro ou sans accès au micro, il est prévenu et sait quoi faire.
- **User story** : US-005 – Ajouter la voix du micro
- **S'appuie sur** : `SPEC-US-004-enregistrer-l-ecran-avec-les-effets.md` (même dossier : démarrage, barre d'enregistrement, vidéo, notifications Windows)
- **Remplace ou complète** : aucune

## 2. Périmètre

**Inclus**
- La voix du micro par défaut de Windows, enregistrée avec l'écran, dans la même vidéo.
- La synchronisation de la voix et de l'image, même sur 30 minutes.
- L'avertissement quand aucun micro n'est branché, avec le choix d'enregistrer sans voix.
- L'explication quand Windows refuse l'accès au micro.

**Hors objectifs** (volontairement exclus)
- Le choix du micro dans les réglages (US-016) : ici, le micro par défaut de Windows.
- Le son du PC (US-014) ; la réduction du bruit (non prévue) ; le réglage du volume.
- La vérification du micro à l'accueil (US-007).

## 3. Ce que l'utilisateur voit et fait

| Écran | Qui y accède | Ce qu'on y voit | Ce qu'on y fait | Présentation (choisie par la personne) |
|---|---|---|---|---|
| L'avertissement « aucun micro » | le créateur, au démarrage d'un enregistrement | une petite fenêtre de Wouzz (jamais dans la vidéo) : « Aucun micro trouvé », et deux choix : « Enregistrer sans voix », « Annuler » | choisir | sans objet |
| L'explication « accès au micro refusé » | le créateur, au démarrage d'un enregistrement | une petite fenêtre de Wouzz : pourquoi la voix ne peut pas être enregistrée, et comment l'autoriser dans les paramètres de confidentialité de Windows | « Ouvrir les paramètres du micro », « Enregistrer sans voix », « Annuler » | sans objet |
| Le voyant du micro | le créateur, pendant l'enregistrement | une icône de micro dans la barre d'enregistrement, barrée si la vidéo est sans voix | rien | sans objet |

**Maquettes** : sans maquette, suivre ces choix

**Situations à prévoir** : en attente — sans objet · rien à afficher — sans objet · échec — aucun micro, accès refusé : avertissement avant le compte à rebours · sur téléphone — sans objet

**Parcours principal**

```mermaid
flowchart LR
    A[Démarrer l'enregistrement] -->|micro disponible| B[Compte à rebours puis REC]
    A -->|aucun micro / accès refusé| C[Avertissement]
    C -->|Enregistrer sans voix| B
    B -->|Arrêter| D[Vidéo avec la voix]
```

## 4. Informations manipulées

### Piste de la voix

| Information | Obligatoire | Règle | Exemple |
|---|---|---|---|
| Son du micro | non (absent si « Enregistrer sans voix ») | micro par défaut de Windows ; dans la même vidéo que l'image | la voix de Claire |
| Décalage avec l'image | oui | imperceptible du début à la fin, même après 30 minutes | 0,02 s à la 30e minute |

**Qui peut** : consulter le créateur (dans sa vidéo) · ajouter le créateur, en enregistrant · modifier — · supprimer le créateur, en supprimant la vidéo

## 5. Règles métier

- 🔒 Le son de la voix reste synchronisé avec l'image du début à la fin de la vidéo, même après 30 minutes. — US-005
- La voix vient du micro par défaut de Windows. — US-005
- Sans micro, le créateur est averti avant l'enregistrement et peut enregistrer sans voix. — US-005
- Accès au micro refusé par Windows : le créateur sait comment l'autoriser. — US-005
- L'avertissement et l'explication s'affichent dans une petite fenêtre de Wouzz, avant le compte à rebours. — décidé par vous
- Micro débranché pendant l'enregistrement : l'image continue, la suite de la vidéo est muette et une notification Windows le signale. — ajout Pulse accepté
- La barre d'enregistrement montre une icône de micro, barrée si la vidéo est sans voix. — ajout Pulse accepté

## 6. Scénarios

```gherkin
# language: fr
Fonctionnalité: Ajouter la voix du micro

  Règle: La voix reste synchronisée avec l'image du début à la fin

    @US-005-1 @manuel
    Exemple: Claire parle en cliquant : sa voix et son clic arrivent au même moment
      Étant donné un micro-casque USB branché, micro par défaut de Windows
      Quand Claire dit « Je clique sur Insertion » au moment où elle clique sur « Insertion », pendant un enregistrement
      Alors dans la vidéo, on entend sa voix au moment où l'onde du clic apparaît

    @US-005-4 @manuel
    Exemple: Enregistrement de 30 minutes : décalage imperceptible à la fin
      Étant donné un micro disponible
      Quand Claire enregistre 30 minutes et dit « top » en cliquant sur une cellule à la 30e minute
      Alors dans la vidéo, le « top » et l'onde du clic arrivent au même moment

    @US-005-1 @manuel
    Exemple: Micro débranché au bout de 2 minutes : la vidéo continue, muette ensuite
      Étant donné un enregistrement en cours avec le micro-casque USB
      Quand Claire débranche le micro-casque à la 2e minute et continue 1 minute
      Alors une notification Windows signale que le micro a été débranché
      Et la vidéo dure environ 3 minutes, avec la voix pendant les 2 premières

    @US-005-1 @manuel
    Exemple: Voyant du micro : barré quand la vidéo est sans voix
      Étant donné un enregistrement démarré avec « Enregistrer sans voix »
      Quand Claire regarde la barre d'enregistrement
      Alors l'icône du micro y est barrée

  Règle: Sans micro, le créateur est averti et peut enregistrer sans voix

    @US-005-2 @manuel
    Exemple: Aucun micro branché : avertissement, puis enregistrement sans voix
      Étant donné aucun micro branché
      Quand Claire choisit « Démarrer l'enregistrement »
      Alors un avertissement « Aucun micro trouvé » propose « Enregistrer sans voix » et « Annuler »
      Et si elle choisit « Enregistrer sans voix », l'enregistrement démarre et la vidéo est muette

    @US-005-2 @manuel
    Exemple: Aucun micro branché, « Annuler » : rien ne démarre
      Étant donné aucun micro branché
      Quand Claire choisit « Annuler » dans l'avertissement
      Alors aucun enregistrement ne démarre et aucune vidéo n'est créée

  Règle: Accès au micro refusé : le créateur sait comment l'autoriser

    @US-005-3 @manuel
    Exemple: Accès au micro refusé dans Windows : explication et lien vers les paramètres
      Étant donné l'accès au micro désactivé pour les applications de bureau dans les paramètres de confidentialité de Windows
      Quand Claire choisit « Démarrer l'enregistrement »
      Alors un message explique que Windows bloque le micro
      Et propose d'ouvrir les paramètres du micro de Windows, ou d'enregistrer sans voix
```

## 7. Données personnelles et accès (obligatoire)

1. **Quelles données personnelles sont nécessaires ?** La voix du créateur, nécessaire pour expliquer le tutoriel. Elle n'est captée que pendant un enregistrement, et seulement dans la vidéo, sur le PC : aucun envoi réseau, aucun fichier son à part.
2. **Qui a le droit de voir quoi ?** Le créateur seul, sur sa session Windows ; il décide lui-même de partager une vidéo.
3. **Que vit l'utilisateur qui remplit mal un formulaire ?** Sans objet : aucun formulaire dans cette US.

## 8. Ajouts proposés par Pulse

| Détail | Proposition | Pourquoi ça compte | Décision |
|---|---|---|---|
| Micro débranché en cours | Si le micro est débranché pendant l'enregistrement, l'image continue, la suite de la vidéo est muette et une notification Windows le signale | Un micro-casque USB qui se débranche ne doit pas faire perdre le tutoriel | accepté |
| Voyant du micro | La barre d'enregistrement montre une icône de micro (barrée si la vidéo est sans voix) | Le créateur sait d'un coup d'œil si sa voix est enregistrée | accepté |

## 9. Terminé quand

- Le créateur parle pendant l'enregistrement : sa voix s'entend dans la vidéo, en même temps que ses gestes, même après 30 minutes.
- Sans micro, il est averti avant de commencer et peut enregistrer sans voix.
- Si Windows bloque le micro, il sait comment l'autoriser.

## 10. Questions en suspens

- aucune
