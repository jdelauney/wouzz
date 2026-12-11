# Spécification – Wouzz – US-035 Changer la couleur des annotations depuis la barre d'enregistrement

> Produit par `/pulse:spirc` (étape spec) le 2026-12-11 à partir de `US-035-changer-la-couleur-depuis-la-barre.md` (même dossier) et de `docs/prd.md`.
> Une spec par user story. Groupe : Montrer en direct (`aidd_docs/tasks/montrer-en-direct/`) · Plan associé : `PLAN-SPEC-US-035-changer-la-couleur-depuis-la-barre.md` (même dossier).
> La spec décrit **ce que** l'outil doit permettre, du point de vue de l'utilisateur. Le **comment** est décidé dans le plan.

**Statut** : verrouillée le 2026-12-11 (validation déléguée : objectif du créateur « sans me poser de questions » ; les ajouts et choix de Pulse sont à revoir au test groupé)

## 1. Intention

- **Ce que l'utilisateur pourra faire** : voir la couleur courante des annotations dans la barre d'enregistrement et la changer depuis une liste, sans arrêter l'enregistrement.
- **User story** : US-035 (demande d'origine : « dans la barre visible pendant l'enregistrement, un bouton affichant la couleur des annotations et une liste pour choisir la couleur courante »).
- **S'appuie sur** : `SPEC-US-010-annoter-l-ecran.md` (annotations), `SPEC-US-030-choisir-la-forme-d-une-annotation.md`, `aidd_docs/tasks/regler-et-memoriser/SPEC-US-016-regler-chaque-effet.md` (palette de 11 couleurs, Réglages > Annotations), `aidd_docs/tasks/enregistrer-une-video/SPEC-US-004-enregistrer-l-ecran-avec-les-effets.md` (barre d'enregistrement).
- **Remplace ou complète** : complète US-016 : la couleur des annotations devient la seule valeur réglable pendant un enregistrement, depuis la barre.

## 2. Périmètre

**Inclus**
- Une pastille ronde dans la barre d'enregistrement, de la couleur courante des annotations.
- Un clic sur la pastille ouvre la liste des 11 couleurs de la palette ; la couleur courante y est marquée.
- Le choix change la couleur des annotations à venir, la pastille et Réglages > Annotations.

**Hors objectifs** (volontairement exclus)
- L'épaisseur et la forme depuis la barre (Réglages, raccourci US-030).
- Une couleur hors palette.
- Changer les autres réglages pendant un enregistrement.

## 3. Ce que l'utilisateur voit et fait

| Écran | Qui y accède | Ce qu'on y voit | Ce qu'on y fait | Présentation (choisie par la personne) |
|---|---|---|---|---|
| Barre d'enregistrement | le créateur, pendant l'enregistrement et la pause | une pastille ronde de la couleur courante, avec l'infobulle « Couleur des annotations : Rouge » | cliquer pour ouvrir la liste | bouton dans la barre (demande d'origine) |
| Liste des couleurs | le créateur | 11 pastilles nommées (infobulle), la courante cochée | choisir une couleur ; Échap ou clic ailleurs ferme sans changer | liste déroulante sous la pastille, pastilles en grille (proposé par Pulse) |

**Maquettes** : sans maquette, suivre ces choix (rythme rapide).

**Situations à prévoir** : en attente : sans objet (changement immédiat) · rien à afficher : sans objet · échec : si la couleur ne peut être enregistrée, la pastille garde l'ancienne couleur · pendant la pause : la pastille reste utilisable · la barre et la liste n'apparaissent jamais dans la vidéo (fenêtre de contrôle).

## 4. Informations manipulées

### Couleur des annotations

| Information | Obligatoire | Règle | Exemple |
|---|---|---|---|
| Couleur | oui | une des 11 pastilles de la palette (US-016) | Bleu |

**Qui peut** : consulter, modifier : le créateur, sur son PC · ajouter, supprimer : sans objet.

## 5. Règles métier

- La couleur choisie dans la barre devient la couleur des annotations à venir ; les annotations déjà dessinées gardent la leur. — US-035
- La couleur choisie est gardée comme dans Réglages > Annotations (le préréglage actif devient « (modifié) », comme pour tout réglage changé, US-017). — US-035

## 6. Scénarios

```gherkin
# language: fr
Fonctionnalité: Changer la couleur des annotations depuis la barre d'enregistrement

  Règle: La couleur choisie vaut pour les annotations à venir

    @US-035-1 @manuel
    Exemple: Rouge puis Bleu : la pastille et l'annotation suivante sont bleues
      Étant donné Léo enregistre « Paramétrer une imprimante réseau » avec des annotations rouges
      Quand il choisit Bleu dans la liste de la pastille
      Alors la pastille devient bleue
      Et le cadre qu'il trace ensuite est bleu

    @US-035-1 @integration
    Exemple: Choix du Bleu accepté pendant un enregistrement
      Étant donné un enregistrement en cours et la couleur Rouge
      Quand la barre d'enregistrement demande la couleur Bleu
      Alors la couleur des annotations vaut Bleu

    @US-035-2 @manuel
    Exemple: Flèche rouge déjà tracée : elle reste rouge
      Étant donné une flèche rouge à l'écran
      Quand Léo passe au Bleu
      Alors la flèche reste rouge

    @US-035-3 @manuel
    Exemple: Échap ferme la liste sans changer la couleur
      Étant donné la liste ouverte et la couleur Rouge
      Quand Léo appuie sur Échap
      Alors la liste se ferme et la pastille reste rouge

  Règle: La couleur choisie est gardée

    @US-035-4 @integration
    Exemple: Bleu choisi depuis la barre : relu dans les réglages
      Étant donné Bleu choisi depuis la barre pendant un enregistrement
      Quand les réglages sont relus
      Alors la couleur des annotations vaut Bleu et le préréglage est marqué « (modifié) »

    @US-035-4 @integration @securite
    Exemple: Une autre fenêtre ne peut pas changer la couleur pendant l'enregistrement
      Étant donné un enregistrement en cours
      Quand la fenêtre du compte à rebours demande la couleur Bleu
      Alors la demande est refusée et la couleur reste Rouge
```

## 7. Données personnelles et accès (obligatoire)

1. **Quelles données personnelles sont nécessaires ?** aucune.
2. **Qui a le droit de voir quoi ?** le créateur seul, sur son PC ; seules la barre d'enregistrement et les Réglages peuvent changer la couleur.
3. **Que vit l'utilisateur qui remplit mal un formulaire ?** choix fermé (11 pastilles) : aucune saisie invalide possible.

## 8. Ajouts proposés par Pulse

| Détail | Proposition | Pourquoi ça compte | Décision |
|---|---|---|---|
| Gardée | le choix fait dans la barre est enregistré comme dans les Réglages | on retrouve sa couleur au tutoriel suivant | accepté (validation déléguée) |
| Fermeture | Échap ou clic ailleurs ferme la liste sans changer | évite un changement par erreur en pleine démonstration | accepté (validation déléguée) |
| Seule exception | seule la couleur des annotations se change pendant un enregistrement | les autres réglages restent figés (US-016) | accepté (validation déléguée) |

## 9. Terminé quand

- La barre montre la couleur courante des annotations.
- Un choix dans la liste change la couleur des annotations suivantes, sans toucher à celles déjà tracées.
- La couleur choisie est retrouvée dans Réglages > Annotations après l'arrêt.

## 10. Questions en suspens

- aucune
