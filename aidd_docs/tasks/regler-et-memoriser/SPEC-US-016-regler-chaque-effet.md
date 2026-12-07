# Spécification – Wouzz – US-016 Régler chaque effet

> Produit par `/pulse:spec` le 2026-12-07 à partir de `US-016-regler-chaque-effet.md` (même dossier) et de `docs/prd.md`.
> Une spec par user story. Groupe : Régler et mémoriser (`aidd_docs/tasks/regler-et-memoriser/`) · Plan associé : `PLAN-SPEC-US-016-regler-chaque-effet.md` (même dossier).
> La spec décrit **ce que** l'outil doit permettre, du point de vue de l'utilisateur. Le **comment** (pile, stockage, fichiers) est décidé dans le plan.
> Une question sans réponse s'écrit `TBD: <question précise>` à l'endroit concerné. Une spec verrouillée se lit sans se réécrire : un changement passe par une nouvelle US et sa spec.

**Statut** : verrouillée le 2026-12-07

## 1. Intention

- **Ce que l'utilisateur pourra faire** : dans une fenêtre Réglages, le créateur règle l'apparence de chaque effet (couleur, taille…) en la voyant changer aussitôt sur son écran ; ses réglages sont gardés, et « Rétablir » ramène une rubrique à ceux du préréglage.
- **User story** : US-016 – Régler chaque effet
- **S'appuie sur** : `aidd_docs/tasks/demarrer-sans-configuration/SPEC-US-007-demarrer-avec-le-prereglage-tutoriel.md` (préréglage « Tutoriel », fichier de réglages) · les specs des effets : US-001 (anneau), US-002 (effets de clic), US-003 (affichage des touches), US-008 (projecteur), US-009 (zoom en direct), US-010 (annotations), US-011 (bulle caméra) · `aidd_docs/tasks/enregistrer-une-video/SPEC-US-006-retrouver-la-video-a-la-fin.md` (dossier des vidéos, renvoyé à US-016) · `aidd_docs/tasks/piloter-depuis-l-icone/SPEC-US-027-ouvrir-le-panneau-de-l-icone.md` (panneau)
- **Remplace ou complète** : aucune

## 2. Périmètre

**Inclus**
- Une fenêtre Réglages, une rubrique par effet.
- Chaque réglage visible aussitôt à l'écran, sans redémarrer.
- Les réglages gardés d'un lancement à l'autre.
- « Rétablir » par rubrique.
- Un fichier de réglages abîmé : retour au « Tutoriel », signalé.

**Hors objectifs** (volontairement exclus)
- Les raccourcis (US-018) ; les préréglages nommés (US-017).
- Le flou d'arrière-plan de la bulle caméra (« En attente » dans le PRD : détourer la personne en direct est une fonction à part entière).

## 3. Ce que l'utilisateur voit et fait

