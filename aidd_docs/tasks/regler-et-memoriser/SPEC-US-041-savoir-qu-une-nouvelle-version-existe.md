# Spécification – Wouzz – US-041 Savoir qu'une nouvelle version existe

> Produit par `/pulse:spec` (dans `/pulse:spirc`) le 2026-12-22 à partir de `US-041-savoir-qu-une-nouvelle-version-existe.md` (même dossier) et de `docs/prd.md`.
> Une spec par user story. Groupe : Régler et mémoriser (`aidd_docs/tasks/regler-et-memoriser/`) · Plan associé : `PLAN-SPEC-US-041-savoir-qu-une-nouvelle-version-existe.md` (même dossier).
> La spec décrit **ce que** l'outil doit permettre, du point de vue de l'utilisateur. Le **comment** (pile, stockage, fichiers) est décidé dans le plan.
> Une question sans réponse s'écrit `TBD: <question précise>` à l'endroit concerné. Une spec verrouillée se lit sans se réécrire : un changement passe par une nouvelle US et sa spec.

**Statut** : verrouillée le 2026-12-22

## 1. Intention

- **Ce que l'utilisateur pourra faire** : le créateur apprend, dans Wouzz, qu'une version plus récente est publiée, et ouvre sa page de téléchargement d'un clic.
- **User story** : US-041 – Savoir qu'une nouvelle version existe (demande d'origine : « ajouter un système de mise à jour comme dans le projet Nexora », qui annonce la version sans l'installer)
- **S'appuie sur** : `aidd_docs/tasks/piloter-depuis-l-icone/SPEC-US-027-ouvrir-le-panneau-de-l-icone.md` (le panneau) · `aidd_docs/tasks/regler-et-memoriser/SPEC-US-016-regler-chaque-effet.md` (les Réglages et leurs rubriques)
- **Remplace ou complète** : complète US-027 (une ligne dans le panneau) et US-016 (une rubrique « À propos »)

## 2. Périmètre

**Inclus**
- Vérifier à chaque lancement si une version plus récente est publiée, et pouvoir désactiver cette vérification.
- Vérifier à la demande, depuis les Réglages.
- Annoncer la nouvelle version dans le panneau et dans les Réglages, avec un lien vers sa page de téléchargement.
- Montrer la version installée.
- Dire dans les documents publics du projet que cette vérification est un accès à Internet.

**Hors objectifs** (volontairement exclus)
- Télécharger ou installer la nouvelle version depuis Wouzz (« En attente » dans le PRD).
- Ignorer une version, afficher la liste des nouveautés, prévenir par une notification Windows.
- Vérifier de nouveau pendant que Wouzz reste ouvert, hors demande du créateur.
- Annoncer les versions d'essai (préversions).

## 3. Ce que l'utilisateur voit et fait

| Écran | Qui y accède | Ce qu'on y voit | Ce qu'on y fait | Présentation (choisie par la personne) |
|---|---|---|---|---|
| Le panneau de l'icône | le créateur (jamais dans la vidéo) | seulement si une version plus récente existe : « Version 0.3.0 disponible » | ouvrir la page de téléchargement | une ligne discrète avec un lien, en bas du panneau |
| La rubrique « À propos » des Réglages, dernière de la liste | le créateur (jamais dans la vidéo) | la version installée ; le résultat de la dernière vérification ; l'interrupteur « Vérifier les mises à jour au lancement » et sa phrase d'explication | vérifier maintenant, ouvrir la page de téléchargement, activer ou désactiver la vérification au lancement | une rubrique simple, comme les autres |

**Maquettes** : sans maquette, suivre ces choix

**Situations à prévoir** : en attente — « Vérification… », le bouton ne se clique pas deux fois, le reste de Wouzz répond · rien à afficher — aucune nouvelle version : le panneau reste comme aujourd'hui · échec — au lancement, rien ne s'affiche ; après une demande, « Impossible de vérifier les mises à jour. Vérifiez votre connexion, puis réessayez. » · sur téléphone — sans objet

**Parcours principal**

```mermaid
flowchart LR
    A[Lancement de Wouzz] -->|version plus récente publiée| B[Panneau : « Version 0.3.0 disponible »]
    B -->|clic sur le lien| C[Page de téléchargement dans le navigateur]
    D[Réglages, « À propos »] -->|Vérifier les mises à jour| E[« Wouzz est à jour » ou « Version 0.3.0 disponible »]
    E -->|clic sur le lien| C
```

## 4. Informations manipulées

### Mise à jour

| Information | Obligatoire | Règle | Exemple |
|---|---|---|---|
| Version installée | oui | celle du Wouzz ouvert | 0.2.0 |
| Dernière version publiée | non | annoncée seulement si elle est plus récente que la version installée | 0.3.0 |
| Vérification au lancement | oui | active au départ ; le choix du créateur est gardé d'un lancement à l'autre | active |

**Qui peut** : consulter le créateur · ajouter — · modifier le créateur (vérification au lancement seulement) · supprimer —

## 5. Règles métier

