# Spécification – Wouzz – US-013 Incruster les sous-titres dans la vidéo

> Produit par `/pulse:spec` le 2026-12-07 à partir de `US-013-incruster-les-sous-titres.md` (même dossier) et de `docs/prd.md`.
> Une spec par user story. Groupe : Caméra et sous-titres (`aidd_docs/tasks/camera-et-sous-titres/`) · Plan associé : `PLAN-SPEC-US-013-incruster-les-sous-titres.md` (même dossier).
> La spec décrit **ce que** l'outil doit permettre, du point de vue de l'utilisateur. Le **comment** (pile, stockage, fichiers) est décidé dans le plan.
> Une question sans réponse s'écrit `TBD: <question précise>` à l'endroit concerné. Une spec verrouillée se lit sans se réécrire : un changement passe par une nouvelle US et sa spec.

**Statut** : verrouillée le 2026-12-07

## 1. Intention

- **Ce que l'utilisateur pourra faire** : depuis la fenêtre de fin, le créateur crée une seconde vidéo où les sous-titres sont écrits dans l'image, lisibles et synchronisés, pour la publier là où un fichier `.srt` ne peut pas être joint ; la vidéo d'origine reste intacte.
- **User story** : US-013 – Incruster les sous-titres dans la vidéo
- **S'appuie sur** : `aidd_docs/tasks/enregistrer-une-video/SPEC-US-006-retrouver-la-video-a-la-fin.md` (fenêtre de fin, nom de la vidéo, renommage) · `SPEC-US-012-generer-les-sous-titres.md` (même dossier : `.srt`, avancement dans la fenêtre de fin, « Annuler ») · `SPEC-US-011-montrer-sa-camera-dans-une-bulle.md` (même dossier : bulle caméra, sa place et sa taille)
- **Remplace ou complète** : aucune

## 2. Périmètre

**Inclus**
- « Créer une version sous-titrée » dans la fenêtre de fin.
- Un second MP4, `<nom> (sous-titres).mp4`, à côté de l'original, sous-titres visibles et synchronisés.
- Des sous-titres jamais cachés par la bulle caméra.
- Sans `.srt`, proposer d'abord de générer les sous-titres.

**Hors objectifs** (volontairement exclus)
- Styles animés des sous-titres (Optionnel, à créer).
- Modifier le texte dans Wouzz.
- Créer une version sous-titrée d'une vidéo plus ancienne, hors de sa fenêtre de fin : non prévu.

## 3. Ce que l'utilisateur voit et fait

| Écran | Qui y accède | Ce qu'on y voit | Ce qu'on y fait | Présentation (choisie par la personne) |
|---|---|---|---|---|
| La fenêtre de fin | le créateur | en plus de US-006 : « Créer une version sous-titrée » ; pendant la création, « Version sous-titrée… 45 % » et « Annuler » ; à la fin, la version créée, à ouvrir | créer, annuler, ouvrir la version sous-titrée | sans objet |
| La proposition de générer d'abord | le créateur (jamais dans la vidéo) | une petite fenêtre de Wouzz : « Cette vidéo n'a pas encore de sous-titres. Les générer d'abord ? » ; si le son du PC a été enregistré, elle prévient que ses paroles peuvent entrer dans les sous-titres | « Générer les sous-titres », « Annuler » | sans objet |

**Maquettes** : sans maquette, suivre ces choix

**Situations à prévoir** : en attente — la création prend du temps : son avancement · rien à afficher — sans `.srt` : la proposition de générer d'abord · échec — place sur le disque, `.srt` illisible : message clair, l'original reste intact, aucun fichier à moitié écrit · sur téléphone — sans objet

**Parcours principal**

```mermaid
flowchart LR
    A[Fenêtre de fin] -->|Créer une version sous-titrée| B{.srt présent ?}
    B -->|oui| C[Version sous-titrée… 45 %]
    B -->|non| P[Proposer de générer d'abord]
    P -->|Générer| C
    C --> D[« TCD – épisode 1 (sous-titres).mp4 »]
```

