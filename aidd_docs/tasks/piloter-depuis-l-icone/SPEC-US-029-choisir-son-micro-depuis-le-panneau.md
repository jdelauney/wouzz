# Spécification – Wouzz – US-029 Choisir son micro depuis le panneau

> Produit par `/pulse:spec` le 2026-12-07 à partir de `US-029-choisir-son-micro-depuis-le-panneau.md` (même dossier) et de `docs/prd.md`.
> Une spec par user story. Groupe : Piloter depuis l'icône (`aidd_docs/tasks/piloter-depuis-l-icone/`) · Plan associé : `PLAN-SPEC-US-029-choisir-son-micro-depuis-le-panneau.md` (même dossier).
> La spec décrit **ce que** l'outil doit permettre, du point de vue de l'utilisateur. Le **comment** (pile, stockage, fichiers) est décidé dans le plan.
> Une question sans réponse s'écrit `TBD: <question précise>` à l'endroit concerné. Une spec verrouillée se lit sans se réécrire : un changement passe par une nouvelle US et sa spec.

**Statut** : verrouillée le 2026-12-07

## 1. Intention

- **Ce que l'utilisateur pourra faire** : dans le panneau de l'icône, le créateur choisit le micro qui enregistre sa voix, parmi ceux branchés ; le choix est gardé et vaut dès l'enregistrement suivant.
- **User story** : US-029 – Choisir son micro depuis le panneau
- **S'appuie sur** : `SPEC-US-027-ouvrir-le-panneau-de-l-icone.md` (même dossier : panneau) · `aidd_docs/tasks/enregistrer-une-video/SPEC-US-005-ajouter-la-voix-du-micro.md` (voix, avertissement « aucun micro », « Enregistrer sans voix », accès refusé)
- **Remplace ou complète** : complète `aidd_docs/tasks/enregistrer-une-video/SPEC-US-005-ajouter-la-voix-du-micro.md` (micro par défaut de Windows ⇒ micro choisi)

## 2. Périmètre

**Inclus**
- Voir les micros branchés dans le panneau et en choisir un.
- Le choix gardé d'un lancement à l'autre.
- Un choix fait pendant un enregistrement vaut pour le suivant.
- Micro choisi absent : micro par défaut de Windows, et un message.
- Aucun micro : « Aucun micro trouvé », enregistrement sans voix possible.

**Hors objectifs** (volontairement exclus)
- Le son du PC (US-014).
- Le volume ou le gain du micro.

## 3. Ce que l'utilisateur voit et fait

| Écran | Qui y accède | Ce qu'on y voit | Ce qu'on y fait | Présentation (choisie par la personne) |
|---|---|---|---|---|
| Le panneau de l'icône | le créateur (jamais dans la vidéo) | une ligne « Micro » avec le micro choisi et une petite jauge de son niveau ; la liste des micros branchés, « Micro par défaut de Windows » en premier, tenue à jour ; « au prochain enregistrement » si le choix change pendant un enregistrement ; « Aucun micro trouvé » sans micro | choisir un micro | liste déroulante (le panneau reste compact) |
| Le message « micro absent » | le créateur (jamais dans la vidéo) | une notification Windows au démarrage de l'enregistrement, qui ne l'attend pas : « « Rode NT-USB » est introuvable : la voix est enregistrée avec le micro par défaut de Windows. » | — | sans objet |

**Maquettes** : sans maquette, suivre ces choix

**Situations à prévoir** : en attente — sans objet · rien à afficher — aucun micro : « Aucun micro trouvé » ; l'enregistrement sans voix passe par l'avertissement de US-005 · échec — micro choisi débranché : micro par défaut de Windows et message ; accès au micro refusé : explication de US-005 · sur téléphone — sans objet

## 4. Informations manipulées

### Micro choisi

| Information | Obligatoire | Règle | Exemple |
|---|---|---|---|
| Micro | oui | « Micro par défaut de Windows » (au départ) ou un micro branché ; gardé d'un lancement à l'autre | « Rode NT-USB » (fictif) |
| Niveau | panneau ouvert | jauge du son capté par le micro choisi, jamais enregistré | moyen |
| Nom affiché | oui | le nom donné par Windows | « Microphone (Rode NT-USB) » |

**Qui peut** : consulter le créateur · ajouter — · modifier le créateur · supprimer —

## 5. Règles métier

- Le micro choisi enregistre la voix de l'enregistrement suivant. — US-029
- Un micro choisi pendant un enregistrement s'applique au suivant ; la voix en cours ne change pas, et le panneau indique « au prochain enregistrement ». — US-029
- Le micro choisi est gardé à la relance ; s'il manque, Wouzz prend le micro par défaut de Windows et prévient. — US-029
- Sans micro, le panneau dit « Aucun micro trouvé » et l'enregistrement sans voix reste possible. — US-029
- Le choix se fait dans une liste déroulante. — décidé par vous
- Micro choisi absent : une notification Windows prévient au démarrage, sans retenir l'enregistrement. — décidé par vous
- « Micro par défaut de Windows » est le premier choix de la liste, et le choix de départ ; il suit le réglage de Windows. — ajout Pulse accepté
- Panneau ouvert, une petite jauge montre le niveau du micro choisi ; le micro n'est écouté que panneau ouvert, rien n'est gardé. — ajout Pulse accepté
- Un micro branché ou débranché panneau ouvert apparaît ou disparaît aussitôt de la liste. — ajout Pulse accepté

