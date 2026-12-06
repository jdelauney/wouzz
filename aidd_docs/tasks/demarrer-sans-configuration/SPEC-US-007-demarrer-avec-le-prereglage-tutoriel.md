# Spécification – Wouzz – US-007 Démarrer avec le préréglage « Tutoriel »

> Produit par `/pulse:spec` le 2026-12-06 à partir de `US-007-demarrer-avec-le-prereglage-tutoriel.md` (même dossier) et de `docs/prd.md`.
> Une spec par user story. Groupe : Démarrer sans configuration (`aidd_docs/tasks/demarrer-sans-configuration/`) · Plan associé : `PLAN-SPEC-US-007-demarrer-avec-le-prereglage-tutoriel.md` (même dossier).
> La spec décrit **ce que** l'outil doit permettre, du point de vue de l'utilisateur. Le **comment** (pile, stockage, fichiers) est décidé dans le plan.
> Une question sans réponse s'écrit `TBD: <question précise>` à l'endroit concerné. Une spec verrouillée se lit sans se réécrire : un changement passe par une nouvelle US et sa spec.

**Statut** : verrouillée le 2026-12-06

## 1. Intention

- **Ce que l'utilisateur pourra faire** : au premier lancement, le créateur choisit le préréglage « Tutoriel » dans un accueil en 2 étapes, vérifie son micro, et se retrouve prêt à enregistrer ; aux lancements suivants, Wouzz démarre directement, préréglage actif.
- **User story** : US-007 – Démarrer avec le préréglage « Tutoriel »
- **S'appuie sur** : `aidd_docs/tasks/curseur-en-evidence/SPEC-US-001-…`, `SPEC-US-002-…`, `SPEC-US-003-…` (anneau, effets de clic, affichage des touches, icône) ; `aidd_docs/tasks/enregistrer-une-video/SPEC-US-004-…` (enregistrement 1080p) et `SPEC-US-005-…` (micro, accès refusé)
- **Remplace ou complète** : aucune

## 2. Périmètre

**Inclus**
- L'accueil du premier lancement, en 2 étapes : choisir « Tutoriel », puis vérifier l'accès au micro.
- Le préréglage « Tutoriel » : anneau, effets de clic, affichage des touches et micro actifs, vidéo en 1080p.
- La mémorisation : l'accueil ne revient plus, le préréglage reste actif aux lancements suivants.
- La suite sans voix quand l'accès au micro est refusé, avec la façon de l'autoriser plus tard.

**Hors objectifs** (volontairement exclus)
- La création de préréglages personnels (US-017) ; le réglage de chaque effet (US-016).
- Le démarrage automatique avec Windows (non prévu).
- Le programme d'installation (tâche « Mettre en ligne la première version », plan de US-006).

## 3. Ce que l'utilisateur voit et fait

| Écran | Qui y accède | Ce qu'on y voit | Ce qu'on y fait | Présentation (choisie par la personne) |
|---|---|---|---|---|
| Accueil – étape 1 : le préréglage | le créateur, au premier lancement | « Bienvenue dans Wouzz », le préréglage « Tutoriel » et ce qu'il active (anneau, clics, touches, micro, 1080p) | choisir « Tutoriel », « Suivant » | une seule carte « Tutoriel », déjà choisie, qui résume ce qu'elle active |
| Accueil – étape 2 : le micro | le créateur | le micro par défaut trouvé et une jauge qui bouge quand il parle, ou l'accès refusé avec la façon de l'autoriser ; à la fin, le rappel « Démarrez un enregistrement depuis l'icône près de l'horloge, ou avec Ctrl + Maj + R » | « Terminer » | sans objet |

**Maquettes** : à voir (`/pulse:ui maquettes`) — l'accueil, étapes 1 et 2

**Situations à prévoir** : en attente — la vérification du micro (quelques instants) · rien à afficher — aucun micro branché : « Aucun micro trouvé, vous pourrez enregistrer sans voix » · échec — accès au micro refusé : l'outil fonctionne sans voix et dit comment l'autoriser · sur téléphone — sans objet

**Parcours principal**

```mermaid
flowchart LR
    A[Premier lancement] --> B[Accueil 1 : préréglage Tutoriel]
    B -->|Suivant| C[Accueil 2 : micro]
    C -->|Terminer| D[Icône près de l'horloge, effets actifs]
    D -->|lancements suivants| D
```

## 4. Informations manipulées

### Réglages mémorisés

| Information | Obligatoire | Règle | Exemple |
|---|---|---|---|
| Accueil terminé | oui | non au premier lancement ; oui après « Terminer » | oui |
| Préréglage actif | oui | « Tutoriel » (le seul de cette version) | Tutoriel |

### Préréglage « Tutoriel »

| Information | Obligatoire | Règle | Exemple |
|---|---|---|---|
| Anneau | oui | actif | actif |
| Effets de clic | oui | actifs | actifs |
| Affichage des touches | oui | actif | actif |
| Micro | oui | actif (micro par défaut de Windows) | actif |
| Qualité | oui | 1080p, 30 images par seconde | 1080p |

**Qui peut** : consulter le créateur · ajouter — (« Tutoriel » est fourni avec Wouzz) · modifier — (US-016, US-017) · supprimer — (« Tutoriel » est toujours présent)

## 5. Règles métier

