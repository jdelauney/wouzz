# Spécification – Wouzz – US-028 Couper un effet à la fois depuis le panneau

> Produit par `/pulse:spec` le 2026-12-07 à partir de `US-028-couper-un-effet-a-la-fois.md` (même dossier) et de `docs/prd.md`.
> Une spec par user story. Groupe : Piloter depuis l'icône (`aidd_docs/tasks/piloter-depuis-l-icone/`) · Plan associé : `PLAN-SPEC-US-028-couper-un-effet-a-la-fois.md` (même dossier).
> La spec décrit **ce que** l'outil doit permettre, du point de vue de l'utilisateur. Le **comment** (pile, stockage, fichiers) est décidé dans le plan.
> Une question sans réponse s'écrit `TBD: <question précise>` à l'endroit concerné. Une spec verrouillée se lit sans se réécrire : un changement passe par une nouvelle US et sa spec.

**Statut** : verrouillée le 2026-12-07

## 1. Intention

- **Ce que l'utilisateur pourra faire** : dans le panneau de l'icône, sous l'interrupteur général, le créateur coupe ou rétablit un effet à la fois ; le changement se voit aussitôt, vidéo en cours comprise.
- **User story** : US-028 – Couper un effet à la fois depuis le panneau
- **S'appuie sur** : `SPEC-US-027-ouvrir-le-panneau-de-l-icone.md` (même dossier : panneau, interrupteur général) · `aidd_docs/tasks/demarrer-sans-configuration/SPEC-US-007-demarrer-avec-le-prereglage-tutoriel.md` (effets du préréglage au lancement) · `aidd_docs/tasks/curseur-en-evidence/SPEC-US-008-assombrir-l-ecran-autour-du-curseur.md` (projecteur, Ctrl + Maj + S) · `aidd_docs/tasks/camera-et-sous-titres/SPEC-US-011-montrer-sa-camera-dans-une-bulle.md` (bulle caméra)
- **Remplace ou complète** : complète `SPEC-US-027-ouvrir-le-panneau-de-l-icone.md` (la case « Bulle caméra » du panneau devient un interrupteur d'effet)

## 2. Périmètre

**Inclus**
- Un interrupteur par effet dans le panneau, sous l'interrupteur général.
- Un effet coupé disparaît aussitôt, vidéo en cours comprise.
- L'interrupteur général garde les choix effet par effet.
- À la relance, les effets du préréglage actif.

**Hors objectifs** (volontairement exclus)
- Les réglages d'apparence de chaque effet (US-016).
- Le zoom en direct et les annotations : effets à la demande, pilotés par leurs raccourcis (US-009, US-010).

## 3. Ce que l'utilisateur voit et fait

| Écran | Qui y accède | Ce qu'on y voit | Ce qu'on y fait | Présentation (choisie par la personne) |
|---|---|---|---|---|
| Le panneau de l'icône | le créateur (jamais dans la vidéo) | sous l'interrupteur général, un interrupteur par effet : « Anneau », « Effets de clic », « Affichage des touches », « Projecteur », « Bulle caméra » ; grisés, sur leur position, quand l'interrupteur général est coupé | couper ou rétablir un effet | une ligne par effet, interrupteur à droite, comme l'interrupteur général (US-027) |

**Maquettes** : sans maquette, suivre ces choix

**Situations à prévoir** : en attente — sans objet · rien à afficher — sans objet · échec — un effet qui n'a pas pu démarrer (l'infobulle le dit déjà) : son interrupteur reste coupé · sur téléphone — sans objet

## 4. Informations manipulées

### Choix effet par effet

| Information | Obligatoire | Règle | Exemple |
|---|---|---|---|
| Effet | oui | anneau, effets de clic, affichage des touches, projecteur ou bulle caméra | « Effets de clic » |
| Actif | oui | actif ou coupé ; en mémoire seulement : à la relance, le préréglage actif décide | coupé |

**Qui peut** : consulter le créateur · ajouter — · modifier le créateur · supprimer —

## 5. Règles métier

