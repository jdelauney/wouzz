# Spécification – Wouzz – US-040 Enregistrer ses profils d'export

> Produit par `/pulse:spec` le 2026-12-22 à partir de `US-040-enregistrer-ses-profils-d-export.md` (même dossier) et de `docs/prd.md`.
> Une spec par user story. Groupe : Enregistrer une vidéo (`aidd_docs/tasks/enregistrer-une-video/`) · Plan associé : `PLAN-SPEC-US-040-enregistrer-ses-profils-d-export.md` (même dossier).
> La spec décrit **ce que** l'outil doit permettre, du point de vue de l'utilisateur. Le **comment** (pile, stockage, fichiers) est décidé dans le plan.
> Une question sans réponse s'écrit `TBD: <question précise>` à l'endroit concerné. Une spec verrouillée se lit sans se réécrire : un changement passe par une nouvelle US et sa spec.

**Statut** : verrouillée le 2026-12-22

## 1. Intention

- **Ce que l'utilisateur pourra faire** : dans la fenêtre d'export, le créateur règle la définition, la qualité de l'image et celle du son, enregistre le tout sous un nom et le retrouve aux exports suivants ; il peut aussi fixer un poids à ne pas dépasser.
- **User story** : US-040 – Enregistrer ses profils d'export
- **S'appuie sur** : `SPEC-US-039-exporter-la-video-selon-un-profil.md` (même dossier : choix du profil, profils fournis, vidéo exportée) · `aidd_docs/tasks/regler-et-memoriser/SPEC-US-017-creer-ses-prereglages.md` (règles de nom, mise à jour, suppression)
- **Remplace ou complète** : complète `SPEC-US-039-exporter-la-video-selon-un-profil.md` (la liste des profils gagne « Taille maximale » et les profils personnels)

## 2. Périmètre

**Inclus**
- Personnaliser un profil dans la fenêtre d'export et l'enregistrer sous un nom.
- Mettre à jour, renommer et supprimer un profil personnel.
- Le profil fourni « Taille maximale », avec sa limite de poids en Mo.

**Hors objectifs** (volontairement exclus)
- Importer, exporter ou partager des profils.
- Régler la fluidité : les vidéos de Wouzz sont à 30 images par seconde (US-024 pour la suite).
- Modifier ou supprimer un profil fourni.
- Une rubrique « Export » dans les Réglages.

## 3. Ce que l'utilisateur voit et fait

| Écran | Qui y accède | Ce qu'on y voit | Ce qu'on y fait | Présentation (choisie par la personne) |
|---|---|---|---|---|
| Le choix du profil | le créateur (jamais dans la vidéo) | en plus de US-039 : « Taille maximale » et son champ en Mo ; les profils personnels, après les profils fournis ; « Personnaliser » | choisir, saisir la limite, personnaliser, renommer ou supprimer un profil personnel | liste simple, comme US-039 ; renommage directement dans la liste ; suppression avec confirmation qui nomme le profil |
| Les réglages du profil | le créateur (jamais dans la vidéo) | sous la liste : définition, qualité de l'image ou limite de poids, qualité du son, nom | régler, « Enregistrer ce profil », « Mettre à jour » (profil personnel), ou exporter sans enregistrer | dans la fenêtre d'export, sous la liste |

**Maquettes** : sans maquette, suivre ces choix

**Situations à prévoir** : en attente — sans objet, l'enregistrement d'un profil est immédiat · rien à afficher — aucun profil personnel : seuls les profils fournis et « Personnaliser » s'affichent · échec — nom refusé, limite vide ou trop basse, écriture impossible : message, rien n'est écrasé · sur téléphone — sans objet

**Parcours principal**

```mermaid
flowchart LR
    A[Choix du profil] -->|YouTube, puis Personnaliser| B[Réglages du profil]
    B -->|définition 720p| C[Nom : « Formation interne »]
    C -->|Enregistrer ce profil| D[« Formation interne » dans la liste]
    D -->|Exporter| E[« TCD – épisode 1 (Formation interne).mp4 »]
```

## 4. Informations manipulées

### Profil d'export personnel

| Information | Obligatoire | Règle | Exemple |
|---|---|---|---|
| Nom | oui | 1 à 40 caractères, espaces du début et de la fin retirés ; unique sans tenir compte des majuscules, noms des profils fournis compris ; sans `\ / : * ? " < > \|`, car il entre dans le nom de la vidéo | « Formation interne » |
| Définition | oui | d'origine, 1080p ou 720p ; l'image n'est jamais agrandie | 720p |
| Qualité de l'image | oui, sauf avec une limite de poids | une jauge, de « plus léger » à « plus net » | au milieu |
| Limite de poids | non | remplace la qualité de l'image ; nombre entier de Mo, 1 au moins (1 Mo = 1 000 000 octets) | 25 Mo |
| Qualité du son | oui | légère, normale ou élevée | normale |
| Nombre | oui | 20 profils personnels au plus | 3 |

