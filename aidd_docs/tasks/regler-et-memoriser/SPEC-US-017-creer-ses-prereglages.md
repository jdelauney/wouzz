# Spécification – Wouzz – US-017 Créer ses préréglages

> Produit par `/pulse:spec` le 2026-12-07 à partir de `US-017-creer-ses-prereglages.md` (même dossier) et de `docs/prd.md`.
> Une spec par user story. Groupe : Régler et mémoriser (`aidd_docs/tasks/regler-et-memoriser/`) · Plan associé : `PLAN-SPEC-US-017-creer-ses-prereglages.md` (même dossier).
> La spec décrit **ce que** l'outil doit permettre, du point de vue de l'utilisateur. Le **comment** (pile, stockage, fichiers) est décidé dans le plan.
> Une question sans réponse s'écrit `TBD: <question précise>` à l'endroit concerné. Une spec verrouillée se lit sans se réécrire : un changement passe par une nouvelle US et sa spec.

**Statut** : verrouillée le 2026-12-07

## 1. Intention

- **Ce que l'utilisateur pourra faire** : le créateur enregistre ses réglages du moment sous un nom (« Formation en salle »), puis passe d'un préréglage à l'autre en un clic dans le panneau de l'icône, où le préréglage actif est toujours visible en tête.
- **User story** : US-017 – Créer ses préréglages
- **S'appuie sur** : `SPEC-US-016-regler-chaque-effet.md` (même dossier : fenêtre Réglages, réglages d'apparence, « Rétablir ») · `aidd_docs/tasks/piloter-depuis-l-icone/SPEC-US-027-ouvrir-le-panneau-de-l-icone.md` (préréglage actif en tête du panneau) · `aidd_docs/tasks/piloter-depuis-l-icone/SPEC-US-028-couper-un-effet-a-la-fois.md` (interrupteurs par effet ; à la relance, le préréglage actif décide) · `aidd_docs/tasks/demarrer-sans-configuration/SPEC-US-007-demarrer-avec-le-prereglage-tutoriel.md` (« Tutoriel »)
- **Remplace ou complète** : complète `SPEC-US-027-ouvrir-le-panneau-de-l-icone.md` (le préréglage en tête du panneau devient un choix)

## 2. Périmètre

**Inclus**
- Enregistrer les réglages du moment sous un nom.
- Voir la liste des préréglages ; en supprimer un (sauf « Tutoriel »).
- Choisir un préréglage dans le panneau : tous ses réglages s'appliquent aussitôt.
- Un message pour un nom vide ou déjà pris, sans rien écraser.

**Hors objectifs** (volontairement exclus)
- Importer ou exporter des préréglages.
- Un raccourci par préréglage.
- Les raccourcis eux-mêmes (US-018), communs à tous les préréglages.

## 3. Ce que l'utilisateur voit et fait

| Écran | Qui y accède | Ce qu'on y voit | Ce qu'on y fait | Présentation (choisie par la personne) |
|---|---|---|---|---|
| La liste des préréglages | le créateur (jamais dans la vidéo) | une rubrique « Préréglages » en tête de la fenêtre Réglages : la liste, le préréglage actif marqué (« (modifié) » si un réglage a changé depuis) | enregistrer les réglages du moment sous un nom, choisir, mettre à jour, renommer, supprimer | liste simple ; création directement dans la liste (champ « Nom » et « Enregistrer mes réglages ») ; renommage dans la liste ; suppression avec confirmation qui nomme le préréglage |
| Le choix dans le panneau | le créateur | en tête du panneau, le préréglage actif, suivi de « (modifié) » si un réglage a changé depuis ; la liste des préréglages | choisir un préréglage | liste déroulante, comme le micro (US-029) |

**Maquettes** : sans maquette, suivre ces choix

**Situations à prévoir** : en attente — sans objet (le changement est immédiat) · rien à afficher — seul « Tutoriel » existe : la liste le montre, avec l'invitation à enregistrer ses réglages · échec — nom vide ou déjà pris : message, rien d'écrasé ; écriture impossible (disque plein) : message, préréglage non créé · sur téléphone — sans objet

