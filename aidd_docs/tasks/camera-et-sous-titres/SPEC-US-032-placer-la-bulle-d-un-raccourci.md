# Spécification – Wouzz – US-032 Placer la bulle caméra d'un raccourci

> Produit par `/pulse:spec` le 2026-12-07 à partir de `US-032-placer-la-bulle-d-un-raccourci.md` (même dossier) et de `docs/prd.md`.
> Une spec par user story. Groupe : Caméra et sous-titres (`aidd_docs/tasks/camera-et-sous-titres/`) · Plan associé : `PLAN-SPEC-US-032-placer-la-bulle-d-un-raccourci.md` (même dossier).
> La spec décrit **ce que** l'outil doit permettre, du point de vue de l'utilisateur. Le **comment** (pile, stockage, fichiers) est décidé dans le plan.
> Une question sans réponse s'écrit `TBD: <question précise>` à l'endroit concerné. Une spec verrouillée se lit sans se réécrire : un changement passe par une nouvelle US et sa spec.

**Statut** : verrouillée le 2026-12-07 ; raccourcis d'origine changés le 2026-12-09 par décision de la personne (test groupé)

## 1. Intention

- **Ce que l'utilisateur pourra faire** : d'un raccourci, le créateur envoie sa bulle caméra dans un des quatre coins de l'écran, ou met sa webcam en plein écran pour parler face caméra ; un raccourci de coin la ramène en bulle.
- **User story** : US-032 – Placer la bulle caméra d'un raccourci
- **S'appuie sur** : `SPEC-US-011-montrer-sa-camera-dans-une-bulle.md` (bulle, place gardée) · `SPEC-US-031-choisir-la-forme-de-la-bulle.md` (forme, recadrage) · `../regler-et-memoriser/SPEC-US-018-personnaliser-les-raccourcis.md` (rubrique « Raccourcis »)
- **Remplace ou complète** : complète la spec de US-011 (déplacer la bulle sans la souris) et celle de US-018 (cinq actions de plus dans la rubrique « Raccourcis »)

## 2. Périmètre

**Inclus**
- Quatre raccourcis de coin, un raccourci de plein écran.
- Le retour du plein écran par un raccourci de coin.
- Ces cinq raccourcis réglables dans la rubrique « Raccourcis ».

