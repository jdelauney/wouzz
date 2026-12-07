# Spécification – Wouzz – US-018 Personnaliser les raccourcis

> Produit par `/pulse:spec` le 2026-12-07 à partir de `US-018-personnaliser-les-raccourcis.md` (même dossier) et de `docs/prd.md`.
> Une spec par user story. Groupe : Régler et mémoriser (`aidd_docs/tasks/regler-et-memoriser/`) · Plan associé : `PLAN-SPEC-US-018-personnaliser-les-raccourcis.md` (même dossier).
> La spec décrit **ce que** l'outil doit permettre, du point de vue de l'utilisateur. Le **comment** (pile, stockage, fichiers) est décidé dans le plan.
> Une question sans réponse s'écrit `TBD: <question précise>` à l'endroit concerné. Une spec verrouillée se lit sans se réécrire : un changement passe par une nouvelle US et sa spec.

**Statut** : verrouillée le 2026-12-07

## 1. Intention

- **Ce que l'utilisateur pourra faire** : dans les Réglages, le créateur remplace le raccourci d'une action de Wouzz par le sien, en le pressant ; le nouveau raccourci marche dans toute application ; un raccourci déjà pris est refusé avec un message, et « Rétablir » ramène celui d'origine.
- **User story** : US-018 – Personnaliser les raccourcis
- **S'appuie sur** : `SPEC-US-016-regler-chaque-effet.md` (même dossier : fenêtre Réglages, « Rétablir ») · les specs des actions à raccourci : US-004 (Ctrl + Maj + R : enregistrer ou arrêter), US-008 (Ctrl + Maj + S : projecteur), US-009 (Ctrl + Maj + G : zoom en direct), US-010 (Ctrl + Maj + D maintenu : annoter)
- **Remplace ou complète** : complète les specs de US-004, US-008, US-009 et US-010 (leur raccourci devient réglable)

## 2. Périmètre

**Inclus**
- La liste des actions de Wouzz et de leur raccourci.
- Attribuer un raccourci en le pressant.
- Refuser un raccourci déjà pris (Wouzz ou Windows), en gardant l'ancien.
- « Rétablir » le raccourci d'origine.

**Hors objectifs** (volontairement exclus)
- Des raccourcis par préréglage.
- Des actions nouvelles (seules les actions qui ont déjà un raccourci sont réglables).

## 3. Ce que l'utilisateur voit et fait

| Écran | Qui y accède | Ce qu'on y voit | Ce qu'on y fait | Présentation (choisie par la personne) |
|---|---|---|---|---|
| La rubrique « Raccourcis » | le créateur (jamais dans la vidéo) | une rubrique « Raccourcis » de la fenêtre Réglages (US-016) ; une ligne par action (« Enregistrer ou arrêter », « Projecteur », « Zoom en direct », « Annoter (maintenir) ») avec son raccourci dans une capsule ; un message sous la capsule quand un raccourci est refusé | cliquer sur la capsule (« Pressez votre raccourci… »), presser le raccourci, ou Échap pour annuler ; « Rétablir » | une liste simple, une capsule « Enregistrer un raccourci » par action (notes de conception du PRD) ; sans maquette |

**Maquettes** : sans maquette, suivre ces choix

**Situations à prévoir** : en attente — la capsule attend le raccourci : « Pressez votre raccourci… » · rien à afficher — sans objet · échec — raccourci pris par Wouzz, par Windows ou par une autre application : message, ancien raccourci gardé · sur téléphone — sans objet

## 4. Informations manipulées

### Raccourci d'une action

| Information | Obligatoire | Règle | Exemple |
|---|---|---|---|
| Action | oui | une des actions de Wouzz qui ont un raccourci | Zoom en direct |
| Raccourci | oui | au moins Ctrl ou Alt (Maj et Win en plus possibles) avec une lettre, un chiffre ou une touche F ; ou une touche F5 à F12 seule ; jamais une lettre ou un chiffre seul ; attribué à une seule action ; gardé d'un lancement à l'autre | Ctrl + Alt + Z |
| Raccourci d'origine | oui | celui de la spec de l'action | Ctrl + Maj + G |

