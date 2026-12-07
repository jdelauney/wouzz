# Spécification – Wouzz – US-011 Montrer sa caméra dans une bulle

> Produit par `/pulse:spec` le 2026-12-07 à partir de `US-011-montrer-sa-camera-dans-une-bulle.md` (même dossier) et de `docs/prd.md`.
> Une spec par user story. Groupe : Caméra et sous-titres (`aidd_docs/tasks/camera-et-sous-titres/`) · Plan associé : `PLAN-SPEC-US-011-montrer-sa-camera-dans-une-bulle.md` (même dossier).
> La spec décrit **ce que** l'outil doit permettre, du point de vue de l'utilisateur. Le **comment** (pile, stockage, fichiers) est décidé dans le plan.
> Une question sans réponse s'écrit `TBD: <question précise>` à l'endroit concerné. Une spec verrouillée se lit sans se réécrire : un changement passe par une nouvelle US et sa spec.

**Statut** : verrouillée le 2026-12-07

## 1. Intention

- **Ce que l'utilisateur pourra faire** : le créateur active la bulle caméra : l'image de sa webcam apparaît dans un médaillon rond posé sur l'écran, qu'il déplace et redimensionne à la souris ; la vidéo la montre exactement là où il l'a placée.
- **User story** : US-011 – Montrer sa caméra dans une bulle
- **S'appuie sur** : `aidd_docs/tasks/enregistrer-une-video/SPEC-US-004-enregistrer-l-ecran-avec-les-effets.md` (effets incrustés dans la vidéo, écran du curseur) · `aidd_docs/tasks/enregistrer-une-video/SPEC-US-005-ajouter-la-voix-du-micro.md` (accès refusé par Windows et comment l'autoriser) · `aidd_docs/tasks/enregistrer-une-video/SPEC-US-014-ajouter-le-son-du-pc.md` (case du menu de l'icône)
- **Remplace ou complète** : aucune

## 2. Périmètre

**Inclus**
- Activer et désactiver la bulle caméra.
- La webcam dans un médaillon rond, à l'écran et dans la vidéo.
- Déplacer et redimensionner la bulle à la souris.
- Un message clair sans webcam, webcam occupée ou accès refusé.

**Hors objectifs** (volontairement exclus)
- Flou d'arrière-plan, formes de bulle, choix de la caméra (US-016).
- Interrupteur de la bulle dans le panneau de l'icône (US-028).
- Enregistrer la caméra seule, sans l'écran : non prévu.

## 3. Ce que l'utilisateur voit et fait

| Écran | Qui y accède | Ce qu'on y voit | Ce qu'on y fait | Présentation (choisie par la personne) |
|---|---|---|---|---|
| La bulle caméra | le créateur (et le spectateur, dans les vidéos) | un médaillon rond avec l'image de la webcam, liseré sombre ; en bas à droite à la première activation | la déplacer en la faisant glisser ; la redimensionner | sans objet |
| L'activation | le créateur | la case « Bulle caméra » du menu de l'icône, décochée à chaque lancement | cocher, décocher | sans objet |
| Le message d'erreur | le créateur (jamais dans la vidéo) | une petite fenêtre de Wouzz, comme l'avertissement du micro : « Aucune caméra trouvée », « La caméra est utilisée par une autre application » ou l'accès refusé et comment l'autoriser | « Ouvrir les paramètres de la caméra » (accès refusé), « Fermer » | sans objet |

**Maquettes** : sans maquette, suivre ces choix

**Situations à prévoir** : en attente — la webcam met un instant à s'allumer : la bulle apparaît avec un fond sombre, puis l'image · rien à afficher — aucune webcam : message · échec — webcam utilisée par une autre application, accès refusé par Windows : message qui dit quoi faire · sur téléphone — sans objet

**Parcours principal**

```mermaid
flowchart LR
    A[Activer la bulle] -->|webcam disponible| B[Médaillon en bas à droite]
    A -->|aucune webcam / occupée / refusée| E[Message qui explique]
    B -->|glisser, redimensionner| C[Bulle à sa place]
    C -->|enregistrer| D[Vidéo : bulle au même endroit]
```

## 4. Informations manipulées

### Bulle caméra

| Information | Obligatoire | Règle | Exemple |
|---|---|---|---|
| Active | oui | active ou non | active |
| Place | oui | position sur l'écran ; en bas à droite, à 24 px des bords, à la première activation ; gardée d'un lancement à l'autre | en bas à gauche |
| Taille | oui | diamètre de 120 à 400 px ; 200 px au départ ; réglée à la molette ; gardée d'un lancement à l'autre | 240 px |
| Image | oui | l'image de la webcam par défaut de Windows, jamais enregistrée hors de la vidéo | le visage de Claire |

**Qui peut** : consulter le créateur et le spectateur (à l'écran, dans la vidéo) · ajouter — · modifier le créateur (activer, déplacer, redimensionner) · supprimer —

## 5. Règles métier

- La bulle caméra apparaît dans la vidéo à l'endroit où le créateur l'a placée, à la taille qu'il a choisie. — US-011
- La bulle garde sa place et sa taille après un déplacement ou un redimensionnement. — US-011
- Sans webcam, webcam occupée ou accès refusé, un message l'explique et dit quoi faire. — US-011
- La bulle s'active par la case « Bulle caméra » du menu de l'icône. — décidé par vous
- Le message d'erreur s'affiche dans une petite fenêtre de Wouzz, jamais dans la vidéo. — décidé par vous
- La place et la taille de la bulle sont gardées d'un lancement de Wouzz à l'autre. — décidé par vous
- L'image est en miroir, à l'écran et dans la vidéo. — ajout Pulse accepté
- Couper les effets masque la bulle et éteint la webcam. — ajout Pulse accepté
- La bulle se redimensionne à la molette, curseur posé dessus. — ajout Pulse accepté
- La bulle est désactivée à chaque lancement de Wouzz. — ajout Pulse accepté

## 6. Scénarios

```gherkin
# language: fr
Fonctionnalité: Montrer sa caméra dans une bulle

  Règle: La bulle apparaît dans la vidéo à l'endroit où le créateur l'a placée

    @US-011-1 @manuel
    Exemple: Bulle activée : le visage de Claire apparaît en bas à droite
      Étant donné une webcam branchée et libre
      Quand Claire coche « Bulle caméra » dans le menu de l'icône
      Alors son visage apparaît dans un médaillon rond, en bas à droite de l'écran

    @US-011-1 @manuel
    Exemple: Bulle déplacée en bas à gauche : la vidéo la montre en bas à gauche
      Étant donné la bulle affichée en bas à droite
      Quand Claire la glisse en bas à gauche puis enregistre une minute
      Alors la vidéo montre la bulle en bas à gauche, à la même taille

  Règle: La bulle garde sa place et sa taille

    @US-011-2 @manuel
    Exemple: Bulle agrandie : elle garde sa nouvelle taille
      Étant donné la bulle de 200 px
      Quand Claire l'agrandit à environ 300 px à la molette
      Alors la bulle reste à 300 px, au même endroit

    @US-011-2 @manuel
    Plan du scénario: La taille de la bulle reste entre 120 et 400 px
      Étant donné la bulle de <avant> px
      Quand Claire tente de la <geste>
      Alors la bulle mesure <après> px

      Exemples:
        | avant | geste                  | après |
        | 400   | agrandir encore        | 400   |
        | 120   | rétrécir encore        | 120   |

  Règle: Sans webcam utilisable, un message l'explique

    @US-011-3 @manuel
    Exemple: Aucune webcam : un message le dit
      Étant donné aucune webcam branchée
      Quand Claire active la bulle caméra
      Alors un message dit « Aucune caméra trouvée »
      Et aucune bulle n'apparaît

    @US-011-3 @manuel
    Exemple: Webcam utilisée par Teams : un message le dit
      Étant donné la webcam utilisée par une réunion Teams
      Quand Claire active la bulle caméra
      Alors un message dit que la caméra est utilisée par une autre application

    @US-011-3 @manuel
    Exemple: Accès à la caméra refusé par Windows : un message dit comment l'autoriser
      Étant donné l'accès à la caméra refusé dans les paramètres de confidentialité de Windows
      Quand Claire active la bulle caméra
      Alors un message explique comment autoriser la caméra

  Règle: La bulle reprend sa place, suit l'état des effets et ne s'allume jamais par surprise

    @US-011-2 @manuel
    Exemple: Wouzz relancé : la bulle, réactivée, revient en bas à gauche, à 300 px
      Étant donné la bulle placée en bas à gauche, à 300 px, puis Wouzz quitté
      Quand Claire relance Wouzz et coche « Bulle caméra »
      Alors la bulle apparaît en bas à gauche, à 300 px

    @US-011-1 @manuel
    Exemple: Wouzz relancé : la bulle est désactivée, la webcam éteinte
      Étant donné la bulle active quand Claire a quitté Wouzz
      Quand Claire relance Wouzz
      Alors aucune bulle n'apparaît et le voyant de la webcam reste éteint

    @US-011-1 @manuel
    Exemple: Claire lève la main droite : la bulle la montre du côté droit
      Étant donné la bulle active
      Quand Claire lève la main droite
      Alors la bulle montre la main levée du côté droit, comme dans une glace

    @US-011-1 @manuel
    Exemple: Effets coupés : la bulle disparaît et la webcam s'éteint
      Étant donné la bulle active
      Quand Claire coupe les effets depuis l'icône près de l'horloge
      Alors la bulle disparaît et le voyant de la webcam s'éteint
```

## 7. Données personnelles et accès (obligatoire)

1. **Quelles données personnelles sont nécessaires ?** L'image du visage du créateur, seulement pendant que la bulle est active, seulement à l'écran et dans la vidéo ; aucune image n'est gardée ailleurs, rien n'est envoyé (100 % local).
2. **Qui a le droit de voir quoi ?** Le créateur sur son PC ; la bulle est visible de tous ceux qui voient l'écran, et dans les vidéos. La webcam ne s'allume que bulle active ; son voyant le montre.
3. **Que vit l'utilisateur qui remplit mal un formulaire ?** Sans objet : aucun formulaire dans cette US.

## 8. Ajouts proposés par Pulse

| Détail | Proposition | Pourquoi ça compte | Décision |
|---|---|---|---|
| Miroir | L'image est en miroir, comme dans une glace, à l'écran et dans la vidéo | Le créateur se voit comme il en a l'habitude ; ses gestes vont du bon côté | accepté |
| Effets coupés | Couper les effets masque aussi la bulle et éteint la webcam | Un seul geste pour un écran propre ; la caméra ne reste pas allumée sans raison | accepté |
| Redimensionner | La bulle se redimensionne à la molette, curseur posé dessus | Une bulle ronde n'a pas de coin à tirer | accepté |
| Lancement | La bulle est désactivée à chaque lancement de Wouzz | La webcam ne s'allume jamais par surprise | accepté |

## 9. Terminé quand

- Activée, la bulle montre la webcam dans un médaillon rond, à l'écran et dans la vidéo, au même endroit et à la même taille.
- Le créateur la déplace et la redimensionne à la souris ; elle garde sa place et sa taille.
- Sans webcam, webcam occupée ou accès refusé, un message clair dit quoi faire.

## 10. Questions en suspens

- aucune
