# Spécification – Wouzz – US-038 Agrandir la bulle caméra

> Produit par `/pulse:spec` le 2026-12-18 à partir de `US-038-agrandir-la-bulle.md` (même dossier) et de `docs/prd.md`.
> Une spec par user story. Groupe : Caméra et sous-titres (`aidd_docs/tasks/camera-et-sous-titres/`) · Plan associé : `PLAN-SPEC-US-038-agrandir-la-bulle.md` (même dossier).
> La spec décrit **ce que** l'outil doit permettre, du point de vue de l'utilisateur. Le **comment** (pile, stockage, fichiers) est décidé dans le plan.
> Une question sans réponse s'écrit `TBD: <question précise>` à l'endroit concerné. Une spec verrouillée se lit sans se réécrire : un changement passe par une nouvelle US et sa spec.

**Statut** : verrouillée le 2026-12-18

## 1. Intention

- **Ce que l'utilisateur pourra faire** : le créateur agrandit sa bulle caméra jusqu'à 800 px, à la molette ou par une jauge « Taille » de la rubrique « Bulle caméra », et peut la coller contre les bords de l'écran, sans marge, pour parler face caméra avec une grande bulle.
- **User story** : US-038 – Agrandir la bulle caméra
- **S'appuie sur** : `SPEC-US-011-montrer-sa-camera-dans-une-bulle.md` (bulle, place, taille à la molette, taille gardée) · `SPEC-US-031-choisir-la-forme-de-la-bulle.md` (formes, ombre, bulle entière à l'écran) · `SPEC-US-032-placer-la-bulle-d-un-raccourci.md` (raccourcis de coin, marge, zone de travail) · `SPEC-US-037-regler-le-cadre-de-la-bulle.md` (rubrique « Bulle caméra », contour, portrait) · `../regler-et-memoriser/SPEC-US-016-regler-chaque-effet.md` (rubriques, curseurs, « Rétablir ») · `../regler-et-memoriser/SPEC-US-017-creer-ses-prereglages.md` (préréglages)
- **Remplace ou complète** : complète la spec de US-011 (taille maximale portée de 400 à 800 px, jauge en plus de la molette) et celle de US-032 (coins sans marge quand « Coller au bord » est coché) ; assouplit, pour la seule bulle collée au bord, la règle de US-031 « ombre comprise ».

## 2. Périmètre

**Inclus**
- Une taille de bulle de 120 à 800 px, réglée à la molette ou par une jauge « Taille » dans la rubrique « Bulle caméra ».
- Une case « Coller au bord » : les raccourcis de coin placent la bulle contre les bords, sans marge.
- Une bulle toujours entière à l'écran, même agrandie au maximum près d'un bord.

**Hors objectifs** (volontairement exclus)
- Cadre de la bulle : contour, arrondi, format (US-037).
- Animation entre deux places.
- Aimantation de la bulle au bord quand on la glisse (choix : une option seulement).
- Taille portée par les préréglages ou ramenée par « Rétablir » (la taille reste celle du créateur, comme la place).
- Plein écran de la webcam (US-032, inchangé).

## 3. Ce que l'utilisateur voit et fait

| Écran | Qui y accède | Ce qu'on y voit | Ce qu'on y fait | Présentation (choisie par la personne) |
|---|---|---|---|---|
| La rubrique « Bulle caméra » | le créateur (jamais dans la vidéo) | en plus de US-016, US-031 et US-037 : « Taille » (curseur de 120 à 800 px, valeur à droite) ; « Coller au bord » (case à cocher) | régler la taille ; cocher ou décocher « Coller au bord » ; « Rétablir » | reprise de US-016 et US-037 : curseur avec sa valeur, case à cocher ; sans maquette |
| La bulle caméra | le créateur (et le spectateur, dans les vidéos) | l'image de la webcam à la taille choisie, collée aux bords si l'option est cochée et la bulle dans un coin | la redimensionner à la molette (US-011), la placer d'un raccourci de coin (US-032), la glisser | sans objet |

**Maquettes** : sans maquette, suivre ces choix

**Situations à prévoir** : en attente — sans objet (le changement est immédiat) · rien à afficher — bulle masquée : la taille et l'option s'appliquent au prochain affichage · échec — sans objet (curseur borné, case à cocher) ; une bulle trop grande pour son écran est ramenée à la plus grande taille qui y tient · sur téléphone — sans objet

**Parcours principal**

