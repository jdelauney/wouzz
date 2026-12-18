# Spécification – Wouzz – US-037 Régler le cadre de la bulle caméra

> Produit par `/pulse:spec` le 2026-12-18 à partir de `US-037-regler-le-cadre-de-la-bulle.md` (même dossier) et de `docs/prd.md`.
> Une spec par user story. Groupe : Caméra et sous-titres (`aidd_docs/tasks/camera-et-sous-titres/`) · Plan associé : `PLAN-SPEC-US-037-regler-le-cadre-de-la-bulle.md` (même dossier).
> La spec décrit **ce que** l'outil doit permettre, du point de vue de l'utilisateur. Le **comment** (pile, stockage, fichiers) est décidé dans le plan.
> Une question sans réponse s'écrit `TBD: <question précise>` à l'endroit concerné. Une spec verrouillée se lit sans se réécrire : un changement passe par une nouvelle US et sa spec.

**Statut** : verrouillée le 2026-12-18

## 1. Intention

- **Ce que l'utilisateur pourra faire** : dans la rubrique « Bulle caméra » des Réglages, le créateur règle le contour de sa bulle (épaisseur, couleur), l'arrondi de ses coins et son format, dont un format portrait ; la bulle change aussitôt, à l'écran et dans la vidéo, et garde ce cadre à la relance.
- **User story** : US-037 – Régler le cadre de la bulle caméra (demande d'origine : avoir une bulle comme celles des tutoriels pris pour modèle, médaillon vertical à contour épais et coins arrondis)
- **S'appuie sur** : `SPEC-US-011-montrer-sa-camera-dans-une-bulle.md` (bulle, place, taille à la molette) · `SPEC-US-031-choisir-la-forme-de-la-bulle.md` (formes, ombre, recadrage sans déformation) · `../regler-et-memoriser/SPEC-US-016-regler-chaque-effet.md` (rubrique « Bulle caméra », curseurs, pastilles, « Rétablir ») · `../regler-et-memoriser/SPEC-US-017-creer-ses-prereglages.md` (préréglages)
- **Remplace ou complète** : complète la spec de US-031 (un format portrait de plus ; le liseré sombre et l'arrondi fixes deviennent réglables)

## 2. Périmètre

**Inclus**
- Un format « Portrait », en trois proportions au choix : 4:5, 3:4, 9:16.
- Un contour réglable : épaisseur de 0 à 12 px (0 = aucun contour), couleur choisie dans une palette de pastilles.
- Un arrondi des coins réglable de 0 à 100 % pour le carré, le rectangle et le portrait.
- Le cadre gardé à la relance, et porté par les préréglages.

**Hors objectifs** (volontairement exclus)
- Taille plus grande que 400 px et bulle collée au bord (US-038).
- Flou d'arrière-plan (« En attente » dans le PRD).
- Cadres décoratifs, contour en dégradé, couleur libre hors palette.
- Placer la bulle d'un raccourci (US-032, inchangé).

## 3. Ce que l'utilisateur voit et fait

| Écran | Qui y accède | Ce qu'on y voit | Ce qu'on y fait | Présentation (choisie par la personne) |
|---|---|---|---|---|
| La rubrique « Bulle caméra » | le créateur (jamais dans la vidéo) | en plus de US-016 et US-031 : « Forme » avec un quatrième choix « Portrait » ; « Proportion » (4:5, 3:4, 9:16) quand « Portrait » est choisi ; « Contour » (curseur 0 à 12 px, valeur à droite, « Aucun » à 0) ; « Couleur du contour » (pastilles) ; « Arrondi » (curseur 0 à 100 %, valeur à droite) | choisir le format et la proportion ; régler le contour et sa couleur ; régler l'arrondi ; « Rétablir » | reprise de US-016 et US-031 : boutons à bascule, curseurs avec leur valeur, pastilles ; sans maquette |
| La bulle caméra | le créateur (et le spectateur, dans les vidéos) | l'image de la webcam dans le format choisi, avec le contour et l'arrondi réglés, ombre portée si activée | la déplacer, la redimensionner à la molette (US-011) | sans objet |

**Maquettes** : sans maquette, suivre ces choix

**Situations à prévoir** : en attente — sans objet (le changement est immédiat) · rien à afficher — bulle masquée : le cadre s'applique au prochain affichage · échec — sans objet (choix fermés, bornés) · sur téléphone — sans objet

## 4. Informations manipulées

### Cadre de la bulle

| Information | Obligatoire | Règle | Exemple |
|---|---|---|---|
| Forme | oui | rond, carré, rectangle (16:9) ou portrait ; rond au départ (« Tutoriel ») ; la taille d'un carré, d'un rectangle ou d'un portrait est sa hauteur (US-031) | portrait |
| Proportion du portrait | oui | 4:5, 3:4 ou 9:16 (largeur:hauteur) ; 3:4 au départ ; gardée même quand une autre forme est choisie | 9:16 |
| Épaisseur du contour | oui | de 0 à 12 px, par pas de 1 ; 0 = aucun contour ; 3 px au départ (le liseré actuel) ; le contour est pris à l'intérieur de la bulle, sa taille ne change pas | 6 px |
| Couleur du contour | oui | une pastille de la palette des Réglages, plus « Graphite » ; graphite au départ (le liseré actuel) | blanc |
| Arrondi des coins | oui | de 0 à 100 % ; 0 % = coins droits, 100 % = côtés courts en demi-cercle ; 44 % au départ (l'allure actuelle) ; sans effet sur la forme ronde | 80 % |

**Qui peut** : consulter le créateur (et le spectateur voit la bulle) · ajouter — · modifier le créateur · supprimer — (« Rétablir » revient au préréglage)

## 5. Règles métier

- Le contour, l'arrondi et le format de la bulle se règlent dans la rubrique « Bulle caméra » ; ils s'appliquent aussitôt, à l'écran et dans la vidéo. — US-037
- Le cadre est gardé d'un lancement à l'autre, et porté par les préréglages. — US-037
- Le format portrait existe en 4:5, 3:4 et 9:16. — décidé par vous
- Le contour va de 0 à 12 px (0 = aucun), 3 px au départ ; sa couleur se choisit dans une palette fixe. — décidé par vous
- L'arrondi va de 0 à 100 % et ne concerne que les formes à coins ; la bulle ronde ne change pas. — US-037
- Sans contour, la bulle garde son ombre si elle est activée ; l'ombre suit la forme exacte de la bulle, arrondi compris. — US-037
- Quel que soit le format, l'image de la webcam est recadrée au centre, jamais étirée. — US-031
- La bulle reste entière à l'écran, contour et ombre compris. — US-031
- Le préréglage « Tutoriel » garde l'allure actuelle (contour graphite 3 px, arrondi 44 %, proportion 3:4) ; le contour est pris à l'intérieur de la bulle ; « Arrondi » est grisé en rond et « Proportion » n'apparaît qu'en portrait. — ajouts retenus

## 6. Scénarios

```gherkin
# language: fr
Fonctionnalité: Régler le cadre de la bulle caméra

  Règle: Le cadre réglé s'applique aussitôt, à l'écran et dans la vidéo

    @US-037-1 @manuel
    Exemple: Médaillon portrait à contour blanc pendant un enregistrement
      Étant donné la bulle ronde affichée et un enregistrement en cours
      Quand Lina choisit « Portrait » 3:4, un contour blanc de 6 px et un arrondi de 80 % dans Réglages > Bulle caméra
      Alors la bulle devient un médaillon vertical aux coins très arrondis, à liseré blanc, à l'écran et dans la vidéo
      Et son visage n'est pas déformé

    @US-037-1 @manuel
    Plan du scénario: Chaque proportion du portrait recadre l'image sans la déformer
      Étant donné la bulle affichée
      Quand Lina choisit « Portrait » <proportion>
      Alors la bulle prend la proportion <proportion>, l'image recadrée au centre

      Exemples:
        | proportion |
        | 4:5        |
        | 3:4        |
        | 9:16       |

  Règle: Sans contour, la bulle garde son ombre

    @US-037-2 @manuel
    Exemple: Contour réglé à 0 sur une bulle ombrée
      Étant donné une bulle carrée avec ombre et un contour graphite de 3 px
      Quand Lina règle le contour sur 0 px
      Alors la bulle n'a plus de liseré
      Et son ombre reste visible

    @US-037-2 @manuel
    Exemple: Contour au maximum
      Étant donné une bulle portrait de 300 px de haut
      Quand Lina règle le contour sur 12 px
      Alors le liseré fait 12 px et la bulle garde sa hauteur de 300 px

  Règle: L'arrondi ne concerne que les formes à coins

    @US-037-3 @manuel
    Exemple: Arrondi réglé sur une bulle ronde
      Étant donné une bulle ronde
      Quand Lina règle l'arrondi sur 0 %
      Alors la bulle reste ronde

    @US-037-3 @manuel
    Plan du scénario: Les bornes de l'arrondi sur un rectangle
      Étant donné une bulle rectangulaire
      Quand Lina règle l'arrondi sur <arrondi>
      Alors la bulle a <résultat>

      Exemples:
        | arrondi | résultat                              |
        | 0 %     | des coins droits                      |
        | 100 %   | des côtés courts en demi-cercle       |

  Règle: Le cadre est gardé et porté par les préréglages

    @US-037-4 @manuel
    Exemple: Wouzz relancé avec un médaillon portrait
      Étant donné une bulle portrait 9:16, contour blanc de 6 px, arrondi 80 %
      Quand Lina relance Wouzz
      Alors la bulle réapparaît avec le même cadre

    @US-037-4 @manuel
    Exemple: « Rétablir » revient au cadre du préréglage « Tutoriel »
      Étant donné le préréglage « Tutoriel » actif et une bulle portrait à contour blanc
      Quand Lina clique « Rétablir » dans la rubrique « Bulle caméra »
      Alors la bulle redevient ronde, avec un liseré graphite de 3 px
```

## 7. Données personnelles et accès (obligatoire)

1. **Quelles données personnelles sont nécessaires ?** Aucune de plus que US-011 : le format, le contour et l'arrondi, gardés sur le PC.
2. **Qui a le droit de voir quoi ?** Le créateur et le spectateur voient la bulle ; la rubrique n'apparaît jamais dans la vidéo.
3. **Que vit l'utilisateur qui remplit mal un formulaire ?** Sans objet : des choix fermés et des curseurs bornés.

## 8. Ajouts proposés par Pulse

| Détail | Proposition | Pourquoi ça compte | Décision |
|---|---|---|---|
| Valeurs de départ | Le préréglage « Tutoriel » garde l'allure actuelle : contour graphite 3 px, arrondi 44 %, proportion 3:4 | Rien ne change pour qui ne touche pas aux réglages | retenu |
| Pastille « Graphite » | La palette du contour ajoute « Graphite » aux pastilles des Réglages | La palette actuelle n'a pas de couleur sombre : sans elle, le liseré actuel ne pourrait plus être choisi | retenu |
| Contour à l'intérieur | Le contour est pris dans la bulle : l'épaissir ne la grossit pas | La bulle ne déborde pas et ne bouge pas quand on règle le contour | retenu |
| Arrondi grisé en rond | Le curseur « Arrondi » est grisé quand la forme est « Rond », et « Proportion » n'apparaît qu'en « Portrait » | Le créateur ne règle pas un curseur qui ne fait rien | retenu |

## 9. Terminé quand

- Le créateur choisit un format portrait (4:5, 3:4 ou 9:16), un contour de 0 à 12 px dans une couleur de la palette et un arrondi de 0 à 100 % ; la bulle change aussitôt, à l'écran et dans la vidéo, sans image déformée.
- Sans contour, la bulle garde son ombre ; en rond, l'arrondi ne change rien.
- Le cadre est gardé à la relance, porté par les préréglages, et « Rétablir » revient à celui du préréglage.

## 10. Questions en suspens

Aucune.