- Un effet coupé disparaît aussitôt, vidéo en cours comprise. — US-028
- L'interrupteur général garde les choix effet par effet : réactivé, il rend les mêmes effets. — US-028
- Les interrupteurs par effet ne sont pas gardés à la relance : le préréglage actif décide. — US-028
- Le panneau a cinq interrupteurs par effet : anneau, effets de clic, affichage des touches, projecteur, bulle caméra ; projecteur et bulle caméra sont coupés au lancement, comme dans leurs US. — décidé par vous
- Interrupteur général coupé, les interrupteurs par effet restent visibles, grisés, sur leur position. — ajout Pulse accepté
- Le raccourci du projecteur (Ctrl + Maj + S) et l'interrupteur « Projecteur » montrent toujours le même état. — ajout Pulse accepté

## 6. Scénarios

```gherkin
# language: fr
Fonctionnalité: Couper un effet à la fois depuis le panneau

  Règle: Un effet coupé disparaît aussitôt, les autres restent

    @US-028-1 @manuel
    Exemple: « Effets de clic » coupé : plus d'onde, l'anneau et les touches restent
      Étant donné le panneau ouvert, tous les effets du « Tutoriel » actifs
      Quand Karim coupe « Effets de clic »
      Alors ses clics ne montrent plus d'onde
      Et l'anneau et l'affichage des touches restent visibles

    @US-028-3 @manuel
    Exemple: Anneau coupé pendant l'enregistrement : il disparaît aussitôt de la vidéo
      Étant donné un enregistrement en cours
      Quand Karim coupe l'anneau dans le panneau
      Alors l'anneau disparaît aussitôt de la vidéo

  Règle: L'interrupteur général garde les choix effet par effet

    @US-028-2 @manuel
    Exemple: Général coupé puis rétabli : les effets de clic restent coupés
      Étant donné « Effets de clic » coupé
      Quand Karim coupe puis rétablit l'interrupteur général
      Alors l'anneau et l'affichage des touches reviennent
      Et les effets de clic restent coupés

    @US-028-2 @manuel
    Exemple: Général coupé : les interrupteurs par effet grisés, sur leur position
      Étant donné « Effets de clic » coupé, les autres actifs
      Quand Karim coupe l'interrupteur général
      Alors les cinq interrupteurs restent visibles, grisés, « Effets de clic » toujours sur coupé

    @US-028-1 @manuel
    Exemple: Projecteur allumé par Ctrl + Maj + S : son interrupteur est sur actif
      Étant donné le projecteur éteint
      Quand Karim appuie sur Ctrl + Maj + S puis ouvre le panneau
      Alors l'interrupteur « Projecteur » est sur actif

    @US-028-1 @manuel
    Exemple: « Bulle caméra » activée dans le panneau : la bulle apparaît
      Étant donné une webcam branchée et la bulle coupée
      Quand Karim active « Bulle caméra » dans le panneau
      Alors son visage apparaît dans la bulle

  Règle: À la relance, le préréglage actif décide

    @US-028-4 @manuel
    Exemple: Wouzz relancé : les effets du « Tutoriel » reviennent
      Étant donné « Effets de clic » coupé
      Quand Karim relance Wouzz
      Alors l'anneau, les effets de clic et l'affichage des touches sont actifs
      Et le projecteur et la bulle caméra sont coupés
```

## 7. Données personnelles et accès (obligatoire)

1. **Quelles données personnelles sont nécessaires ?** Aucune.
2. **Qui a le droit de voir quoi ?** Le créateur sur son PC ; le panneau n'apparaît jamais dans les vidéos.
3. **Que vit l'utilisateur qui remplit mal un formulaire ?** Sans objet : aucun formulaire dans cette US.

## 8. Ajouts proposés par Pulse

| Détail | Proposition | Pourquoi ça compte | Décision |
|---|---|---|---|
| Général coupé | Les interrupteurs par effet restent visibles mais grisés, sur leur position, tant que l'interrupteur général est coupé | On voit ce qui reviendra au rétablissement | accepté |
| Raccourci et interrupteur d'accord | Ctrl + Maj + S (projecteur) et l'interrupteur « Projecteur » montrent toujours le même état | Le panneau ne ment jamais | accepté |

## 9. Terminé quand

- Dans le panneau, couper un effet le fait disparaître aussitôt, vidéo en cours comprise, sans toucher aux autres.
- Couper puis rétablir l'interrupteur général rend les mêmes effets.
- À la relance, les effets actifs sont ceux du préréglage actif.

## 10. Questions en suspens

- aucune
