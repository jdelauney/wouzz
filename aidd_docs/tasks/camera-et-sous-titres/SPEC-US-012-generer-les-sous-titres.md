# Spécification – Wouzz – US-012 Générer les sous-titres en français

> Produit par `/pulse:spec` le 2026-12-07 à partir de `US-012-generer-les-sous-titres.md` (même dossier) et de `docs/prd.md`.
> Une spec par user story. Groupe : Caméra et sous-titres (`aidd_docs/tasks/camera-et-sous-titres/`) · Plan associé : `PLAN-SPEC-US-012-generer-les-sous-titres.md` (même dossier).
> La spec décrit **ce que** l'outil doit permettre, du point de vue de l'utilisateur. Le **comment** (pile, stockage, fichiers) est décidé dans le plan.
> Une question sans réponse s'écrit `TBD: <question précise>` à l'endroit concerné. Une spec verrouillée se lit sans se réécrire : un changement passe par une nouvelle US et sa spec.

**Statut** : verrouillée le 2026-12-07

## 1. Intention

- **Ce que l'utilisateur pourra faire** : avec « Sous-titres » coché, le créateur obtient, après l'arrêt de l'enregistrement, un fichier de sous-titres `.srt` en français, calé sur sa voix, à côté de la vidéo, sans que rien ne quitte son PC.
- **User story** : US-012 – Générer les sous-titres en français
- **S'appuie sur** : `aidd_docs/tasks/enregistrer-une-video/SPEC-US-005-ajouter-la-voix-du-micro.md` (voix, « Enregistrer sans voix ») · `aidd_docs/tasks/enregistrer-une-video/SPEC-US-006-retrouver-la-video-a-la-fin.md` (fenêtre de fin, nom et renommage de la vidéo) · `aidd_docs/tasks/enregistrer-une-video/SPEC-US-014-ajouter-le-son-du-pc.md` (case du menu de l'icône, son du PC)
- **Remplace ou complète** : aucune

## 2. Périmètre

**Inclus**
- Choisir de générer ou non les sous-titres.
- Après l'arrêt, transcrire en français ce que dit le créateur, sur le PC, et suivre l'avancement.
- Un fichier `.srt` du même nom que la vidéo, dans le même dossier.
- Un message quand aucune parole n'est détectée, sans fichier vide.

**Hors objectifs** (volontairement exclus)
- Incruster les sous-titres dans la vidéo (US-013).
- Sous-titres en direct pendant l'enregistrement (US-026).
- Autres langues que le français (En attente dans le PRD).
- Corriger le texte des sous-titres dans Wouzz.
- Transcription en ligne : exclue du projet.

## 3. Ce que l'utilisateur voit et fait

| Écran | Qui y accède | Ce qu'on y voit | Ce qu'on y fait | Présentation (choisie par la personne) |
|---|---|---|---|---|
| Le choix « Sous-titres » | le créateur | la case « Sous-titres » du menu de l'icône, gardée d'un lancement à l'autre | cocher, décocher | sans objet |
| Le téléchargement du modèle | le créateur (jamais dans la vidéo) | à la première coche : une petite fenêtre de Wouzz qui annonce le téléchargement et sa taille, puis son avancement ; hors ligne : un message | « Télécharger », « Annuler » | sans objet |
| L'avancement de la transcription | le créateur (jamais dans la vidéo) | dans la fenêtre de fin de la vidéo, sous son nom : « Transcription… 45 % » | « Annuler » | sans objet |
| La fin de la transcription | le créateur | dans la fenêtre de fin : le fichier `.srt` créé, ou « Aucune parole détectée » | ouvrir le dossier (comme la vidéo) | sans objet |

**Maquettes** : sans maquette, suivre ces choix

**Situations à prévoir** : en attente — le téléchargement du modèle, puis la transcription, prennent du temps : leur avancement en pourcentage · rien à afficher — vidéo sans voix ou silencieuse : « Aucune parole détectée », aucun fichier · échec — modèle à télécharger sans connexion : message, la case reste décochée ; téléchargement interrompu ou fichier abîmé : message, rien n'est gardé ; transcription impossible (place sur le disque) : message clair, la vidéo reste intacte · sur téléphone — sans objet

**Parcours principal**

```mermaid
flowchart LR
    M[Première coche] -->|télécharger le modèle, une fois| A
    A[« Sous-titres » coché] -->|enregistrer puis arrêter| B[Transcription… 45 %]
    B -->|parole trouvée| C[Fichier .srt à côté de la vidéo]
    B -->|aucune parole| D[« Aucune parole détectée »]
```

## 4. Informations manipulées

### Sous-titres d'une vidéo

| Information | Obligatoire | Règle | Exemple |
|---|---|---|---|
| Fichier | oui | même nom que la vidéo, extension `.srt`, même dossier | `TCD – épisode 1.srt` |
| Répliques | oui (au moins une) | texte en français, chacune avec son début et sa fin, calées sur la voix | `00:01:12,400 --> 00:01:15,900` « On insère un tableau croisé dynamique. » |
| Avancement | oui pendant la transcription | de 0 à 100 % | 45 % |