```mermaid
flowchart LR
    A[Rubrique « Bulle caméra »] -->|Taille 600 px| B[Bulle agrandie, entière à l'écran]
    B -->|cocher « Coller au bord »| C[Bulle dans un coin : contre les bords]
    C -->|raccourci de coin| D[Bulle contre les bords du coin choisi]
    D -->|enregistrer| E[Vidéo : même taille, même place]
```

## 4. Informations manipulées

### Taille et placement de la bulle

| Information | Obligatoire | Règle | Exemple |
|---|---|---|---|
| Taille | oui | de 120 à 800 px ; 200 px au départ ; c'est le diamètre de la bulle ronde, la hauteur des autres formes (US-031) ; réglée à la molette (cran de 20 px) ou à la jauge (pas de 10 px) ; ramenée à la plus grande taille qui tient dans l'écran de la bulle ; gardée d'un lancement à l'autre, hors des préréglages | 600 px |
| Coller au bord | oui | coché ou non ; décoché au départ (préréglage « Tutoriel ») ; gardé à la relance et porté par les préréglages, comme les autres réglages de la rubrique | coché |

**Qui peut** : consulter le créateur (et le spectateur voit la bulle) · ajouter — · modifier le créateur · supprimer — (« Rétablir » revient au « Coller au bord » du préréglage ; la taille ne change pas)

## 5. Règles métier

- La taille de la bulle se règle de 120 à 800 px, à la molette ou par la jauge « Taille » ; la bulle change aussitôt, à l'écran et dans la vidéo. — US-038, 800 px décidé par vous
- La jauge et la molette montrent la même taille : un cran de molette fait bouger la jauge, et la jauge redimensionne la bulle. — ajout retenu
- La bulle reste entière dans l'écran où elle se trouve : agrandie près d'un bord, elle se décale vers l'intérieur ; plus grande que l'écran ne le permet, elle est ramenée à la plus grande taille qui y tient. — US-038
- « Coller au bord » coché, un raccourci de coin place la bulle contre les deux bords du coin, sans marge ; décoché, elle garde la marge de 24 px (US-032). — US-038
- Cocher ou décocher « Coller au bord » recolle ou décolle aussitôt une bulle posée dans un coin ; ailleurs à l'écran, la bulle ne bouge pas. — décidé par vous
- Le bord du bas est celui de la zone de travail : collée en bas, la bulle s'arrête au-dessus de la barre des tâches. — ajout retenu
- Collée au bord avec l'ombre activée, la bulle touche le bord ; l'ombre de ce côté sort de l'écran. — décidé par vous
- La taille est gardée d'un lancement à l'autre, hors des préréglages ; « Coller au bord » est gardé et porté par les préréglages, décoché dans « Tutoriel ». — décidé par vous, ajout retenu

## 6. Scénarios