**Qui peut** : consulter le créateur · ajouter le créateur · modifier le créateur (réglages et nom) · supprimer le créateur

### Profil fourni « Taille maximale »

| Information | Obligatoire | Règle | Exemple |
|---|---|---|---|
| Limite de poids | oui | saisie à chaque export, préremplie avec la dernière valeur utilisée ; vide la première fois | 25 Mo |

**Qui peut** : consulter le créateur · modifier le créateur, la limite seulement · ajouter, supprimer personne

## 5. Règles métier

- Un profil personnel enregistré est proposé dès l'export suivant, y compris après la relance de Wouzz. — US-040
- Un profil porte un nom unique ; les profils fournis ne se modifient pas et ne se suppriment pas. — US-040
- Un nom vide, déjà pris, trop long ou contenant un caractère interdit est refusé avec un message ; rien n'est écrasé. — US-040
- 🔒 Avec une limite de poids, la vidéo exportée ne dépasse jamais cette limite. — US-040
- Une limite trop basse pour la vidéo est refusée avec un message ; aucun fichier n'est créé. — US-040
- Un profil contient la définition, la qualité de l'image ou une limite de poids, et la qualité du son. — décidé par vous
- Les profils se créent et se gèrent dans la fenêtre d'export. — décidé par vous
- La limite de « Taille maximale » se saisit à chaque export ; elle peut aussi s'enregistrer dans un profil personnel. — décidé par vous
- Des réglages personnalisés peuvent servir à un export sans être enregistrés. — ajout Pulse accepté
- Un profil personnel se renomme et se met à jour. — ajout Pulse accepté
- La suppression demande une confirmation qui nomme le profil ; les vidéos déjà exportées restent. — ajout Pulse accepté
- 20 profils personnels au plus. — ajout Pulse accepté
- Si le dernier profil utilisé a été supprimé, « YouTube » est présélectionné. — ajout Pulse accepté

## 6. Scénarios