- Wouzz annonce la nouvelle version et mène à sa page de téléchargement ; il ne télécharge et n'installe rien. — US-041
- Une version est annoncée seulement si elle est plus récente que la version installée : 0.10.0 est plus récente que 0.9.0. — US-041
- La vérification se fait à chaque lancement, sauf si le créateur l'a désactivée ; il peut toujours la demander lui-même. — US-041
- Une vérification impossible au lancement ne montre rien et ne retarde rien. — US-041
- La vérification n'envoie aucune donnée du créateur, et les Réglages le disent. — US-041
- L'annonce n'apparaît jamais dans une vidéo. — US-027

## 6. Scénarios

```gherkin
# language: fr
Fonctionnalité: Savoir qu'une nouvelle version existe

  Règle: Une version plus récente est annoncée, sans rien installer

    @US-041-1 @integration
    Exemple: Version plus récente publiée : elle est annoncée avec sa page de téléchargement
      Étant donné Wouzz 0.2.0 et la version 0.3.0 publiée
      Quand Wouzz vérifie les mises à jour
      Alors la version 0.3.0 est annoncée comme disponible, avec sa page de téléchargement

    @US-041-1 @manuel
    Exemple: Annonce dans le panneau : un clic ouvre la page de téléchargement
      Étant donné une version plus récente publiée et Wouzz qui vient d'être lancé
      Quand Clara ouvre le panneau et clique sur « Version 0.3.0 disponible »
      Alors la page de téléchargement s'ouvre dans son navigateur, et rien n'est installé

  Règle: Wouzz n'annonce que les versions plus récentes que la sienne

    @US-041-2 @integration
    Plan du scénario: Comparaison de la version installée et de la version publiée
      Étant donné Wouzz <installée> et la version <publiée> publiée
      Quand Wouzz vérifie les mises à jour
      Alors le résultat est « <résultat> »

      Exemples:
        | installée | publiée | résultat                  |
        | 0.2.0     | 0.2.0   | Wouzz est à jour          |
        | 0.3.0     | 0.2.0   | Wouzz est à jour          |
        | 0.9.0     | 0.10.0  | Version 0.10.0 disponible |

    @US-041-2 @manuel
    Exemple: Vérification demandée, déjà à jour : « Wouzz est à jour »
      Étant donné Wouzz à la dernière version publiée
      Quand Clara clique sur « Vérifier les mises à jour » dans « À propos »
      Alors elle lit « Wouzz est à jour », et le panneau n'annonce rien

  Règle: Une vérification impossible ne dérange jamais le lancement

    @US-041-3 @integration
    Exemple: Réponse illisible : la vérification échoue proprement
      Étant donné une réponse qui ne contient aucun numéro de version valable
      Quand Wouzz vérifie les mises à jour
      Alors la vérification est notée comme impossible, et aucune version n'est annoncée

    @US-041-3 @manuel
    Exemple: Lancement sans connexion : aucun message
      Étant donné un PC sans connexion à Internet
      Quand Clara lance Wouzz et ouvre le panneau
      Alors Wouzz fonctionne comme d'habitude, sans aucun message

    @US-041-3 @manuel
    Exemple: Vérification demandée sans connexion : un message clair
      Étant donné un PC sans connexion à Internet
      Quand Clara clique sur « Vérifier les mises à jour »
      Alors elle lit « Impossible de vérifier les mises à jour. Vérifiez votre connexion, puis réessayez. »

  Règle: Le créateur décide de la vérification au lancement

    @US-041-4 @manuel
    Exemple: Vérification désactivée : rien n'est vérifié au lancement suivant
      Étant donné une version plus récente publiée et l'interrupteur désactivé par Clara
      Quand elle quitte Wouzz, le relance et ouvre le panneau
      Alors aucune version n'est annoncée, et l'interrupteur est toujours désactivé
```

## 7. Données personnelles et accès (obligatoire)

1. **Quelles données personnelles sont nécessaires ?** Aucune. Wouzz demande seulement le numéro de la dernière version publiée ; comme pour toute visite d'un site, GitHub voit l'adresse Internet du PC.
2. **Qui a le droit de voir quoi ?** Le créateur sur son PC ; l'annonce n'apparaît jamais dans les vidéos.
3. **Que vit l'utilisateur qui remplit mal un formulaire ?** Sans objet : aucune saisie.

## 8. Ajouts proposés par Pulse

| Détail | Proposition | Pourquoi ça compte | Décision |
|---|---|---|---|
| Échec au lancement | Aucun message sans connexion ; un message clair seulement après une demande | Wouzz s'utilise aussi hors connexion | accepté |
| Accès à Internet expliqué | Sous l'interrupteur : « Wouzz demande à GitHub le numéro de la dernière version ; aucune de vos données n'est envoyée. » | Wouzz promet de tout garder sur le PC | accepté |
| Documents du projet | Noter cette exception au « 100 % local » dans le README, le PRD, les choix techniques et la mémoire | Ils n'annoncent pas cet accès aujourd'hui | accepté |

## 9. Terminé quand

- Après un lancement, le créateur voit dans le panneau qu'une version plus récente existe, et ouvre sa page de téléchargement d'un clic.
- Dans « À propos », il lit sa version, vérifie à la demande et obtient toujours une réponse claire.
- Sans connexion ou avec la vérification désactivée, Wouzz se lance comme aujourd'hui, sans message.

## 10. Questions en suspens

- aucune