## 4. Informations manipulées

### Version sous-titrée

| Information | Obligatoire | Règle | Exemple |
|---|---|---|---|
| Fichier | oui | nom de la vidéo suivi de « (sous-titres) », même dossier, sans écraser un fichier existant | `TCD – épisode 1 (sous-titres).mp4` |
| Sous-titres | oui | ceux du `.srt` de la vidéo, au même instant | « On insère un tableau croisé dynamique. » à 1 min 12 |
| Place des sous-titres | oui | en bas, centrés ; juste au-dessus de la bulle caméra quand elle est en bas de l'image | au-dessus de la bulle |
| Aspect | oui | texte blanc sur un bandeau sombre semi-transparent ; hauteur du texte d'environ 1/20 de celle de l'image | texte blanc sur un bandeau sombre semi-transparent |

**Qui peut** : consulter le créateur (et le spectateur, s'il publie la vidéo) · ajouter Wouzz, à la demande du créateur · modifier — · supprimer le créateur, hors de Wouzz

## 5. Règles métier

- La vidéo d'origine est toujours conservée ; la version sous-titrée est un second fichier. — US-013
- La version sous-titrée montre les sous-titres du `.srt`, visibles et synchronisés. — US-013
- Les sous-titres restent lisibles et ne sont jamais cachés par la bulle caméra. — US-013
- Sans `.srt`, l'outil propose d'abord de générer les sous-titres. — US-013
- Quand la bulle caméra est en bas de l'image, les sous-titres passent juste au-dessus d'elle, centrés. — décidé par vous
- Le texte est blanc, sur un bandeau sombre semi-transparent. — décidé par vous
- Sans `.srt`, les sous-titres sont générés à partir de la piste son de la vidéo ; si le son du PC y est, la proposition prévient que ses paroles peuvent y entrer. — décidé par vous
- La création montre son avancement et peut être annulée ; annulée, aucun fichier à moitié écrit ne reste. — ajout Pulse accepté
- Le texte vient du `.srt` tel qu'il est sur le disque : une correction faite dans un éditeur de texte est reprise. — ajout Pulse accepté
- La hauteur du texte vaut environ 1/20 de celle de l'image. — ajout Pulse accepté
- La version sous-titrée garde la définition, la fluidité et le son de l'original. — ajout Pulse accepté

## 6. Scénarios

```gherkin
# language: fr
Fonctionnalité: Incruster les sous-titres dans la vidéo

  Règle: Un second MP4 montre les sous-titres, l'original reste intact

    @US-013-1 @manuel
    Exemple: « Créer une version sous-titrée » : un second fichier apparaît
      Étant donné « TCD – épisode 1.mp4 » et son .srt
      Quand Claire clique sur « Créer une version sous-titrée » dans la fenêtre de fin
      Alors « TCD – épisode 1 (sous-titres).mp4 » apparaît à côté de l'original
      Et l'original se lit toujours sans sous-titres

    @US-013-1 @manuel
    Exemple: Réplique de 1 min 12 : écrite dans l'image à 1 min 12
      Étant donné la version sous-titrée ouverte dans un lecteur
      Quand la vidéo arrive à 1 min 12
      Alors « On insère un tableau croisé dynamique. » est écrit en bas de l'image, lisible

    @US-013-1 @manuel
    Exemple: Mot corrigé dans le .srt avec le Bloc-notes : la correction apparaît dans l'image
      Étant donné « tableau croisé dinamique » corrigé en « tableau croisé dynamique » dans le .srt avec le Bloc-notes
      Quand Claire crée la version sous-titrée
      Alors l'image montre « tableau croisé dynamique »

    @US-013-1 @manuel
    Exemple: Création annulée à 30 % : aucun fichier à moitié écrit
      Étant donné « Version sous-titrée… 30 % » dans la fenêtre de fin
      Quand Claire clique sur « Annuler »
      Alors aucun fichier « (sous-titres) » ne reste et l'original est intact

    @US-013-1 @manuel
    Exemple: Version sous-titrée : même définition, même fluidité, même son
      Étant donné une vidéo de 1080 lignes à 30 images par seconde, avec sa voix
      Quand Claire crée la version sous-titrée
      Alors la version a la même définition, la même fluidité et le même son

  Règle: Les sous-titres ne sont jamais cachés par la bulle caméra

    @US-013-2 @manuel
    Exemple: Bulle en bas à droite : les sous-titres restent entièrement visibles
      Étant donné une vidéo enregistrée avec la bulle caméra en bas à droite
      Quand Claire crée la version sous-titrée
      Alors chaque réplique s'affiche juste au-dessus de la bulle, centrée, entièrement visible

    @US-013-2 @manuel
    Exemple: Fond blanc d'un tableur : la réplique reste lisible
      Étant donné une vidéo d'un tableur au fond blanc
      Quand la version sous-titrée affiche une réplique
      Alors le texte blanc se lit sur son bandeau sombre

  Règle: Sans .srt, Wouzz propose d'abord de générer les sous-titres

    @US-013-3 @manuel
    Exemple: Vidéo sans .srt : Wouzz propose de générer les sous-titres
      Étant donné une vidéo enregistrée avec « Sous-titres » décoché
      Quand Claire clique sur « Créer une version sous-titrée »
      Alors Wouzz propose de générer d'abord les sous-titres

    @US-013-3 @manuel
    Exemple: Vidéo avec le son du PC : la proposition prévient
      Étant donné une vidéo sans .srt, enregistrée avec « Son du PC » coché
      Quand Claire clique sur « Créer une version sous-titrée »
      Alors la proposition prévient que les paroles du son du PC peuvent entrer dans les sous-titres

    @US-013-3 @manuel
    Exemple: « Générer les sous-titres » : le .srt, puis la version sous-titrée
      Étant donné la proposition de générer les sous-titres
      Quand Claire clique sur « Générer les sous-titres »
      Alors le .srt est créé, puis « (sous-titres).mp4 »

    @US-013-3 @manuel
    Exemple: Proposition refusée : rien n'est créé
      Étant donné la proposition de générer les sous-titres
      Quand Claire clique sur « Annuler »
      Alors aucun fichier n'est créé
```

## 7. Données personnelles et accès (obligatoire)

1. **Quelles données personnelles sont nécessaires ?** Aucune nouvelle : l'image, la voix et le texte déjà dans la vidéo et son `.srt` ; rien n'est envoyé (100 % local).
2. **Qui a le droit de voir quoi ?** Le créateur sur son PC ; le spectateur seulement si le créateur publie la vidéo.
3. **Que vit l'utilisateur qui remplit mal un formulaire ?** Sans objet : aucun formulaire dans cette US.

## 8. Ajouts proposés par Pulse

| Détail | Proposition | Pourquoi ça compte | Décision |
|---|---|---|---|
| Avancement et Annuler | « Version sous-titrée… 45 % » et « Annuler » dans la fenêtre de fin ; annulée, aucun fichier à moitié écrit | Refaire l'image d'une vidéo de 8 minutes prend plusieurs minutes | accepté |
| Corrections reprises | Le texte vient du `.srt` tel qu'il est sur le disque : les corrections faites dans un éditeur de texte sont reprises | Corriger un mot mal compris sans outil de plus | accepté |
| Taille du texte | Hauteur du texte proportionnelle à l'image (environ 1/20 de sa hauteur) | Lisible sur un téléphone comme sur un grand écran | accepté |
| Même qualité | La version sous-titrée garde la définition, la fluidité et le son de l'original | Le spectateur ne voit pas de différence hors des sous-titres | accepté |

## 9. Terminé quand

- Depuis la fenêtre de fin, « Créer une version sous-titrée » donne un second MP4 avec les sous-titres lisibles et synchronisés ; l'original est intact.
- Avec la bulle caméra en bas de l'image, aucune réplique n'est cachée.
- Sans `.srt`, Wouzz propose d'abord de générer les sous-titres.

## 10. Questions en suspens

- aucune
