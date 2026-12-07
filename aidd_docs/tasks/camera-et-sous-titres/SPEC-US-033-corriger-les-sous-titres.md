# Spécification – Wouzz – US-033 Corriger les sous-titres avant de les incruster

> Produit par `/pulse:spec` le 2026-12-07 à partir de `US-033-corriger-les-sous-titres.md` (même dossier) et de `docs/prd.md`.
> Une spec par user story. Groupe : Caméra et sous-titres (`aidd_docs/tasks/camera-et-sous-titres/`) · Plan associé : `PLAN-SPEC-US-033-corriger-les-sous-titres.md` (même dossier).
> La spec décrit **ce que** l'outil doit permettre, du point de vue de l'utilisateur. Le **comment** (pile, stockage, fichiers) est décidé dans le plan.
> Une question sans réponse s'écrit `TBD: <question précise>` à l'endroit concerné. Une spec verrouillée se lit sans se réécrire : un changement passe par une nouvelle US et sa spec.

**Statut** : verrouillée le 2026-12-07

## 1. Intention

- **Ce que l'utilisateur pourra faire** : depuis la fenêtre de fin, le créateur ouvre l'éditeur des sous-titres, relit chaque phrase et corrige le texte ; ses corrections sont enregistrées dans le `.srt`, et la version sous-titrée les reprend.
- **User story** : US-033 – Corriger les sous-titres avant de les incruster
- **S'appuie sur** : `SPEC-US-012-generer-les-sous-titres.md` (le `.srt` à côté de la vidéo) · `SPEC-US-013-incruster-les-sous-titres.md` (fenêtre de fin, « Créer une version sous-titrée ») · `../enregistrer-une-video/SPEC-US-006-retrouver-la-video-a-la-fin.md` (fenêtre de fin)
- **Remplace ou complète** : complète les specs de US-012 et US-013 (corriger le texte dans Wouzz, exclu jusqu'ici)

## 2. Périmètre

**Inclus**
- « Corriger les sous-titres » dans la fenêtre de fin.
- Un éditeur : une ligne par phrase, son heure, son texte modifiable.
- Enregistrer les corrections dans le `.srt`.
- Prévenir avant de perdre des corrections non enregistrées.

**Hors objectifs** (volontairement exclus)
- Changer le moment où une phrase apparaît, couper ou fusionner des phrases.
- Corriger les sous-titres d'une vidéo plus ancienne, hors de sa fenêtre de fin.
- Correcteur d'orthographe automatique.

## 3. Ce que l'utilisateur voit et fait

| Écran | Qui y accède | Ce qu'on y voit | Ce qu'on y fait | Présentation (choisie par la personne) |
|---|---|---|---|---|
| La fenêtre de fin | le créateur (jamais dans la vidéo) | en plus de US-006 et US-013 : « Corriger les sous-titres » quand la vidéo a un `.srt` | ouvrir l'éditeur | sans objet |
| L'éditeur des sous-titres | le créateur (jamais dans la vidéo) | une ligne par phrase : son heure de début (« 01:24 ») et son texte ; en haut, un lecteur de la vidéo ; « Remplacer » ; « Revenir au texte d'origine » | cliquer une phrase : la vidéo y saute et se lit ; corriger un texte ; remplacer un mot partout ; revenir au texte d'origine ; « Enregistrer » ; « Fermer » | une fenêtre à part, protégée de la capture, lecteur en haut et liste des phrases dessous ; sans maquette |
| L'avertissement de fermeture | le créateur | « Vos corrections ne sont pas enregistrées. » | « Enregistrer », « Ne pas enregistrer », « Annuler » | sans objet |

**Maquettes** : sans maquette, suivre ces choix

**Situations à prévoir** : en attente — lecture d'un long `.srt` : sans objet (quelques centaines de phrases au plus) · rien à afficher — sans `.srt` : le bouton n'apparaît pas · échec — `.srt` illisible ou impossible à écrire (fichier ouvert ailleurs, disque plein) : message clair, le `.srt` reste intact, les corrections restent dans l'éditeur · sur téléphone — sans objet

## 4. Informations manipulées

### Phrase des sous-titres

| Information | Obligatoire | Règle | Exemple |
|---|---|---|---|
| Heure de début et de fin | oui | lues dans le `.srt`, jamais modifiées | 00:01:24,300 → 00:01:27,900 |
| Texte | non | modifiable ; vide : la phrase est retirée à l'enregistrement ; deux lignes au plus | « tableau croisé dynamique » |

**Qui peut** : consulter le créateur · ajouter — · modifier le créateur (le texte) · supprimer le créateur (en vidant le texte)

## 5. Règles métier

- « Corriger les sous-titres » ouvre l'éditeur ; les corrections enregistrées remplacent le texte du `.srt`, et la version sous-titrée les reprend. — US-033
- Une phrase vidée de son texte disparaît des sous-titres à l'enregistrement. — US-033
- Fermer l'éditeur avec des corrections non enregistrées demande d'abord quoi en faire. — US-033
- Les heures des phrases ne changent jamais. — US-033
- Un enregistrement qui échoue laisse le `.srt` intact. — US-033
- L'éditeur s'ouvre dans une fenêtre à part, avec un lecteur de la vidéo ; cliquer une phrase y saute et la lit. — décision de la personne
- « Remplacer » change un mot ou une expression dans toutes les phrases d'un coup. — ajout retenu
- La transcription de départ est gardée à côté du `.srt` ; « Revenir au texte d'origine » la remet dans l'éditeur, après confirmation. — ajout retenu

## 6. Scénarios

```gherkin
# language: fr
Fonctionnalité: Corriger les sous-titres avant de les incruster

  Règle: Les corrections enregistrées vont dans le .srt et dans la version sous-titrée

    @US-033-1 @manuel
    Exemple: « dinamique » corrigé en « dynamique »
      Étant donné une vidéo dont les sous-titres disent « tableau croisé dinamique »
      Quand Nadia clique sur « Corriger les sous-titres », corrige « dynamique » et enregistre
      Alors le .srt contient « tableau croisé dynamique »
      Et la version sous-titrée créée ensuite le montre

  Règle: L'éditeur aide à relire et corriger vite

    @US-033-1 @manuel
    Exemple: Clic sur la phrase de 01:24 : la vidéo s'y lit
      Étant donné l'éditeur ouvert
      Quand Nadia clique sur la phrase de 01:24
      Alors le lecteur saute à 01:24 et lit la vidéo

    @US-033-1 @manuel
    Exemple: « dinamique » remplacé partout
      Étant donné « dinamique » dans trois phrases
      Quand Nadia remplace « dinamique » par « dynamique »
      Alors les trois phrases disent « dynamique »

    @US-033-1 @manuel
    Exemple: Retour au texte d'origine
      Étant donné des corrections enregistrées
      Quand Nadia clique sur « Revenir au texte d'origine » et confirme
      Alors l'éditeur montre la transcription de départ

  Règle: Une phrase vidée disparaît

    @US-033-2 @manuel
    Exemple: Phrase « euh voilà » vidée
      Étant donné la phrase « euh voilà » à 02:10
      Quand Nadia vide son texte et enregistre
      Alors cette phrase n'apparaît plus dans les sous-titres

  Règle: Wouzz prévient avant de perdre des corrections

    @US-033-3 @manuel
    Exemple: Fermeture avec une correction non enregistrée
      Étant donné une phrase corrigée et non enregistrée
      Quand Nadia ferme l'éditeur
      Alors Wouzz dit « Vos corrections ne sont pas enregistrées. »
      Et propose « Enregistrer », « Ne pas enregistrer » et « Annuler »

    @US-033-3 @manuel
    Exemple: .srt ouvert dans un autre logiciel au moment d'enregistrer
      Étant donné le .srt verrouillé par un autre logiciel
      Quand Nadia enregistre ses corrections
      Alors un message dit que le fichier n'a pas pu être enregistré
      Et ses corrections restent dans l'éditeur
```

## 7. Données personnelles et accès (obligatoire)

1. **Quelles données personnelles sont nécessaires ?** Le texte de ce que dit le créateur, déjà dans le `.srt` (US-012), sur le PC seulement.
2. **Qui a le droit de voir quoi ?** Le créateur ; l'éditeur n'apparaît jamais dans la vidéo.
3. **Que vit l'utilisateur qui remplit mal un formulaire ?** Un texte de plus de deux lignes : message, le texte reste à raccourcir ; rien n'est perdu.

## 8. Ajouts proposés par Pulse

| Détail | Proposition | Pourquoi ça compte | Décision |
|---|---|---|---|
| Remplacer partout | « Remplacer » un mot dans toutes les phrases (« dinamique » → « dynamique ») | Un mot mal compris revient souvent | retenu |
| Revenir au texte transcrit | « Revenir au texte d'origine » : la transcription de départ est gardée à côté | Annuler toutes les corrections d'un coup | retenu |

## 9. Terminé quand

- Le créateur ouvre l'éditeur depuis la fenêtre de fin, corrige le texte des phrases, enregistre : le `.srt` et la version sous-titrée reprennent ses corrections.
- Une phrase vidée disparaît ; fermer sans enregistrer demande quoi faire ; un échec laisse le `.srt` intact.

## 10. Questions en suspens

Aucune.