**Hors objectifs** (volontairement exclus)
- Animation entre deux places.
- Plein écran visible seulement dans la vidéo (le plein écran couvre aussi l'écran du créateur, décidé par vous).

## 3. Ce que l'utilisateur voit et fait

| Écran | Qui y accède | Ce qu'on y voit | Ce qu'on y fait | Présentation (choisie par la personne) |
|---|---|---|---|---|
| La bulle caméra | le créateur (et le spectateur, dans les vidéos) | la bulle dans le coin choisi ; en plein écran, la webcam sur tout l'écran | presser un raccourci de coin ou de plein écran | sans objet |
| La rubrique « Raccourcis » | le créateur (jamais dans la vidéo) | cinq lignes de plus : « Bulle caméra en haut à gauche »… « Bulle caméra en plein écran » (plus « Bulle caméra », Ctrl + Maj + C, ajoutée au test groupé) | comme US-018 | comme US-018 |

**Maquettes** : sans maquette, suivre ces choix

**Situations à prévoir** : en attente — sans objet · rien à afficher — bulle masquée : les raccourcis ne font rien · échec — raccourci pris : comme US-018 · sur téléphone — sans objet

## 4. Informations manipulées

### Place de la bulle

| Information | Obligatoire | Règle | Exemple |
|---|---|---|---|
| Coin | non | 7 en haut à gauche, 9 en haut à droite, 1 en bas à gauche, 3 en bas à droite (disposition du pavé numérique) ; la bulle s'y place sur l'écran où elle se trouve, à une petite marge du bord ; la place est gardée comme US-011 | en bas à droite |
| Plein écran | oui | activé ou non ; la webcam couvre tout l'écran où se trouve la bulle, image recadrée sans déformation ; jamais gardé à la relance | activé |

### Raccourcis de la bulle

| Information | Obligatoire | Règle | Exemple |
|---|---|---|---|
| Combinaisons d'origine | oui | Ctrl + Alt + pavé 7, 9, 1 ou 3 pour les coins, Ctrl + Alt + pavé 0 pour le plein écran ; réglables avec US-018 | Ctrl + Alt + pavé 3 : en bas à droite |

**Qui peut** : consulter le créateur · ajouter — · modifier le créateur · supprimer —

## 5. Règles métier

- Un raccourci de coin place la bulle dans ce coin de l'écran où elle se trouve. — US-032
- Le raccourci de plein écran met la webcam sur tout l'écran, pour le créateur comme dans la vidéo. — décidé par vous
- En plein écran, seul un raccourci de coin ramène la bulle, dans ce coin, à sa taille ; le raccourci de plein écran ne fait alors rien. — décidé par vous
- Bulle masquée, ces raccourcis ne font rien. — US-032
- Ces raccourcis sont réglables dans la rubrique « Raccourcis ». — US-032
- Raccourcis d'origine : Ctrl + Alt + pavé 7, 9, 1 ou 3 (7 en haut à gauche, 9 en haut à droite, 1 en bas à gauche, 3 en bas à droite, comme la disposition du pavé) et Ctrl + Alt + pavé 0 ; seulement avec le pavé numérique (Ctrl + Alt vaut AltGr sur un clavier français : jamais avec une touche de la zone principale). — décision de la personne, 2026-12-09 : Ctrl + Maj + 1 à 4 et 0 d'abord retenus, abandonnés car Windows relâche Maj sur le pavé quand Verr Num est allumé
- Le plein écran n'est jamais gardé à la relance ; Échap ne le quitte pas. — ajouts retenus

## 6. Scénarios

```gherkin
# language: fr
Fonctionnalité: Placer la bulle caméra d'un raccourci

  Règle: Un raccourci de coin place la bulle

    @US-032-1 @manuel
    Exemple: Bulle envoyée en haut à gauche pendant une démonstration
      Étant donné la bulle en bas à droite
      Quand Karim presse Ctrl + Alt + pavé 7
      Alors la bulle se place en haut à gauche de l'écran où elle se trouve

  Règle: Le plein écran montre seulement la webcam

    @US-032-2 @manuel
    Exemple: Conclusion face caméra pendant un enregistrement
      Étant donné un enregistrement en cours
      Quand Karim presse Ctrl + Alt + pavé 0
      Alors sa webcam couvre tout l'écran
      Et la vidéo ne montre qu'elle
      Quand il presse Ctrl + Alt + pavé 3
      Alors la bulle revient à sa taille, en bas à droite

  Règle: Bulle masquée, les raccourcis ne font rien

    @US-032-3 @manuel
    Exemple: Raccourci de coin, bulle masquée
      Étant donné la bulle masquée
      Quand Karim presse un raccourci de coin
      Alors rien ne se passe
```

## 7. Données personnelles et accès (obligatoire)

1. **Quelles données personnelles sont nécessaires ?** Le visage du créateur, déjà filmé par US-011 ; en plein écran, il occupe toute la vidéo.
2. **Qui a le droit de voir quoi ?** Le créateur et le spectateur voient la bulle ; la rubrique « Raccourcis » n'apparaît jamais dans la vidéo.
3. **Que vit l'utilisateur qui remplit mal un formulaire ?** Comme US-018.

## 8. Ajouts proposés par Pulse

| Détail | Proposition | Pourquoi ça compte | Décision |
|---|---|---|---|
| Plein écran au lancement | Le plein écran n'est jamais gardé : Wouzz relancé, la bulle revient à sa dernière place | Ne pas couvrir l'écran dès le lancement | retenu |
| Échap | En plein écran, Échap ne fait rien (seuls les raccourcis de coin) | Échap sert déjà aux annotations et aux applications montrées | retenu |

## 9. Terminé quand

- Les raccourcis de coin placent la bulle dans le coin choisi ; le raccourci de plein écran montre seulement la webcam, à l'écran et dans la vidéo ; un raccourci de coin la ramène.
- Bulle masquée, rien ne se passe ; les cinq raccourcis sont réglables dans la rubrique « Raccourcis ».

## 10. Questions en suspens

Aucune.