```gherkin
# language: fr
Fonctionnalité: Enregistrer ses profils d'export

  Règle: Un profil enregistré est proposé aux exports suivants

    @US-040-1 @manuel
    Exemple: « YouTube » réduit à 720p et enregistré : « Formation interne » est proposé
      Étant donné le profil « YouTube » personnalisé en 720p
      Quand Karim l'enregistre sous « Formation interne »
      Alors « Formation interne » apparaît dans la liste des profils
      Et « YouTube » garde ses réglages

    @US-040-1 @manuel
    Exemple: Wouzz relancé : le profil est toujours là
      Étant donné « Formation interne » enregistré la veille
      Quand Karim relance Wouzz et ouvre « Exporter… »
      Alors « Formation interne » est proposé avec ses réglages

    @US-040-1 @manuel
    Exemple: Export avec un profil personnel : la vidéo porte son nom
      Étant donné « TCD – épisode 1.mp4 » en 1080p
      Quand Karim l'exporte avec « Formation interne »
      Alors « TCD – épisode 1 (Formation interne).mp4 » apparaît, en 720p

    @US-040-1 @manuel
    Exemple: Réglages non enregistrés : ils servent une seule fois
      Étant donné le profil « Léger » personnalisé avec un son de qualité élevée
      Quand Karim exporte sans enregistrer de profil
      Alors la vidéo suit ces réglages
      Et aucun profil ne s'ajoute à la liste

    @US-040-1 @manuel
    Exemple: « Mettre à jour » : le profil garde les nouveaux réglages
      Étant donné « Formation interne » en 720p, passé en 1080p
      Quand Karim clique sur « Mettre à jour »
      Alors « Formation interne » est en 1080p aux exports suivants

    @US-040-1 @manuel
    Exemple: « Formation interne » renommé « Intranet » : la liste suit
      Étant donné « Formation interne » dans la liste
      Quand Karim le renomme « Intranet »
      Alors « Intranet » le remplace dans la liste, avec les mêmes réglages

  Règle: Un nom refusé n'écrase rien

    @US-040-2 @integration
    Plan du scénario: Nom refusé : un message, rien d'écrasé
      Étant donné « Formation interne » déjà enregistré
      Quand Karim enregistre un profil sous <nom>
      Alors un message explique <raison>
      Et « Formation interne » garde ses réglages

      Exemples:
        | nom                   | raison                                  |
        | « »                   | qu'il faut un nom                       |
        | « Formation interne » | que ce nom est déjà pris                |
        | « formation interne » | que ce nom est déjà pris                |
        | « YouTube »           | que ce nom est déjà pris                |
        | « Web/mobile »        | que ce caractère est interdit           |
        | 41 caractères         | que le nom est trop long                |

    @US-040-2 @integration
    Exemple: 20 profils personnels : le 21e est refusé
      Étant donné 20 profils personnels enregistrés
      Quand Karim enregistre un profil sous « Atelier »
      Alors un message dit que 20 profils personnels au plus sont possibles

  Règle: Un profil fourni ne se supprime pas, un profil personnel se supprime après confirmation

    @US-040-3 @integration
    Exemple: « YouTube » : ni suppression ni modification
      Étant donné la liste des profils
      Quand Karim veut supprimer ou renommer « YouTube »
      Alors rien ne le permet

    @US-040-3 @manuel
    Exemple: Suppression confirmée : le profil disparaît, les vidéos restent
      Étant donné « TCD – épisode 1 (Intranet).mp4 » exportée avec « Intranet »
      Quand Karim supprime « Intranet » et confirme « Supprimer le profil Intranet ? »
      Alors « Intranet » disparaît de la liste
      Et la vidéo exportée est toujours là

    @US-040-3 @integration
    Exemple: Dernier profil utilisé supprimé : « YouTube » est présélectionné
      Étant donné « Intranet », dernier profil utilisé, puis supprimé
      Quand Karim ouvre « Exporter… »
      Alors « YouTube » est présélectionné

  Règle: Avec une limite de poids, la vidéo exportée ne la dépasse jamais

    @US-040-4 @integration
    Exemple: Limite de 25 Mo : le fichier pèse 25 Mo au plus
      Étant donné une vidéo de 4 min 12 s qui pèse 310 Mo
      Quand Claire l'exporte avec « Taille maximale » et 25 Mo
      Alors le fichier exporté pèse 25 Mo au plus

    @US-040-4 @integration
    Exemple: Limite trop basse : refusée avant l'export
      Étant donné une vidéo de 60 minutes
      Quand Claire l'exporte avec « Taille maximale » et 1 Mo
      Alors un message explique que la limite est trop basse pour cette vidéo
      Et aucun fichier n'est créé

    @US-040-4 @manuel
    Plan du scénario: Limite mal saisie : un message, l'export ne part pas
      Étant donné le profil « Taille maximale » choisi
      Quand Claire saisit <limite> et lance l'export
      Alors un message demande un nombre entier de Mo, 1 au moins

      Exemples:
        | limite |
        | vide   |
        | 0      |
        | -5     |
        | abc    |

    @US-040-4 @manuel
    Exemple: Dernière limite de 25 Mo : elle est préremplie
      Étant donné le dernier export « Taille maximale » de Claire fait avec 25 Mo
      Quand elle choisit de nouveau « Taille maximale »
      Alors le champ contient déjà 25 Mo
```

## 7. Données personnelles et accès (obligatoire)

1. **Quelles données personnelles sont nécessaires ?** Aucune : des noms de profil et des réglages, gardés sur le PC.
2. **Qui a le droit de voir quoi ?** Le créateur sur son PC ; la fenêtre d'export n'apparaît jamais dans les vidéos. Le nom du profil figure dans le nom de la vidéo exportée : un spectateur qui reçoit le fichier le voit.
3. **Que vit l'utilisateur qui remplit mal un formulaire ?** Un message clair à côté du champ dit pourquoi le nom ou la limite est refusé ; rien n'est enregistré ni écrasé, et ce qu'il a tapé reste dans le champ.

## 8. Ajouts proposés par Pulse

| Détail | Proposition | Pourquoi ça compte | Décision |
|---|---|---|---|
| Renommer | Changer le nom d'un profil personnel, mêmes règles que le nom | Corriger une faute sans tout refaire | accepté |
| Mettre à jour | Enregistrer de nouveaux réglages dans un profil personnel | Faire évoluer un profil sans en créer un second | accepté |
| Confirmation | La suppression nomme le profil et demande confirmation | Une suppression par erreur ne se rattrape pas | accepté |
| Limite de nombre | 20 profils personnels au plus | La liste reste lisible | accepté |
| Export sans enregistrer | Des réglages personnalisés servent à un export sans créer de profil | Un besoin ponctuel ne remplit pas la liste | accepté |
| Profil supprimé | Si le dernier profil utilisé a été supprimé, « YouTube » est présélectionné | Un profil valable est toujours choisi | accepté |

## 9. Terminé quand

- Le créateur enregistre ses réglages sous un nom et retrouve ce profil aux exports suivants, même après une relance.
- Un nom refusé lui est expliqué et rien n'est écrasé ; un profil fourni ne peut être ni modifié ni supprimé.
- Avec une limite de poids, le fichier exporté la respecte toujours, ou un message dit qu'elle est trop basse.

## 10. Questions en suspens

- aucune