### Modèle de transcription

| Information | Obligatoire | Règle | Exemple |
|---|---|---|---|
| Présence | oui pour transcrire | téléchargé une fois, à la première coche de « Sous-titres », puis gardé sur le PC | présent |
| Taille annoncée | oui | affichée avant le téléchargement | « environ 470 Mo » |

**Qui peut (modèle)** : consulter — · ajouter Wouzz, après accord du créateur · modifier — · supprimer —

**Qui peut** : consulter le créateur (et le spectateur, si le créateur publie le fichier) · ajouter Wouzz, à la demande du créateur · modifier — (hors objectif) · supprimer le créateur, hors de Wouzz

## 5. Règles métier

- La transcription se fait entièrement sur le PC : aucun son ni texte ne quitte l'ordinateur. — US-012
- « Sous-titres » coché, l'arrêt de l'enregistrement produit un fichier `.srt` en français, calé sur la voix, à côté de la vidéo. — US-012
- Sans parole détectée, un message le dit et aucun fichier vide n'est créé. — US-012
- La transcription fonctionne sans connexion Internet. — US-012
- Les sous-titres reprennent ce que dit le créateur (glossaire). — glossaire
- La case « Sous-titres » se trouve dans le menu de l'icône et garde son état d'un lancement à l'autre. — décidé par vous
- L'avancement et le résultat de la transcription s'affichent dans la fenêtre de fin de la vidéo. — décidé par vous
- Le modèle de transcription est téléchargé une seule fois ; c'est le seul accès réseau de Wouzz, en lecture seule. — décidé par vous
- Pour une vidéo de 8 minutes, la transcription dure au plus 8 minutes sur le PC du créateur. — décidé par vous
- Seule la voix du micro est transcrite, jamais le son du PC. — ajout Pulse accepté
- Une réplique tient en deux lignes de 42 caractères environ et reste affichée de 1 à 7 secondes. — ajout Pulse accepté
- Renommer la vidéo dans la fenêtre de fin renomme aussi son `.srt`. — ajout Pulse accepté
- « Annuler » arrête la transcription ; la vidéo reste intacte et aucun `.srt` n'est créé. — ajout Pulse accepté
- Le téléchargement du modèle est annoncé avec sa taille et attend l'accord du créateur. — ajout Pulse accepté

## 6. Scénarios