| Écran | Qui y accède | Ce qu'on y voit | Ce qu'on y fait | Présentation (choisie par la personne) |
|---|---|---|---|---|
| La fenêtre Réglages | le créateur (jamais dans la vidéo) | une barre latérale, huit rubriques : Anneau (couleur, taille, épaisseur, opacité) · Effets de clic (couleur du clic gauche, couleur du clic droit, taille de l'onde, durée) · Affichage des touches (position, taille du texte, durée) · Projecteur (rayon, assombrissement) · Zoom (grossissement de départ) · Annotations (couleur, épaisseur) · Bulle caméra (caméra utilisée, forme : rond ou carré arrondi) · Enregistrement (dossier des vidéos) ; la valeur de chaque curseur à sa droite (« 42 px », « 60 % ») ; une palette fixe de pastilles de couleur ; une ligne d'état en bas (« Wouzz est actif ») | régler, « Rétablir » la rubrique, fermer | barre latérale à gauche, réglages de la rubrique à droite ; sans maquette, d'après les notes de conception du PRD et `docs/design.md` |
| L'accès aux Réglages | le créateur | « Réglages » dans le panneau de l'icône et dans le menu de secours ; pendant un enregistrement : « Arrêtez l'enregistrement pour régler les effets » | ouvrir | sans objet |
| Le message « réglages abîmés » | le créateur | une notification Windows au lancement : « Vos réglages étaient illisibles : Wouzz a repris ceux du préréglage Tutoriel. » | — | sans objet |

**Maquettes** : sans maquette, suivre ces choix

**Situations à prévoir** : en attente — sans objet (chaque changement se voit aussitôt) · rien à afficher — sans objet · échec — réglages impossibles à écrire (disque plein) : message, le réglage reste appliqué jusqu'à la fermeture ; fichier abîmé au lancement : retour au « Tutoriel », signalé · sur téléphone — sans objet

**Parcours principal**

```mermaid
flowchart LR
    A[Ouvrir les Réglages] --> B[Rubrique Anneau]
    B -->|couleur bleue, taille réduite| C[L'anneau change aussitôt]
    C -->|fermer, relancer Wouzz| D[Anneau toujours bleu et plus petit]
    B -->|Rétablir| E[Valeurs du préréglage]
```

## 4. Informations manipulées

### Réglages des effets

| Information | Obligatoire | Règle | Exemple |
|---|---|---|---|
| Valeur d'un réglage | oui | dans ses bornes ; une valeur hors bornes dans le fichier ramène le fichier au « Tutoriel » | taille de l'anneau 36 px |
| Couleur | oui | une pastille de la palette fixe, chacune assez contrastée sur fond clair comme sombre | bleu |
| Caméra utilisée | non (absent : caméra par défaut de Windows) | une caméra branchée ; si elle manque, la caméra par défaut | « Webcam HD » (fictif) |
| Dossier des vidéos | oui | un dossier existant où Wouzz peut écrire ; au départ `Vidéos\Wouzz` | `D:\Tutoriels` |

**Qui peut** : consulter le créateur · ajouter — · modifier le créateur · supprimer — (« Rétablir » revient au préréglage)

## 5. Règles métier

- Chaque réglage s'applique immédiatement, sans redémarrer, et se conserve après fermeture de l'outil. — US-016
- Un fichier de réglages abîmé ramène aux réglages du préréglage « Tutoriel », et Wouzz le signale. — US-016
- « Rétablir » ramène les réglages de la rubrique à ceux du préréglage. — US-016
- La fenêtre Réglages a huit rubriques : Anneau, Effets de clic, Affichage des touches, Projecteur, Zoom, Annotations, Bulle caméra, Enregistrement. — décidé par vous
- « Réglages » s'ouvre depuis le panneau de l'icône et depuis le menu de secours. — décidé par vous
- Un fichier abîmé est signalé par une notification Windows au lancement. — décidé par vous
- La fenêtre suit les notes de conception du PRD, sans maquette. — décidé par vous
- Pendant un enregistrement, les Réglages ne s'ouvrent pas : « Arrêtez l'enregistrement pour régler les effets ». — ajout Pulse accepté
- Un dossier des vidéos où Wouzz ne peut pas écrire est refusé avec un message ; l'ancien dossier est gardé. — sécurité des vidéos (US-004 : jamais de vidéo perdue)

## 6. Scénarios

```gherkin
# language: fr
Fonctionnalité: Régler chaque effet

  Règle: Chaque réglage s'applique aussitôt et se garde

    @US-016-1 @manuel
    Exemple: Anneau passé au bleu et réduit : il change aussitôt à l'écran
      Étant donné la fenêtre Réglages ouverte sur « Anneau »
      Quand Karim choisit la pastille bleue et réduit la taille à 32 px
      Alors l'anneau autour de son curseur devient bleu et plus petit, aussitôt

    @US-016-2 @manuel
    Exemple: Wouzz relancé : l'anneau est toujours bleu et petit
      Étant donné l'anneau réglé en bleu, 32 px
      Quand Karim relance Wouzz
      Alors l'anneau est bleu, 32 px

    @US-016-1 @manuel
    Exemple: Projecteur à 70 % d'assombrissement : l'écran s'assombrit davantage, aussitôt
      Étant donné le projecteur allumé et la rubrique « Projecteur » ouverte
      Quand Karim règle l'assombrissement à 70 %
      Alors l'écran autour du curseur s'assombrit davantage, aussitôt

    @US-016-1 @manuel
    Exemple: Dossier des vidéos changé pour « D:\Tutoriels » : la vidéo suivante y est
      Étant donné la rubrique « Enregistrement » ouverte
      Quand Karim choisit le dossier « D:\Tutoriels » puis enregistre une vidéo
      Alors la vidéo est créée dans « D:\Tutoriels »

    @US-016-1 @manuel
    Exemple: Dossier en lecture seule : refusé, l'ancien dossier gardé
      Étant donné un dossier où Wouzz ne peut pas écrire
      Quand Karim le choisit comme dossier des vidéos
      Alors un message l'explique et le dossier des vidéos reste « Vidéos\Wouzz »

    @US-016-1 @manuel
    Exemple: Pendant un enregistrement : les Réglages ne s'ouvrent pas
      Étant donné un enregistrement en cours
      Quand Karim clique sur « Réglages » dans le panneau
      Alors il lit « Arrêtez l'enregistrement pour régler les effets »

  Règle: Un fichier abîmé ramène au « Tutoriel », signalé

    @US-016-3 @manuel
    Exemple: Fichier de réglages abîmé : retour au « Tutoriel », signalé
      Étant donné le fichier de réglages rendu illisible
      Quand Karim lance Wouzz
      Alors l'anneau reprend les réglages du « Tutoriel »
      Et une notification dit que ses réglages étaient illisibles et que Wouzz a repris ceux du « Tutoriel »

  Règle: « Rétablir » ramène la rubrique au préréglage

    @US-016-4 @manuel
    Exemple: « Rétablir » sur l'anneau : rouge corail et taille du « Tutoriel »
      Étant donné l'anneau réglé en bleu, 32 px
      Quand Karim clique sur « Rétablir » dans la rubrique « Anneau »
      Alors l'anneau reprend la couleur et la taille du « Tutoriel »
      Et les autres rubriques ne changent pas
```

## 7. Données personnelles et accès (obligatoire)

1. **Quelles données personnelles sont nécessaires ?** Aucune : des couleurs et des tailles, gardées sur le PC.
2. **Qui a le droit de voir quoi ?** Le créateur sur son PC ; la fenêtre Réglages n'apparaît jamais dans les vidéos.
3. **Que vit l'utilisateur qui remplit mal un formulaire ?** Aucune saisie libre : chaque réglage est un curseur borné, une pastille ou un choix dans une liste ; une valeur impossible ne peut pas être choisie.

## 8. Ajouts proposés par Pulse

| Détail | Proposition | Pourquoi ça compte | Décision |
|---|---|---|---|
| Aperçu sans enregistrer | Pendant un enregistrement, la fenêtre Réglages ne s'ouvre pas (« Arrêtez l'enregistrement pour régler les effets ») | Un réglage qui change en pleine vidéo surprendrait le spectateur | accepté |
| Une seule fenêtre | Rouvrir les Réglages ramène la fenêtre déjà ouverte au premier plan | Pas deux fenêtres qui se contredisent | refusé |

## 9. Terminé quand

- Dans la fenêtre Réglages, chaque réglage d'un effet se voit aussitôt à l'écran.
- Les réglages sont gardés à la relance ; un fichier abîmé ramène au « Tutoriel » et Wouzz le dit.
- « Rétablir » ramène une rubrique au préréglage, sans toucher aux autres.

## 10. Questions en suspens

- aucune