**Qui peut** : consulter le créateur · ajouter — · modifier le créateur · supprimer — (« Rétablir » revient à l'origine)

## 5. Règles métier

- Un raccourci ne peut être attribué qu'à une seule action de Wouzz. — US-018
- Un raccourci fonctionne quelle que soit l'application au premier plan. — US-018
- Un raccourci déjà pris par une autre action de Wouzz ou réservé par Windows est refusé avec un message ; l'ancien est conservé. — US-018
- « Rétablir » ramène le raccourci d'origine. — US-018
- Un raccourci est fait d'au moins Ctrl ou Alt avec une lettre, un chiffre ou une touche F, ou d'une touche F5 à F12 seule ; une lettre ou un chiffre seul est refusé. — décision de la personne
- Pendant « Pressez votre raccourci… », Échap annule sans rien changer, et les raccourcis de Wouzz ne se déclenchent pas. — ajouts retenus
- Un raccourci pris par une autre application ouverte est refusé de la même façon, en le disant. — ajout retenu

## 6. Scénarios

```gherkin
# language: fr
Fonctionnalité: Personnaliser les raccourcis

  Règle: Un raccourci attribué marche dans toute application

    @US-018-1 @manuel
    Exemple: Ctrl + Alt + Z attribué au zoom : il marche dans Photoshop
      Étant donné la rubrique « Raccourcis » ouverte
      Quand Karim clique sur le raccourci du zoom et presse Ctrl + Alt + Z
      Alors le zoom répond à Ctrl + Alt + Z, même quand Photoshop est au premier plan
      Et Ctrl + Maj + G ne déclenche plus le zoom

    @US-018-1 @manuel
    Exemple: Wouzz relancé : Ctrl + Alt + Z toujours attribué au zoom
      Étant donné Ctrl + Alt + Z attribué au zoom
      Quand Karim relance Wouzz
      Alors le zoom répond à Ctrl + Alt + Z

  Règle: Un raccourci déjà pris est refusé, l'ancien est gardé

    @US-018-2 @manuel
    Exemple: Ctrl + Maj + S pour le zoom : déjà pris par le projecteur
      Étant donné le projecteur sur Ctrl + Maj + S
      Quand Karim presse Ctrl + Maj + S pour le zoom
      Alors un message dit que ce raccourci est déjà pris par « Projecteur »
      Et le zoom garde son raccourci

    @US-018-2 @manuel
    Exemple: Win + L pour le zoom : réservé par Windows
      Étant donné la rubrique « Raccourcis » ouverte
      Quand Karim presse Win + L pour le zoom
      Alors un message dit que ce raccourci est réservé par Windows
      Et le zoom garde son raccourci

    @US-018-2 @manuel
    Exemple: Une lettre seule (Z) : refusée
      Étant donné la rubrique « Raccourcis » ouverte
      Quand Karim presse Z seul pour le zoom
      Alors un message demande d'ajouter Ctrl ou Alt
      Et le zoom garde son raccourci

    @US-018-2 @manuel
    Exemple: Échap pendant la capture : rien ne change
      Étant donné la capsule du zoom sur « Pressez votre raccourci… »
      Quand Karim presse Échap
      Alors le zoom garde Ctrl + Maj + G

    @US-018-2 @manuel
    Exemple: Ctrl + Maj + R pressé pendant la capture : aucun enregistrement ne démarre
      Étant donné la capsule du zoom sur « Pressez votre raccourci… »
      Quand Karim presse Ctrl + Maj + R
      Alors aucun enregistrement ne démarre
      Et un message dit que ce raccourci est déjà pris par « Enregistrer ou arrêter »

  Règle: « Rétablir » ramène le raccourci d'origine

    @US-018-3 @manuel
    Exemple: « Rétablir » sur le zoom : Ctrl + Maj + G revient
      Étant donné Ctrl + Alt + Z attribué au zoom
      Quand Karim clique sur « Rétablir » pour le zoom
      Alors le zoom répond de nouveau à Ctrl + Maj + G
```

## 7. Données personnelles et accès (obligatoire)

1. **Quelles données personnelles sont nécessaires ?** Aucune : des combinaisons de touches, gardées sur le PC.
2. **Qui a le droit de voir quoi ?** Le créateur sur son PC ; la rubrique n'apparaît jamais dans les vidéos.
3. **Que vit l'utilisateur qui remplit mal un formulaire ?** Un raccourci refusé (pris, réservé, non accepté) : un message sous la capsule, l'ancien raccourci reste.

## 8. Ajouts proposés par Pulse

| Détail | Proposition | Pourquoi ça compte | Décision |
|---|---|---|---|
| Échap | Pendant « Pressez votre raccourci… », Échap annule sans rien changer | Sortir d'une capture lancée par erreur | retenu |
| Raccourcis suspendus | Pendant « Pressez votre raccourci… », les raccourcis de Wouzz ne se déclenchent pas | Presser Ctrl + Maj + R pour l'essayer ne lance pas un enregistrement | retenu |
| Pris par une autre application | Un raccourci pris par une autre application ouverte (pas Windows) est refusé de la même façon, en le disant | Sinon il ne marcherait pas, sans qu'on sache pourquoi | retenu |

## 9. Terminé quand

- Le créateur attribue un raccourci à une action en le pressant ; il marche dans toute application et reste à la relance.
- Un raccourci déjà pris (Wouzz ou Windows) est refusé avec un message, l'ancien est gardé.
- « Rétablir » ramène le raccourci d'origine.

## 10. Questions en suspens

Aucune.
