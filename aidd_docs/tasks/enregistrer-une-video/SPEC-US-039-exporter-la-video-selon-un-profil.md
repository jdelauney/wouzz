# Spécification – Wouzz – US-039 Exporter la vidéo selon un profil

> Produit par `/pulse:spec` le 2026-12-22 à partir de `US-039-exporter-la-video-selon-un-profil.md` (même dossier) et de `docs/prd.md`.
> Une spec par user story. Groupe : Enregistrer une vidéo (`aidd_docs/tasks/enregistrer-une-video/`) · Plan associé : `PLAN-SPEC-US-039-exporter-la-video-selon-un-profil.md` (même dossier).
> La spec décrit **ce que** l'outil doit permettre, du point de vue de l'utilisateur. Le **comment** (pile, stockage, fichiers) est décidé dans le plan.
> Une question sans réponse s'écrit `TBD: <question précise>` à l'endroit concerné. Une spec verrouillée se lit sans se réécrire : un changement passe par une nouvelle US et sa spec.

**Statut** : verrouillée le 2026-12-22

## 1. Intention

- **Ce que l'utilisateur pourra faire** : depuis la fenêtre de fin, le créateur choisit un profil d'export (« YouTube », « Léger », « Archive », « Formation en ligne », « Réseaux sociaux ») et obtient une seconde vidéo adaptée à sa destination ; la vidéo d'origine reste intacte.
- **User story** : US-039 – Exporter la vidéo selon un profil (demande d'origine : des options pour optimiser la sortie MP4, avec des profils préréglés et des profils personnels ; ces derniers sont dans US-040)
- **S'appuie sur** : `SPEC-US-006-retrouver-la-video-a-la-fin.md` (même dossier : fenêtre de fin, nom de la vidéo) · `aidd_docs/tasks/camera-et-sous-titres/SPEC-US-013-incruster-les-sous-titres.md` (version sous-titrée, avancement, « Annuler ») · `aidd_docs/tasks/camera-et-sous-titres/SPEC-US-012-generer-les-sous-titres.md` (téléchargement annoncé avec sa taille)
- **Remplace ou complète** : complète `SPEC-US-006-retrouver-la-video-a-la-fin.md` (la fenêtre de fin gagne « Exporter… ») et `SPEC-US-012-generer-les-sous-titres.md` (le modèle de transcription n'est plus le seul téléchargement de Wouzz)

## 2. Périmètre

**Inclus**
- « Exporter… » dans la fenêtre de fin, avec cinq profils fournis : « YouTube », « Léger », « Archive », « Formation en ligne », « Réseaux sociaux ».
- Le choix entre la vidéo d'origine et sa version sous-titrée, quand les deux existent.
- Un second MP4 à côté de l'original, qui porte le nom du profil.
- La reprise d'un outil d'export déjà installé sur le PC ; sinon son téléchargement, une seule fois, avec l'accord du créateur.

**Hors objectifs** (volontairement exclus)
- Créer ou modifier un profil, et le profil « Taille maximale », qui demande une limite de poids (US-040).
- Exporter une vidéo plus ancienne, hors de sa fenêtre de fin : non prévu.
- La définition et la fluidité de la capture (US-024).
- Un son plus riche dès l'enregistrement (« En attente » dans le PRD, US à créer).
- L'envoi vers YouTube ou un autre service.
- Couper, recadrer ou monter la vidéo (hors périmètre du PRD).

## 3. Ce que l'utilisateur voit et fait

| Écran | Qui y accède | Ce qu'on y voit | Ce qu'on y fait | Présentation (choisie par la personne) |
|---|---|---|---|---|
| La fenêtre de fin | le créateur (jamais dans la vidéo) | en plus de US-006 et US-013 : « Exporter… » ; pendant l'export, « Export YouTube… 45 % » et « Annuler » ; à la fin, la vidéo exportée et son poids comparé (« 95 Mo au lieu de 310 Mo ») | ouvrir le choix du profil, annuler, ouvrir la vidéo exportée | sans objet |
| Le choix du profil | le créateur (jamais dans la vidéo) | les profils, chacun avec son usage et ce qu'il change ; « Vidéo d'origine » ou « Version sous-titrée » quand les deux existent | choisir un profil, choisir la vidéo, « Exporter », « Annuler » | liste simple, une ligne par profil |
| Le téléchargement de l'outil d'export | le créateur (jamais dans la vidéo), seulement si aucun outil utilisable n'est trouvé | le nom de l'outil, sa taille, la raison du téléchargement ; puis son avancement | « Télécharger », « Annuler » | sans objet |

**Maquettes** : sans maquette, suivre ces choix

**Situations à prévoir** : en attente — l'export et le téléchargement montrent leur avancement · rien à afficher — sans objet, les cinq profils sont toujours présents · échec — place sur le disque, vidéo introuvable, téléchargement impossible ou fichier reçu non conforme : message clair, l'original reste intact, aucun fichier à moitié écrit · sur téléphone — sans objet

**Parcours principal**

```mermaid
flowchart LR
    A[Fenêtre de fin] -->|Exporter…| B[Choix du profil]
    B -->|YouTube| C{Outil d'export utilisable ?}
    C -->|oui| D[Export YouTube… 45 %]
    C -->|non| T[Téléchargement annoncé]
    T -->|Télécharger| D
    D --> E[« TCD – épisode 1 (YouTube).mp4 »]
```

## 4. Informations manipulées

### Profil d'export fourni

| Information | Obligatoire | Règle | Exemple |
|---|---|---|---|
| Nom | oui | fixe | « YouTube » |
| Usage | oui | une phrase qui dit à quoi il sert | « Pour publier sur YouTube » |
| Effet sur la vidéo | oui | « YouTube » : suit les réglages d'envoi conseillés par YouTube, définition et fluidité gardées · « Léger » : fichier nettement plus petit, définition et fluidité gardées · « Archive » : image visuellement identique à l'original, définition et fluidité gardées · « Formation en ligne » : image réduite à 720p, fichier léger, lisible par le plus grand nombre de lecteurs · « Réseaux sociaux » : image en 1080p au plus, acceptée par LinkedIn et X. Une vidéo plus petite que la définition visée n'est jamais agrandie | « Même définition, fichier plus léger » |

**Qui peut** : consulter le créateur · ajouter, modifier, supprimer personne (profils fournis)

### Vidéo exportée

| Information | Obligatoire | Règle | Exemple |
|---|---|---|---|
| Fichier | oui | nom de la vidéo exportée suivi du profil entre parenthèses, même dossier, sans écraser un fichier existant : un numéro s'ajoute | `TCD – épisode 1 (YouTube).mp4`, puis `TCD – épisode 1 (YouTube) 2.mp4` |
| Durée | oui | celle de la vidéo exportée | 4 min 12 s |
| Son | oui | voix et son du PC gardés, synchronisés avec l'image | la voix de Claire |

**Qui peut** : consulter le créateur (et le spectateur, s'il publie la vidéo) · ajouter Wouzz, à la demande du créateur · modifier — · supprimer le créateur, hors de Wouzz

### Outil d'export

| Information | Obligatoire | Règle | Exemple |
|---|---|---|---|
| Présence | oui pour exporter | cherché sur le PC à chaque export ; repris seulement s'il permet tous les profils ; sinon téléchargé une fois, puis gardé | déjà installé |
| Taille annoncée | oui | affichée avant le téléchargement | « environ 110 Mo » |

**Qui peut** : consulter le créateur · ajouter Wouzz, avec l'accord du créateur · modifier — · supprimer le créateur, hors de Wouzz

## 5. Règles métier

- 🔒 L'export crée un second fichier ; la vidéo d'origine reste exactement la même, que l'export réussisse, échoue ou soit annulé. — US-039
- Un export n'écrase jamais un fichier existant. — US-039
- Un export annulé ou en échec ne laisse aucun fichier à moitié écrit. — US-039
- Un outil d'export déjà installé et utilisable est repris, sans rien télécharger ni modifier. — décidé par vous
- Sans outil utilisable, Wouzz annonce le téléchargement et sa taille, et attend l'accord du créateur ; l'outil est téléchargé une seule fois. — décidé par vous
- Un fichier téléchargé qui n'est pas exactement celui attendu est refusé et effacé. — décidé par vous
- La vidéo exportée est l'originale ou sa version sous-titrée, au choix du créateur ; le choix apparaît seulement si les deux existent. — décidé par vous
- Cinq profils sont fournis : « YouTube », « Léger », « Archive », « Formation en ligne » et « Réseaux sociaux ». — décidé par vous
- Un export n'agrandit jamais l'image : une vidéo plus petite que la définition visée garde la sienne. — ajout Pulse accepté
- « Léger » garde la définition d'origine : le texte à l'écran reste lisible. — décidé par vous
- L'export montre son avancement et peut être annulé. — ajout Pulse accepté
- À la fin, la fenêtre compare le poids de la vidéo exportée à celui de la vidéo choisie. — ajout Pulse accepté
- Le dernier profil utilisé est présélectionné ; « YouTube » la première fois. — ajout Pulse accepté
- Fermer la fenêtre de fin pendant un export demande confirmation avant de l'annuler. — ajout Pulse accepté

## 6. Scénarios

```gherkin
# language: fr
Fonctionnalité: Exporter la vidéo selon un profil

  Règle: L'export crée un second fichier, l'original reste intact

    @US-039-1 @manuel
    Exemple: Export « YouTube » : un second fichier apparaît, lisible et synchronisé
      Étant donné « TCD – épisode 1.mp4 » de 4 min 12 s dans la fenêtre de fin
      Quand Claire l'exporte avec le profil « YouTube »
      Alors « TCD – épisode 1 (YouTube).mp4 » apparaît à côté de l'original
      Et il dure 4 min 12 s, avec sa voix synchronisée

    @US-039-1 @integration
    Exemple: Export réussi : l'original n'a pas changé
      Étant donné « TCD – épisode 1.mp4 »
      Quand Claire l'exporte avec le profil « Léger »
      Alors « TCD – épisode 1.mp4 » est exactement le même fichier qu'avant

    @US-039-1 @integration
    Exemple: Second export « YouTube » : le premier n'est pas écrasé
      Étant donné « TCD – épisode 1 (YouTube).mp4 » déjà présent
      Quand Claire exporte de nouveau la vidéo avec « YouTube »
      Alors « TCD – épisode 1 (YouTube) 2.mp4 » apparaît
      Et le premier export est intact

  Règle: Chaque profil fourni sert un usage

    @US-039-1 @manuel
    Exemple: Profil « Léger » : le fichier est plus petit et l'écran reste lisible
      Étant donné une vidéo de 300 Mo qui montre un tableur
      Quand Claire l'exporte avec « Léger »
      Alors le fichier exporté pèse moins de 300 Mo
      Et le contenu des cellules se lit toujours

    @US-039-1 @manuel
    Exemple: Profil « Archive » : aucune différence visible avec l'original
      Étant donné « TCD – épisode 1.mp4 »
      Quand Claire l'exporte avec « Archive » et compare les deux vidéos
      Alors elle ne voit pas de différence d'image

    @US-039-1 @manuel
    Exemple: Profil « Formation en ligne » : une vidéo 1080p passe en 720p
      Étant donné une vidéo en 1080p
      Quand Claire l'exporte avec « Formation en ligne »
      Alors la vidéo exportée est en 720p et se lit dans un navigateur

    @US-039-1 @manuel
    Exemple: Profil « Réseaux sociaux » : la vidéo est acceptée par LinkedIn
      Étant donné « TCD – épisode 1.mp4 » exportée avec « Réseaux sociaux »
      Quand Claire la joint à un brouillon de publication LinkedIn
      Alors LinkedIn l'accepte et l'affiche

    @US-039-1 @integration
    Exemple: Vidéo plus petite que 720p : elle n'est pas agrandie
      Étant donné une vidéo de 640 × 480
      Quand Claire l'exporte avec « Formation en ligne »
      Alors la vidéo exportée reste en 640 × 480

    @US-039-1 @manuel
    Exemple: Export terminé : le poids est comparé
      Étant donné une vidéo de 310 Mo
      Quand son export « Léger » se termine à 95 Mo
      Alors la fenêtre de fin affiche « 95 Mo au lieu de 310 Mo »

    @US-039-1 @manuel
    Exemple: Dernier export en « Archive » : « Archive » est présélectionné
      Étant donné le dernier export de Claire fait avec « Archive »
      Quand elle ouvre « Exporter… » pour une nouvelle vidéo
      Alors « Archive » est déjà choisi

  Règle: Le créateur choisit l'originale ou la version sous-titrée

    @US-039-1 @manuel
    Exemple: Les deux existent : la version sous-titrée est exportée
      Étant donné « TCD – épisode 1.mp4 » et « TCD – épisode 1 (sous-titres).mp4 »
      Quand Claire choisit « Version sous-titrée » et exporte avec « YouTube »
      Alors « TCD – épisode 1 (sous-titres) (YouTube).mp4 » montre les sous-titres

    @US-039-1 @manuel
    Exemple: Pas de version sous-titrée : aucun choix à faire
      Étant donné « TCD – épisode 1.mp4 » sans version sous-titrée
      Quand Claire ouvre « Exporter… »
      Alors seuls les profils sont proposés

  Règle: Un outil utilisable déjà installé est repris, sinon Wouzz demande avant de télécharger

    @US-039-2 @manuel
    Exemple: Outil déjà installé et utilisable : l'export part aussitôt
      Étant donné un outil d'export utilisable déjà installé sur le PC
      Quand Claire lance son premier export
      Alors l'export démarre sans proposer de téléchargement

    @US-039-2 @integration
    Exemple: Outil installé mais incomplet : Wouzz ne le reprend pas
      Étant donné un outil d'export installé qui ne permet pas tous les profils
      Quand Claire lance son premier export
      Alors Wouzz propose de télécharger l'outil qui convient
      Et l'outil installé n'est pas modifié

    @US-039-2 @manuel
    Exemple: Aucun outil : le téléchargement est annoncé avec sa taille
      Étant donné un PC connecté, sans outil d'export
      Quand Claire lance son premier export
      Alors une fenêtre annonce l'outil et sa taille
      Et rien ne se télécharge avant qu'elle clique sur « Télécharger »

    @US-039-2 @manuel
    Exemple: PC hors ligne : un message, aucun fichier
      Étant donné un PC en mode Avion, sans outil d'export
      Quand Claire accepte le téléchargement
      Alors un message dit qu'il faut une connexion une seule fois
      Et la vidéo d'origine est intacte

    @US-039-2 @integration @securite
    Exemple: Fichier reçu différent de celui attendu : refusé et effacé
      Étant donné un téléchargement abîmé ou modifié en route
      Quand Wouzz le contrôle
      Alors un message dit que le téléchargement a échoué
      Et le fichier reçu est effacé sans jamais être lancé

  Règle: Un export annulé ou en échec ne laisse aucune trace

    @US-039-3 @integration
    Exemple: Export annulé à 30 % : aucun fichier à moitié écrit
      Étant donné « Export YouTube… 30 % » dans la fenêtre de fin
      Quand Claire clique sur « Annuler »
      Alors aucun fichier « (YouTube) » ne reste
      Et l'original est intact

    @US-039-3 @manuel
    Exemple: Échap pendant l'export : une confirmation est demandée
      Étant donné « Export YouTube… 60 % » dans la fenêtre de fin
      Quand Claire appuie sur Échap
      Alors Wouzz demande s'il faut annuler l'export
      Et l'export continue tant qu'elle n'a pas confirmé

    @US-039-3 @manuel
    Exemple: Disque plein pendant l'export : un message clair
      Étant donné un disque presque plein
      Quand l'export manque de place
      Alors un message le dit et propose de libérer de la place
      Et aucun fichier à moitié écrit ne reste

    @US-039-3 @integration
    Exemple: Vidéo supprimée avant l'export : un message le dit
      Étant donné la vidéo supprimée depuis l'Explorateur
      Quand Claire lance l'export
      Alors un message explique que la vidéo est introuvable
```

## 7. Données personnelles et accès (obligatoire)

1. **Quelles données personnelles sont nécessaires ?** Aucune nouvelle : l'image et la voix déjà dans la vidéo. L'export se fait sur le PC ; le téléchargement de l'outil n'envoie aucune donnée du créateur.
2. **Qui a le droit de voir quoi ?** Le créateur sur son PC ; le spectateur seulement si le créateur publie la vidéo. Les fenêtres d'export n'apparaissent jamais dans les vidéos.
3. **Que vit l'utilisateur qui remplit mal un formulaire ?** Sans objet : un profil est toujours choisi, aucun champ n'est à remplir.

## 8. Ajouts proposés par Pulse

| Détail | Proposition | Pourquoi ça compte | Décision |
|---|---|---|---|
| Avancement et Annuler | « Export YouTube… 45 % » et « Annuler » dans la fenêtre de fin | Un export peut durer plusieurs minutes | accepté |
| Poids avant et après | À la fin : « 95 Mo au lieu de 310 Mo » | On voit tout de suite si le profil a servi, « Archive » pouvant peser plus lourd | accepté |
| Dernier profil | Le dernier profil utilisé est présélectionné, « YouTube » la première fois | Un choix de moins à chaque tutoriel | accepté |
| Jamais agrandie | Une vidéo plus petite que la définition visée garde la sienne | Agrandir alourdit le fichier sans ajouter de détail | accepté |
| Fermeture pendant l'export | Fermer la fenêtre de fin demande confirmation avant d'annuler l'export | Une touche Échap de trop ferait perdre plusieurs minutes de travail | accepté |

## 9. Terminé quand

- Depuis la fenêtre de fin, un export donne un second MP4 lisible, qui porte le nom du profil ; l'original est intact.
- Un outil déjà installé et utilisable est repris ; sinon, rien ne se télécharge sans l'accord du créateur.
- Un export annulé ou en échec ne laisse aucun fichier à moitié écrit.

## 10. Questions en suspens

- aucune
