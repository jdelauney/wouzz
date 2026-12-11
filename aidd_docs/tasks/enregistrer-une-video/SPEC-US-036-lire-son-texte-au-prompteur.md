# Spécification – Wouzz – US-036 Lire son texte au prompteur

> Produit par `/pulse:spirc` (étape spec) le 2026-12-11 à partir de `US-036-lire-son-texte-au-prompteur.md` (même dossier) et de `docs/prd.md`.
> Une spec par user story. Groupe : Enregistrer une vidéo (`aidd_docs/tasks/enregistrer-une-video/`) · Plan associé : `PLAN-SPEC-US-036-lire-son-texte-au-prompteur.md` (même dossier).
> La spec décrit **ce que** l'outil doit permettre, du point de vue de l'utilisateur. Le **comment** est décidé dans le plan.

**Statut** : verrouillée le 2026-12-11 (validation déléguée : objectif du créateur « sans me poser de questions » ; les ajouts et choix de Pulse sont à revoir au test groupé)

## 1. Intention

- **Ce que l'utilisateur pourra faire** : écrire ou coller son texte dans un prompteur, puis le lire pendant qu'il défile, sans qu'il apparaisse dans la vidéo.
- **User story** : US-036 – Lire son texte au prompteur (demande d'origine : « une fonctionnalité style prompteur », d'après le projet « prompter »).
- **S'appuie sur** : `SPEC-US-004-enregistrer-l-ecran-avec-les-effets.md` (fenêtres de contrôle exclues de la capture), `aidd_docs/tasks/piloter-depuis-l-icone/SPEC-US-027-ouvrir-le-panneau-de-l-icone.md` (panneau), `aidd_docs/tasks/regler-et-memoriser/SPEC-US-018-personnaliser-les-raccourcis.md` (raccourcis).
- **Remplace ou complète** : aucune.

> **Révision du 2026-12-11, demandée par le créateur au test** (prime sur le reste de la spec en cas d'écart) :
> - La lecture est **identique** à celle du projet « prompter » : texte en Markdown (titres, gras, italique, souligné, listes, citations, commentaires affichés mais non lus) ; vitesse selon la longueur des mots et pauses de ponctuation ; granularité **Ligne par calques**, **Mot par mot** ou **Karaoké** ; mouvement **Translation fluide** ou **Fondu** ; surligneur du mot ou du bloc ; estompage haut et bas ; ligne de repère ; miroir ; compte à rebours ; molette ; touches (Espace, flèches, Page préc. et suiv., Début, M, F11) ; sections ; temps écoulé, total et restant ; reprise à la dernière position.
> - Toutes les **préférences du prompteur** sont dans la fenêtre Réglages, rubrique « Prompteur », avec les bornes et les valeurs d'origine de « prompter » (vitesse 20 à 600, 140 à l'origine ; taille 8 à 400 px, 48 à l'origine). Le prompteur ouvert les suit aussitôt.
> - L'**opacité de la fenêtre** du prompteur se règle de 20 à 100 % (100 % à l'origine), et sa **taille** et sa **position** sont retrouvées à l'ouverture suivante.
> - L'**opacité du fond** (0 à 100 %) et l'**opacité du texte** (20 à 100 %) se règlent à part, en plus de celle de la fenêtre.
> - La barre de commandes s'ouvre tout en bas de la fenêtre, à la place de l'icône, et porte un bouton **Fermer** qui la cache.
> - En lecture, les commandes sont **petites et cachées** : elles apparaissent seulement au clic sur une icône « Commandes ».
> - Écarts voulus avec « prompter » : la protection contre la capture est toujours active (règle de Wouzz), la zone de lecture s'ajuste à la fenêtre si elle est plus petite que le nombre de lignes demandé, et la bibliothèque de fichiers, l'import et l'export ne font pas partie de la lecture.

## 2. Périmètre

**Inclus**
- Une entrée « Prompteur » dans le panneau de l'icône, qui ouvre le prompteur.
- Le prompteur : une fenêtre de contrôle toujours au premier plan, déplaçable et redimensionnable, jamais dans la vidéo.
- Deux vues : « Écrire » (le texte, avec un compteur de caractères) et « Lire » (le texte qui défile vers une ligne de lecture).
- En lecture : lecture et pause, recommencer, vitesse en mots par minute, taille du texte.
- Un raccourci, Ctrl + Alt + Pavé 5 à l'origine, personnalisable (US-018), pour lire ou mettre en pause depuis n'importe quelle application.
- Le texte, la vitesse et la taille du texte sont gardés d'une session à l'autre.