## 6. Scénarios

```gherkin
# language: fr
Fonctionnalité: Choisir son micro depuis le panneau

  Règle: Le micro choisi enregistre la voix

    @US-029-1 @manuel
    Exemple: « Rode NT-USB » choisi : la vidéo contient la voix captée par ce micro
      Étant donné le micro de la webcam et « Rode NT-USB » branchés
      Quand Clara choisit « Rode NT-USB » dans le panneau puis enregistre
      Alors la vidéo contient sa voix captée par « Rode NT-USB »

    @US-029-1 @manuel
    Exemple: Wouzz relancé : « Rode NT-USB » toujours choisi
      Étant donné « Rode NT-USB » choisi
      Quand Clara relance Wouzz et ouvre le panneau
      Alors le micro choisi est « Rode NT-USB »

    @US-029-1 @manuel
    Exemple: Premier lancement : « Micro par défaut de Windows » choisi
      Étant donné Wouzz jamais réglé
      Quand Clara ouvre le panneau
      Alors le micro choisi est « Micro par défaut de Windows », en tête de la liste

    @US-029-1 @manuel
    Exemple: Clara parle, panneau ouvert : la jauge bouge
      Étant donné « Rode NT-USB » choisi et le panneau ouvert
      Quand Clara parle dans « Rode NT-USB »
      Alors la jauge du micro bouge

    @US-029-1 @manuel
    Exemple: Micro USB branché panneau ouvert : il apparaît aussitôt
      Étant donné le panneau ouvert avec seulement le micro de la webcam
      Quand Clara branche « Rode NT-USB »
      Alors « Rode NT-USB » apparaît dans la liste sans rouvrir le panneau

  Règle: Un choix fait pendant un enregistrement vaut pour le suivant

    @US-029-2 @manuel
    Exemple: Micro changé en cours d'enregistrement : « au prochain enregistrement »
      Étant donné un enregistrement en cours avec le micro de la webcam
      Quand Clara choisit « Rode NT-USB » dans le panneau
      Alors le panneau indique « au prochain enregistrement »
      Et la voix en cours continue sur le micro de la webcam

  Règle: Micro choisi absent : micro par défaut de Windows, et un message

    @US-029-3 @manuel
    Exemple: « Rode NT-USB » débranché : enregistrement avec le micro par défaut, Clara prévenue
      Étant donné « Rode NT-USB » choisi puis débranché
      Quand Clara lance un enregistrement
      Alors la voix est captée par le micro par défaut de Windows
      Et une notification Windows dit que « Rode NT-USB » est introuvable

  Règle: Sans micro, « Aucun micro trouvé »

    @US-029-4 @manuel
    Exemple: Aucun micro branché : « Aucun micro trouvé » dans le panneau
      Étant donné aucun micro branché
      Quand Clara ouvre le panneau
      Alors elle lit « Aucun micro trouvé »
      Et elle peut enregistrer sans voix
```

## 7. Données personnelles et accès (obligatoire)

1. **Quelles données personnelles sont nécessaires ?** Aucune nouvelle : le nom du micro choisi, gardé sur le PC ; la voix reste réglée par US-005.
2. **Qui a le droit de voir quoi ?** Le créateur sur son PC ; le panneau n'apparaît jamais dans les vidéos.
3. **Que vit l'utilisateur qui remplit mal un formulaire ?** Sans objet : aucun formulaire dans cette US.

## 8. Ajouts proposés par Pulse

| Détail | Proposition | Pourquoi ça compte | Décision |
|---|---|---|---|
| Défaut de Windows | Un premier choix « Micro par défaut de Windows », qui suit le réglage de Windows | Le comportement d'aujourd'hui reste disponible, d'un clic | accepté |
| Niveau | Une petite jauge du niveau du micro choisi, panneau ouvert | On voit tout de suite que c'est le bon micro, avant d'enregistrer | accepté |
| Liste à jour | Un micro branché ou débranché panneau ouvert apparaît ou disparaît aussitôt de la liste | Pas besoin de rouvrir le panneau | accepté |

## 9. Terminé quand

- Le créateur choisit un micro dans le panneau ; la vidéo suivante contient sa voix captée par ce micro, et le choix est gardé à la relance.
- Un choix fait pendant un enregistrement vaut pour le suivant, et le panneau le dit.
- Micro choisi absent : enregistrement avec le micro par défaut de Windows, et un message ; aucun micro : « Aucun micro trouvé ».

## 10. Questions en suspens

- aucune