**Parcours principal**

```mermaid
flowchart LR
    A[Réglages modifiés] -->|enregistrer sous « Formation en salle »| B[Préréglage dans la liste et le panneau]
    B -->|choisir « Tutoriel » dans le panneau| C[Réglages du Tutoriel appliqués aussitôt]
```

## 4. Informations manipulées

### Préréglage

| Information | Obligatoire | Règle | Exemple |
|---|---|---|---|
| Nom | oui | 1 à 40 caractères, espaces du début et de la fin retirés ; unique sans tenir compte des majuscules | « Formation en salle » |
| Contenu | oui | les cinq interrupteurs d'effet, les réglages d'apparence de US-016 (sauf le dossier des vidéos et la caméra utilisée), le son du PC et les sous-titres ; le micro choisi reste commun | projecteur et zoom, sans caméra |
| Actif | oui | un seul préréglage actif à la fois ; gardé à la relance | « Formation en salle » |
| Nombre | oui | 20 préréglages au plus, « Tutoriel » compris | 3 |

**Qui peut** : consulter le créateur · ajouter le créateur · modifier le créateur (« Mettre à jour », renommer), sauf « Tutoriel » · supprimer le créateur, sauf « Tutoriel »

## 5. Règles métier

- Un préréglage porte un nom unique ; le préréglage « Tutoriel » ne peut pas être supprimé. — US-017
- Un préréglage enregistré apparaît dans la liste et dans le panneau de l'icône. — US-017
- Choisir un préréglage applique aussitôt tous ses réglages. — US-017
- Un nom vide ou déjà pris est refusé avec un message ; rien n'est écrasé. — US-017
- Un préréglage contient les cinq interrupteurs d'effet, les réglages d'apparence (sauf dossier des vidéos et caméra utilisée), le son du PC et les sous-titres ; le micro choisi reste commun. — décidé par vous
- La liste des préréglages est une rubrique « Préréglages » en tête de la fenêtre Réglages ; la suppression demande une confirmation qui nomme le préréglage. — décidé par vous
- Un nom a de 1 à 40 caractères, sans espaces au début ni à la fin, et reste unique sans tenir compte des majuscules. — décidé par vous
- Un réglage changé après le choix d'un préréglage ajoute « (modifié) » à son nom ; « Mettre à jour » l'enregistre dans ce préréglage, sauf « Tutoriel ». — ajout Pulse accepté
- Un préréglage se renomme (sauf « Tutoriel »), avec les mêmes règles de nom. — ajout Pulse accepté
- 20 préréglages au plus, « Tutoriel » compris. — ajout Pulse accepté

## 6. Scénarios