**Hors objectifs** (volontairement exclus)
- Ouverture d'un fichier Markdown, bibliothèque de textes, défilement piloté par la voix.
- Plusieurs textes à la fois.

## 3. Ce que l'utilisateur voit et fait

| Écran | Qui y accède | Ce qu'on y voit | Ce qu'on y fait | Présentation (choisie par la personne) |
|---|---|---|---|---|
| Panneau de l'icône | le créateur | une entrée « Prompteur » au-dessus de « Réglages » | ouvrir le prompteur (ou le ramener devant s'il est ouvert) | bouton du panneau, comme « Réglages » |
| Prompteur, vue « Écrire » | le créateur | une grande zone de texte, le compteur « 1 240 / 20 000 », le bouton « Lire » | écrire, coller, passer en lecture | zone de texte pleine fenêtre (proposé par Pulse) |
| Prompteur, vue « Lire » | le créateur | le texte en grand, une ligne de lecture au tiers haut, en bas : Lecture/Pause, Recommencer, vitesse (− 140 mots/min +), taille (A− A+), « Écrire » | lire, mettre en pause, recommencer, régler vitesse et taille, revenir à l'écriture | texte clair sur fond sombre, commandes en bas (proposé par Pulse) |

**Maquettes** : sans maquette, suivre ces choix (rythme rapide).

**Situations à prévoir** : en attente : sans objet · rien à afficher : prompteur vide → « Écrivez ou collez votre texte » et « Lire » inactif · échec : si le prompteur ne peut pas être caché de la capture, il ne s'ouvre pas et un message le dit · fin du texte : le défilement s'arrête, « Recommencer » reste proposé · pendant un enregistrement : tout reste utilisable, rien n'apparaît dans la vidéo.

**Parcours principal**

```mermaid
flowchart LR
    A[Panneau de l'icône] -->|Prompteur| B[Vue Écrire]
    B -->|coller le texte, Lire| C[Vue Lire]
    C -->|Ctrl + Alt + Pavé 5| D[Le texte défile]
    D -->|Ctrl + Alt + Pavé 5| E[Pause au même endroit]
```

## 4. Informations manipulées

### Texte du prompteur

| Information | Obligatoire | Règle | Exemple |
|---|---|---|---|
| Texte | non | 20 000 caractères au plus ; les sauts de ligne sont gardés | « Bonjour ! Aujourd'hui, on crée une facture dans Atelier Compta… » |
| Vitesse | oui | 60 à 300 mots par minute, par pas de 10 ; 140 à l'origine | 140 |
| Taille du texte | oui | 24 à 72, par pas de 4 ; 40 à l'origine | 48 |

**Qui peut** : consulter, ajouter, modifier, supprimer : le créateur seul, sur son PC (le texte reste dans les fichiers de Wouzz, jamais envoyé).

## 5. Règles métier

- Le prompteur est une fenêtre de contrôle : visible par le créateur, jamais dans la vidéo ; s'il ne peut pas être caché de la capture, il ne s'ouvre pas. — US-036
- Le texte défile en continu à la vitesse choisie ; la pause le fige, la reprise repart du même endroit. — US-036
- 🔒 Le texte gardé n'est jamais tronqué en silence : au-delà de 20 000 caractères, la saisie s'arrête et le compteur le signale. — US-036

## 6. Scénarios