- Le préréglage « Tutoriel » active l'anneau, les effets de clic, l'affichage des touches et le micro, en 1080p ; le choix est mémorisé pour les lancements suivants. — US-007
- L'accueil ne s'affiche qu'une fois : une fois terminé, Wouzz démarre directement. — US-007
- Accès au micro refusé pendant l'accueil : Wouzz fonctionne sans voix et dit comment autoriser le micro plus tard. — US-007
- À l'étape 2, une jauge bouge quand le créateur parle. — ajout Pulse accepté
- La fin de l'accueil rappelle comment démarrer un enregistrement : l'icône près de l'horloge, ou Ctrl + Maj + R. — ajout Pulse accepté
- Fermer l'accueil avant « Terminer » ferme Wouzz ; l'accueil revient au lancement suivant. — ajout Pulse accepté

## 6. Scénarios

```gherkin
# language: fr
Fonctionnalité: Démarrer avec le préréglage « Tutoriel »

  Règle: Le préréglage « Tutoriel » active anneau, clics, touches et micro, en 1080p

    @US-007-1 @manuel
    Exemple: Premier lancement, « Tutoriel » choisi : prêt à enregistrer
      Étant donné Wouzz lancé pour la première fois sur le PC de Claire
      Quand Claire choisit « Tutoriel », clique sur « Suivant », puis sur « Terminer »
      Alors l'icône apparaît près de l'horloge
      Et l'anneau, les effets de clic et l'affichage des touches sont actifs
      Et un enregistrement démarré ensuite contient sa voix, en 1080p

    @US-007-1 @manuel
    Exemple: Étape 2 : la jauge bouge quand Claire parle, et le raccourci est rappelé
      Étant donné Claire à l'étape 2 de l'accueil, micro-casque USB branché
      Quand Claire dit « Bonjour »
      Alors la jauge du micro bouge
      Et l'écran rappelle « Démarrez un enregistrement depuis l'icône près de l'horloge, ou avec Ctrl + Maj + R »

  Règle: Le choix est mémorisé et l'accueil ne revient plus

    @US-007-2 @integration
    Exemple: Relance après l'accueil : pas d'accueil, « Tutoriel » toujours actif
      Étant donné l'accueil terminé avec « Tutoriel »
      Quand Claire relance Wouzz
      Alors l'accueil ne s'affiche pas
      Et le préréglage actif est « Tutoriel »

    @US-007-2 @integration
    Exemple: Accueil fermé avant « Terminer » : Wouzz se ferme, l'accueil revient au lancement suivant
      Étant donné Claire ferme l'accueil à l'étape 2, avant « Terminer »
      Quand Claire relance Wouzz
      Alors l'accueil s'affiche de nouveau

    @US-007-2 @integration
    Exemple: Réglages illisibles : Wouzz repart sur « Tutoriel » sans planter
      Étant donné le fichier des réglages de Wouzz abîmé
      Quand Claire lance Wouzz
      Alors Wouzz démarre avec le préréglage « Tutoriel »

  Règle: Accès au micro refusé : Wouzz fonctionne sans voix et dit comment l'autoriser

    @US-007-3 @manuel
    Exemple: Micro bloqué par Windows pendant l'accueil : on termine quand même
      Étant donné l'accès au micro désactivé pour les applications de bureau dans Windows
      Quand Claire arrive à l'étape 2 de l'accueil et clique sur « Terminer »
      Alors l'étape 2 explique comment autoriser le micro dans les paramètres de Windows
      Et Wouzz fonctionne, l'icône apparaît près de l'horloge, sans voix dans les enregistrements
```

## 7. Données personnelles et accès (obligatoire)

1. **Quelles données personnelles sont nécessaires ?** Aucune. Les réglages mémorisés (accueil terminé, préréglage actif) ne disent rien de la personne ; le nom du micro est affiché, pas gardé.
2. **Qui a le droit de voir quoi ?** Le créateur seul, sur sa session Windows (dossier de réglages de son compte).
3. **Que vit l'utilisateur qui remplit mal un formulaire ?** Sans objet : l'accueil propose seulement des choix, sans saisie.

## 8. Ajouts proposés par Pulse

| Détail | Proposition | Pourquoi ça compte | Décision |
|---|---|---|---|
| Jauge du micro | À l'étape 2, une jauge bouge quand le créateur parle | Il vérifie que c'est le bon micro avant son premier tutoriel | accepté |
| Raccourci rappelé | À la fin de l'accueil, rappeler : « Démarrez un enregistrement depuis l'icône près de l'horloge, ou avec Ctrl + Maj + R » | Le créateur sait tout de suite comment enregistrer (objectif : moins de 2 minutes) | accepté |
| Accueil fermé en cours | Fermer l'accueil avant « Terminer » ferme Wouzz ; l'accueil revient au lancement suivant | Pas d'outil à moitié réglé | accepté |

## 9. Terminé quand

- Au premier lancement, le créateur termine l'accueil en 2 étapes et peut enregistrer aussitôt, anneau, clics, touches et voix actifs.
- Aux lancements suivants, Wouzz démarre directement, sans accueil, préréglage « Tutoriel » actif.
- Avec un micro bloqué, il termine l'accueil, enregistre sans voix et sait comment autoriser le micro.

## 10. Questions en suspens

- aucune