```gherkin
# language: fr
Fonctionnalité: Générer les sous-titres en français

  Règle: « Sous-titres » coché, l'arrêt produit un .srt en français calé sur la voix

    @US-012-1 @manuel
    Exemple: Tutoriel de 8 minutes : le .srt apparaît à côté de la vidéo
      Étant donné « Sous-titres » coché
      Et Claire qui enregistre un tutoriel de 8 minutes sur les tableaux croisés dynamiques
      Quand elle arrête l'enregistrement
      Alors l'avancement de la transcription s'affiche
      Et le fichier « TCD – épisode 1.srt » apparaît à côté de la vidéo, « tableau croisé dynamique » correctement écrit

    @US-012-1 @manuel
    Exemple: Réplique dite à 1 min 12 : elle apparaît à 1 min 12 dans le lecteur
      Étant donné la vidéo et son .srt ouverts dans un lecteur
      Quand la vidéo arrive à 1 min 12, où Claire dit « On insère un tableau croisé dynamique »
      Alors cette réplique s'affiche à ce moment, à une demi-seconde près

    @US-012-1 @manuel
    Exemple: Tutoriel de 8 minutes : transcription finie en 8 minutes au plus
      Étant donné « Sous-titres » coché et un tutoriel de 8 minutes
      Quand Claire arrête l'enregistrement
      Alors le .srt est créé moins de 8 minutes après l'arrêt

    @US-012-1 @manuel
    Exemple: Son du PC coché, vidéo YouTube montrée : ses paroles n'entrent pas dans les sous-titres
      Étant donné « Sous-titres » et « Son du PC » cochés
      Et une vidéo YouTube qui parle pendant que Claire se tait
      Quand la transcription se termine
      Alors le .srt contient seulement ce que Claire a dit

    @US-012-1 @manuel
    Exemple: Vidéo renommée « TCD – épisode 2 » : le .srt suit
      Étant donné la vidéo « TCD – épisode 1 » et son .srt
      Quand Claire renomme la vidéo « TCD – épisode 2 » dans la fenêtre de fin
      Alors le fichier « TCD – épisode 2.srt » est à côté de la vidéo

    @US-012-1 @manuel
    Exemple: Transcription annulée à 30 % : aucun .srt, vidéo intacte
      Étant donné « Transcription… 30 % » dans la fenêtre de fin
      Quand Claire clique sur « Annuler »
      Alors la transcription s'arrête, aucun .srt n'est créé et la vidéo se lit normalement

    @US-012-1 @manuel
    Exemple: Phrase de 120 caractères : coupée en répliques de deux lignes au plus
      Étant donné Claire qui dit une longue phrase de 120 caractères
      Quand la transcription se termine
      Alors aucune réplique du .srt ne dépasse deux lignes d'environ 42 caractères

    @US-012-1 @manuel
    Exemple: « Sous-titres » décoché : aucun .srt
      Étant donné « Sous-titres » décoché
      Quand Claire arrête l'enregistrement
      Alors aucune transcription ne démarre et aucun fichier .srt n'est créé

  Règle: La transcription reste sur le PC, même sans Internet

    @US-012-2 @manuel
    Exemple: PC hors ligne : la transcription aboutit
      Étant donné le PC sans connexion Internet (mode Avion)
      Quand la transcription démarre après l'arrêt
      Alors elle aboutit normalement et le .srt est créé

    @US-012-2 @manuel
    Exemple: Première coche : le téléchargement du modèle est annoncé avec sa taille
      Étant donné le modèle jamais téléchargé et le PC connecté
      Quand Claire coche « Sous-titres » pour la première fois
      Alors une fenêtre annonce le téléchargement et sa taille
      Et rien ne se télécharge avant qu'elle clique sur « Télécharger »

    @US-012-2 @manuel
    Exemple: Première coche hors ligne : un message, la case reste décochée
      Étant donné le modèle jamais téléchargé et le PC en mode Avion
      Quand Claire coche « Sous-titres »
      Alors un message dit qu'il faut une connexion une seule fois pour télécharger le modèle
      Et la case reste décochée

    @US-012-2 @manuel
    Exemple: Wouzz relancé : « Sous-titres » toujours coché
      Étant donné « Sous-titres » coché quand Claire a quitté Wouzz
      Quand elle relance Wouzz
      Alors la case « Sous-titres » est cochée

  Règle: Sans parole, un message et aucun fichier vide

    @US-012-3 @manuel
    Exemple: Vidéo enregistrée sans voix : « Aucune parole détectée »
      Étant donné « Sous-titres » coché et un enregistrement « sans voix »
      Quand la transcription se termine
      Alors un message dit « Aucune parole détectée »
      Et aucun fichier .srt n'est créé

    @US-012-3 @manuel
    Exemple: Une minute de silence au micro : « Aucune parole détectée »
      Étant donné « Sous-titres » coché et Claire qui ne parle pas pendant une minute d'enregistrement
      Quand la transcription se termine
      Alors un message dit « Aucune parole détectée »
      Et aucun fichier .srt n'est créé
```

## 7. Données personnelles et accès (obligatoire)

1. **Quelles données personnelles sont nécessaires ?** La voix du créateur (déjà dans la vidéo) et le texte de ce qu'il dit, dans le `.srt` seulement ; rien n'est gardé ailleurs, rien n'est envoyé (100 % local, hors ligne compris). Le seul accès réseau, le téléchargement du modèle, ne transmet aucune donnée du créateur.
2. **Qui a le droit de voir quoi ?** Le créateur sur son PC ; le spectateur seulement si le créateur publie le fichier.
3. **Que vit l'utilisateur qui remplit mal un formulaire ?** Sans objet : aucun formulaire dans cette US.

## 8. Ajouts proposés par Pulse

| Détail | Proposition | Pourquoi ça compte | Décision |
|---|---|---|---|
| Voix seule | Seule la voix du micro est transcrite, jamais le son du PC | Une vidéo YouTube montrée ou une alerte ne finit pas dans les sous-titres | accepté |
| Lisibilité | Deux lignes au plus par réplique, 42 caractères par ligne environ, chaque réplique affichée de 1 à 7 secondes | Les normes usuelles des sous-titres : lisibles sur un téléphone comme sur un téléviseur | accepté |
| Renommage | Renommer la vidéo dans la fenêtre de fin renomme aussi son `.srt` | Le lecteur ne retrouve les sous-titres que s'ils portent le même nom | accepté |
| Annuler | Un bouton « Annuler » arrête la transcription ; la vidéo reste intacte, aucun `.srt` | Une transcription longue lancée par erreur ne bloque pas le PC | accepté |
| Téléchargement annoncé | Le modèle se télécharge à la première coche, après confirmation (taille indiquée), avec son avancement ; hors ligne : un message, la case reste décochée | Le créateur sait ce qui arrive sur son PC et pourquoi | accepté |

## 9. Terminé quand

- « Sous-titres » coché, l'arrêt d'un enregistrement donne un fichier `.srt` en français, du même nom que la vidéo, calé sur la voix.
- Une fois le modèle téléchargé, la transcription aboutit PC hors ligne, en moins de temps que la durée de la vidéo.
- Sans parole, un message le dit et aucun fichier vide n'apparaît.

## 10. Questions en suspens

- aucune