```gherkin
# language: fr
Fonctionnalité: Lire son texte au prompteur

  Règle: Le prompteur défile à la vitesse choisie, jamais dans la vidéo

    @US-036-1 @manuel
    Exemple: Texte de 380 mots lu à 140 mots par minute, absent de la vidéo
      Étant donné le texte de « Créer une facture dans Atelier Compta » (380 mots) dans le prompteur
      Et un enregistrement en cours
      Quand Camille lance la lecture
      Alors le texte défile de façon continue vers la ligne de lecture
      Et la vidéo enregistrée ne montre jamais le prompteur

    @US-036-2 @manuel
    Exemple: Ctrl + Alt + Pavé 5 met en pause puis reprend, depuis une autre application
      Étant donné la lecture en cours et le navigateur au premier plan
      Quand Camille appuie sur Ctrl + Alt + Pavé 5
      Alors le défilement s'arrête
      Et il reprend au même endroit au Ctrl + Alt + Pavé 5 suivant

    @US-036-2 @integration
    Exemple: Le raccourci du prompteur vaut Ctrl + Alt + Pavé 5 à l'origine, sans conflit
      Étant donné les raccourcis d'origine de Wouzz
      Quand on lit le raccourci « Prompteur : lire ou mettre en pause »
      Alors il vaut Ctrl + Alt + Pavé 5
      Et aucune autre action n'a ce raccourci

  Règle: Le texte est gardé, jamais tronqué en silence

    @US-036-3 @integration
    Exemple: Texte, vitesse et taille relus après un redémarrage
      Étant donné le texte « Bonjour ! Aujourd'hui, on crée une facture. », la vitesse 160 et la taille 48 enregistrés
      Quand Wouzz relit le prompteur
      Alors il retrouve ce texte, la vitesse 160 et la taille 48

    @US-036-4 @integration
    Exemple: Texte de 20 001 caractères refusé, l'ancien texte est gardé
      Étant donné le texte « Bonjour ! » enregistré
      Quand le prompteur demande d'enregistrer un texte de 20 001 caractères
      Alors la demande est refusée
      Et le texte gardé reste « Bonjour ! »

    @US-036-4 @manuel
    Exemple: Prompteur vide : lecture impossible, invitation à écrire
      Étant donné un prompteur sans texte
      Quand Camille ouvre la vue « Écrire »
      Alors elle voit « Écrivez ou collez votre texte » et le bouton « Lire » est inactif

  Règle: La lecture et ses préférences sont celles de « prompter » (révision du 2026-12-11)

    @US-036-6 @integration
    Exemple: La lecture reprend où elle s'était arrêtée
      Étant donné une lecture arrêtée au milieu du texte
      Quand Camille ouvre de nouveau la vue « Lire »
      Alors la lecture reprend à la même position

    @US-036-7 @integration
    Exemple: Préférences relues après un redémarrage
      Étant donné le mode Karaoké, la vitesse 180 et la taille 60 enregistrés depuis les Réglages
      Quand Wouzz relit les préférences du prompteur
      Alors il retrouve Karaoké, 180 et 60

    @US-036-7 @integration
    Exemple: Valeur hors bornes refusée, les anciennes préférences sont gardées
      Étant donné les préférences d'origine
      Quand une vitesse de 900 mots par minute est demandée
      Alors la demande est refusée et la vitesse reste 140

    @US-036-5 @manuel
    Exemple: Karaoké : la couleur balaie chaque mot au fil de la lecture
      Étant donné la granularité Karaoké
      Quand Camille lance la lecture
      Alors la couleur balaie chaque mot de gauche à droite, plus longtemps sur un mot long

    @US-036-8 @manuel
    Exemple: Commandes cachées, ouvertes par l'icône
      Étant donné la vue « Lire »
      Quand Camille clique sur l'icône « Commandes »
      Alors les petits boutons apparaissent, et un second clic les cache
```

## 7. Données personnelles et accès (obligatoire)

1. **Quelles données personnelles sont nécessaires ?** aucune exigée ; le texte peut en contenir (le créateur l'écrit). Il reste sur le PC, dans les fichiers de Wouzz, jamais envoyé ni journalisé.
2. **Qui a le droit de voir quoi ?** le créateur seul ; seule la fenêtre du prompteur lit et écrit le texte.
3. **Que vit l'utilisateur qui remplit mal un formulaire ?** au-delà de 20 000 caractères, la saisie s'arrête et le compteur passe en couleur d'erreur ; vitesse et taille restent dans leurs bornes (boutons − et + inactifs aux bornes).

## 8. Ajouts proposés par Pulse

| Détail | Proposition | Pourquoi ça compte | Décision |
|---|---|---|---|
| Ouverture | entrée « Prompteur » dans le panneau de l'icône | un seul endroit pour tout piloter (US-027) | accepté (validation déléguée) |
| Raccourci | Ctrl + Alt + Pavé 5, personnalisable | lire ou pauser sans quitter l'application montrée | accepté (validation déléguée) |
| Gardé | texte, vitesse et taille gardés | on prépare son texte la veille | accepté (validation déléguée) |
| Limite | 20 000 caractères au plus | environ 3 000 mots, 20 minutes de lecture | accepté (validation déléguée) |
| Refus de s'ouvrir | pas de prompteur si la capture ne peut pas le cacher | le texte ne doit jamais apparaître dans la vidéo | accepté (validation déléguée) |

## 9. Terminé quand

- Le créateur ouvre le prompteur depuis le panneau, y colle son texte et le lit pendant qu'il défile à la vitesse choisie.
- Ctrl + Alt + Pavé 5 met en pause et reprend depuis n'importe quelle application.
- Le prompteur n'apparaît jamais dans la vidéo ; le texte est retrouvé au lancement suivant.

## 10. Questions en suspens

- aucune