```gherkin
# language: fr
Fonctionnalité: Agrandir la bulle caméra

  Règle: La taille se règle jusqu'à 800 px, à la jauge ou à la molette

    @US-038-1 @manuel
    Exemple: Jauge réglée sur 600 px pendant un enregistrement
      Étant donné la bulle ronde de 200 px affichée et un enregistrement en cours
      Quand Marc règle la jauge « Taille » sur 600 px dans Réglages > Bulle caméra
      Alors la bulle mesure 600 px, à l'écran et dans la vidéo

    @US-038-1 @manuel
    Exemple: La molette fait bouger la jauge
      Étant donné la bulle de 400 px et la rubrique « Bulle caméra » ouverte
      Quand Marc agrandit la bulle de deux crans de molette
      Alors la bulle mesure 440 px
      Et la jauge « Taille » affiche 440 px

    @US-038-1 @manuel
    Plan du scénario: La taille reste entre 120 et 800 px
      Étant donné la bulle de <avant> px au milieu de l'écran
      Quand Marc tente de la <geste> à la molette
      Alors la bulle mesure <après> px

      Exemples:
        | avant | geste           | après |
        | 800   | agrandir encore | 800   |
        | 120   | rétrécir encore | 120   |

  Règle: La bulle reste entière à l'écran

    @US-038-2 @manuel
    Exemple: Bulle près du bord droit agrandie au maximum
      Étant donné une bulle ronde de 300 px à 10 px du bord droit d'un écran 1920 × 1080
      Quand Marc règle la jauge « Taille » sur 800 px
      Alors la bulle mesure 800 px et se décale vers l'intérieur
      Et elle est entière à l'écran

    @US-038-2 @manuel
    Exemple: Rectangle trop large pour l'écran
      Étant donné une bulle rectangulaire 16:9 sur un écran 1280 × 1024
      Quand Marc règle la jauge « Taille » sur 800 px
      Alors la bulle est ramenée à la plus grande taille qui tient dans l'écran
      Et elle est entière à l'écran

  Règle: « Coller au bord » place la bulle contre les bords, sans marge

    @US-038-3 @manuel
    Exemple: Raccourci de coin avec « Coller au bord » coché
      Étant donné « Coller au bord » coché et une bulle de 600 px au milieu de l'écran
      Quand Marc presse Ctrl + Alt + pavé 9
      Alors la bulle se place contre les bords du haut et de droite, sans marge, à l'écran et dans la vidéo

    @US-038-3 @manuel
    Exemple: Collée en bas, la bulle reste au-dessus de la barre des tâches
      Étant donné « Coller au bord » coché
      Quand Marc presse Ctrl + Alt + pavé 3
      Alors la bulle touche le bord droit et le haut de la barre des tâches

    @US-038-3 @manuel
    Exemple: Cocher l'option recolle aussitôt une bulle posée dans un coin
      Étant donné une bulle placée en bas à droite par raccourci, à 24 px des bords
      Quand Marc coche « Coller au bord »
      Alors la bulle se recolle aussitôt contre les bords de ce coin

    @US-038-3 @manuel
    Exemple: Cocher l'option ne déplace pas une bulle posée ailleurs
      Étant donné une bulle glissée au milieu de l'écran
      Quand Marc coche « Coller au bord »
      Alors la bulle ne bouge pas

    @US-038-3 @manuel
    Exemple: Bulle ombrée collée au bord
      Étant donné l'ombre activée et « Coller au bord » coché
      Quand Marc presse Ctrl + Alt + pavé 7
      Alors la bulle touche les bords du haut et de gauche
      Et son ombre reste visible du côté de l'écran

  Règle: La taille est gardée, « Coller au bord » suit les préréglages

    @US-038-1 @manuel
    Exemple: Wouzz relancé avec une bulle de 600 px collée au bord
      Étant donné une bulle de 600 px et « Coller au bord » coché
      Quand Marc relance Wouzz et réaffiche la bulle
      Alors la bulle mesure 600 px et « Coller au bord » est coché

    @US-038-3 @manuel
    Exemple: « Rétablir » décoche l'option sans changer la taille
      Étant donné le préréglage « Tutoriel » actif, une bulle de 600 px et « Coller au bord » coché
      Quand Marc clique « Rétablir » dans la rubrique « Bulle caméra »
      Alors « Coller au bord » est décoché
      Et la bulle mesure toujours 600 px
```

## 7. Données personnelles et accès (obligatoire)

1. **Quelles données personnelles sont nécessaires ?** Aucune de plus que US-011 : la taille et la case « Coller au bord », gardées sur le PC. — validé par vous
2. **Qui a le droit de voir quoi ?** Le créateur et le spectateur voient la bulle ; la rubrique n'apparaît jamais dans la vidéo. — validé par vous
3. **Que vit l'utilisateur qui remplit mal un formulaire ?** Sans objet : un curseur borné et une case à cocher.

## 8. Ajouts proposés par Pulse

| Détail | Proposition | Pourquoi ça compte | Décision |
|---|---|---|---|
| Jauge liée à la molette | Curseur « Taille » de 120 à 800 px par pas de 10 px, valeur à droite ; il suit la molette, et inversement | Sans ça, la jauge afficherait une taille fausse | retenu |
| Bord du bas | Collée en bas, la bulle s'arrête au-dessus de la barre des tâches, comme les coins de US-032 | Sinon la barre des tâches la cache en partie | retenu |
| Valeur de départ | « Coller au bord » décoché dans « Tutoriel » | Rien ne change pour qui ne touche pas au réglage | retenu |
| Bascule de l'option | Cocher l'option vaut seulement pour le prochain raccourci de coin | Pas de saut pendant un enregistrement | refusé : la bulle posée dans un coin bouge aussitôt (votre choix) |

## 9. Terminé quand

- Le créateur règle sa bulle jusqu'à 800 px, à la jauge ou à la molette, qui affichent la même taille ; la bulle a cette taille à l'écran et dans la vidéo.
- Agrandie au maximum près d'un bord, ou sur un petit écran, la bulle reste entière à l'écran.
- « Coller au bord » coché, les raccourcis de coin placent la bulle contre les bords, sans marge, au-dessus de la barre des tâches ; une bulle déjà dans un coin s'y recolle aussitôt.
- La taille et l'option sont gardées à la relance ; « Rétablir » décoche l'option sans changer la taille.

## 10. Questions en suspens

Aucune.
