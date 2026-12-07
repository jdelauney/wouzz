# Spécification – Wouzz – US-031 Choisir la forme de la bulle caméra

> Produit par `/pulse:spec` le 2026-12-07 à partir de `US-031-choisir-la-forme-de-la-bulle.md` (même dossier) et de `docs/prd.md`.
> Une spec par user story. Groupe : Caméra et sous-titres (`aidd_docs/tasks/camera-et-sous-titres/`) · Plan associé : `PLAN-SPEC-US-031-choisir-la-forme-de-la-bulle.md` (même dossier).
> La spec décrit **ce que** l'outil doit permettre, du point de vue de l'utilisateur. Le **comment** (pile, stockage, fichiers) est décidé dans le plan.
> Une question sans réponse s'écrit `TBD: <question précise>` à l'endroit concerné. Une spec verrouillée se lit sans se réécrire : un changement passe par une nouvelle US et sa spec.

**Statut** : verrouillée le 2026-12-07

## 1. Intention

- **Ce que l'utilisateur pourra faire** : dans la rubrique « Bulle caméra » des Réglages, le créateur choisit une bulle ronde, carrée ou rectangulaire, avec ou sans ombre ; la bulle change aussitôt, à l'écran et dans la vidéo, et garde ce choix à la relance.
- **User story** : US-031 – Choisir la forme de la bulle caméra
- **S'appuie sur** : `SPEC-US-011-montrer-sa-camera-dans-une-bulle.md` (bulle, place, taille à la molette) · `../regler-et-memoriser/SPEC-US-016-regler-chaque-effet.md` (rubrique « Bulle caméra », « Rétablir ») · `../regler-et-memoriser/SPEC-US-017-creer-ses-prereglages.md` (préréglages)
- **Remplace ou complète** : complète la spec de US-011 (la bulle n'est plus seulement ronde)

## 2. Périmètre

**Inclus**
- Trois formes : rond, carré, rectangle.
- Une ombre, activable.
- Le choix gardé, et porté par les préréglages.

**Hors objectifs** (volontairement exclus)
- Flou d'arrière-plan (En attente).
- Placer la bulle d'un raccourci (US-032).
- Formes libres, cadres décoratifs.

## 3. Ce que l'utilisateur voit et fait

| Écran | Qui y accède | Ce qu'on y voit | Ce qu'on y fait | Présentation (choisie par la personne) |
|---|---|---|---|---|
| La rubrique « Bulle caméra » | le créateur (jamais dans la vidéo) | en plus de US-016 : « Forme » (Rond, Carré, Rectangle) et « Ombre » | choisir une forme ; activer l'ombre ; « Rétablir » | trois boutons à bascule et un interrupteur ; sans maquette |
| La bulle caméra | le créateur (et le spectateur, dans les vidéos) | l'image de la webcam dans la forme choisie, liseré sombre, ombre portée si activée | la déplacer, la redimensionner à la molette (US-011) | sans objet |

**Maquettes** : sans maquette, suivre ces choix

**Situations à prévoir** : en attente — sans objet · rien à afficher — bulle masquée : le choix s'applique au prochain affichage · échec — sans objet · sur téléphone — sans objet

## 4. Informations manipulées

### Forme de la bulle

| Information | Obligatoire | Règle | Exemple |
|---|---|---|---|
| Forme | oui | rond, carré ou rectangle ; rond au départ (« Tutoriel ») ; rectangle en 16:9 ; carré et rectangle aux coins légèrement arrondis | rectangle |
| Taille | oui | réglée à la molette comme US-011 ; pour le rectangle, la taille est sa hauteur | 240 px |
| Ombre | oui | activée ou non ; désactivée au départ (« Tutoriel ») | activée |

**Qui peut** : consulter le créateur et le spectateur · ajouter — · modifier le créateur · supprimer — (« Rétablir » revient au préréglage)

## 5. Règles métier

- La bulle caméra est ronde, carrée ou rectangulaire, avec ou sans ombre. — US-031
- Ce choix est gardé d'un lancement à l'autre, et porté par les préréglages. — US-031
- La bulle reste entière à l'écran, ombre comprise. — US-031
- Le rectangle est en 16:9 ; carré et rectangle ont des coins légèrement arrondis ; l'ombre est désactivée au départ. — décision de la personne
- En carré et en rectangle, l'image de la webcam est recadrée au centre, jamais étirée. — ajout retenu
- Le changement de forme se voit aussitôt, à l'écran et dans la vidéo. — US-031

## 6. Scénarios

```gherkin
# language: fr
Fonctionnalité: Choisir la forme de la bulle caméra

  Règle: La forme choisie s'applique aussitôt

    @US-031-1 @manuel
    Exemple: « Rectangle » avec ombre pendant une formation
      Étant donné la bulle ronde affichée
      Quand Karim choisit « Rectangle » et active « Ombre » dans Réglages > Bulle caméra
      Alors la bulle devient un rectangle ombré, à l'écran et dans la vidéo

  Règle: La bulle reste entière à l'écran

    @US-031-2 @manuel
    Exemple: Rectangle ombré collé au bord droit
      Étant donné une bulle rectangulaire ombrée
      Quand Karim la fait glisser contre le bord droit de l'écran
      Alors la bulle et son ombre restent entières à l'écran

  Règle: Le choix est gardé

    @US-031-3 @manuel
    Exemple: Wouzz relancé avec une bulle carrée
      Étant donné la forme « Carré » choisie
      Quand Karim relance Wouzz
      Alors la bulle réapparaît carrée
```

## 7. Données personnelles et accès (obligatoire)

1. **Quelles données personnelles sont nécessaires ?** Aucune de plus que US-011 : la forme et l'ombre, gardées sur le PC.
2. **Qui a le droit de voir quoi ?** Le créateur et le spectateur voient la bulle ; la rubrique n'apparaît jamais dans la vidéo.
3. **Que vit l'utilisateur qui remplit mal un formulaire ?** Sans objet : des choix fermés.

## 8. Ajouts proposés par Pulse

| Détail | Proposition | Pourquoi ça compte | Décision |
|---|---|---|---|
| Image sans déformation | En carré et en rectangle, l'image de la webcam est recadrée au centre, jamais étirée | Un visage déformé fait amateur | retenu |

## 9. Terminé quand

- Le créateur choisit rond, carré ou rectangle, avec ou sans ombre ; la bulle change aussitôt, à l'écran et dans la vidéo.
- La bulle reste entière à l'écran, ombre comprise ; le choix est gardé à la relance et porté par les préréglages.

## 10. Questions en suspens

Aucune.