```gherkin
# language: fr
Fonctionnalité: Créer ses préréglages

  Règle: Un préréglage enregistré apparaît dans la liste et le panneau

    @US-017-1 @manuel
    Exemple: Réglages enregistrés sous « Formation en salle » : il apparaît partout
      Étant donné le projecteur et le zoom réglés, la bulle caméra coupée
      Quand Karim enregistre ses réglages sous « Formation en salle »
      Alors « Formation en salle » apparaît dans la liste des préréglages et dans le panneau de l'icône

  Règle: Choisir un préréglage applique tous ses réglages aussitôt

    @US-017-2 @manuel
    Exemple: « Tutoriel » choisi dans le panneau : les effets changent aussitôt
      Étant donné « Formation en salle » actif
      Quand Karim choisit « Tutoriel » dans le panneau de l'icône
      Alors l'anneau, les effets de clic et l'affichage des touches du « Tutoriel » reviennent aussitôt

  Règle: Un nom vide ou déjà pris est refusé, rien n'est écrasé

    @US-017-3 @manuel
    Plan du scénario: Nom refusé : un message, rien d'écrasé
      Étant donné « Formation en salle » déjà enregistré
      Quand Karim enregistre ses réglages sous <nom>
      Alors un message explique <raison>
      Et « Formation en salle » garde ses réglages

      Exemples:
        | nom                    | raison                     |
        | « »                    | qu'il faut un nom          |
        | « Formation en salle » | que ce nom est déjà pris   |
        | « Tutoriel »           | que ce nom est déjà pris   |
        | « formation en salle » | que ce nom est déjà pris   |
        | 41 caractères          | que le nom est trop long   |

    @US-017-3 @manuel
    Exemple: « Tutoriel » ne peut pas être supprimé
      Étant donné la liste des préréglages
      Quand Karim veut supprimer « Tutoriel »
      Alors rien ne le permet

    @US-017-3 @manuel
    Exemple: 20 préréglages : le 21e est refusé
      Étant donné 20 préréglages enregistrés
      Quand Karim enregistre ses réglages sous « Atelier »
      Alors un message dit que 20 préréglages au plus sont possibles

  Règle: Un préréglage modifié se signale et se met à jour, se renomme et se supprime

    @US-017-2 @manuel
    Exemple: Anneau changé après le choix : « Formation en salle (modifié) »
      Étant donné « Formation en salle » actif
      Quand Karim change la couleur de l'anneau
      Alors le panneau affiche « Formation en salle (modifié) »

    @US-017-2 @manuel
    Exemple: « Mettre à jour » : le préréglage garde la nouvelle couleur
      Étant donné « Formation en salle (modifié) »
      Quand Karim clique sur « Mettre à jour »
      Alors « (modifié) » disparaît et « Formation en salle » garde la nouvelle couleur

    @US-017-1 @manuel
    Exemple: « Formation en salle » renommé « Formation » : le panneau suit
      Étant donné « Formation en salle » dans la liste
      Quand Karim le renomme « Formation »
      Alors « Formation » apparaît dans la liste et dans le panneau

    @US-017-1 @manuel
    Exemple: Suppression confirmée : le préréglage disparaît
      Étant donné « Formation » dans la liste
      Quand Karim le supprime et confirme « Supprimer le préréglage Formation ? »
      Alors « Formation » disparaît de la liste et du panneau

    @US-017-2 @manuel
    Exemple: Wouzz relancé : le préréglage actif est gardé
      Étant donné « Formation en salle » actif
      Quand Karim relance Wouzz
      Alors le panneau montre « Formation en salle » en tête, avec ses effets
```

## 7. Données personnelles et accès (obligatoire)

1. **Quelles données personnelles sont nécessaires ?** Aucune : des noms de préréglage choisis par le créateur et des réglages, gardés sur le PC.
2. **Qui a le droit de voir quoi ?** Le créateur sur son PC ; ni la liste ni le panneau n'apparaissent dans les vidéos.
3. **Que vit l'utilisateur qui remplit mal un formulaire ?** Nom vide, trop long ou déjà pris : un message clair à côté du champ, rien n'est enregistré ni écrasé, ce qu'il a tapé reste dans le champ.

## 8. Ajouts proposés par Pulse

| Détail | Proposition | Pourquoi ça compte | Décision |
|---|---|---|---|
| Préréglage modifié | Un réglage changé après avoir choisi un préréglage ajoute « (modifié) » à son nom dans le panneau, et « Mettre à jour » l'enregistre dans ce préréglage | On sait toujours si ce qu'on voit est bien le préréglage annoncé | accepté |
| Renommer | Renommer un préréglage (sauf « Tutoriel »), mêmes règles que le nom | Corriger une faute sans tout refaire | accepté |
| Limite | 20 préréglages au plus | Le panneau reste lisible | accepté |

## 9. Terminé quand

- Le créateur enregistre ses réglages sous un nom ; le préréglage apparaît dans la liste et dans le panneau.
- Choisir un préréglage dans le panneau applique tous ses réglages aussitôt.
- Un nom vide ou déjà pris est refusé avec un message ; « Tutoriel » ne peut pas être supprimé.

## 10. Questions en suspens

- aucune
