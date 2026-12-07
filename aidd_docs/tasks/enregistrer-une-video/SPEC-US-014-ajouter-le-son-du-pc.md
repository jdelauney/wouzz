# Spécification – Wouzz – US-014 Ajouter le son du PC

> Produit par `/pulse:spec` le 2026-12-07 à partir de `US-014-ajouter-le-son-du-pc.md` (même dossier) et de `docs/prd.md`.
> Une spec par user story. Groupe : Enregistrer une vidéo (`aidd_docs/tasks/enregistrer-une-video/`) · Plan associé : `PLAN-SPEC-US-014-ajouter-le-son-du-pc.md` (même dossier).
> La spec décrit **ce que** l'outil doit permettre, du point de vue de l'utilisateur. Le **comment** (pile, stockage, fichiers) est décidé dans le plan.
> Une question sans réponse s'écrit `TBD: <question précise>` à l'endroit concerné. Une spec verrouillée se lit sans se réécrire : un changement passe par une nouvelle US et sa spec.

**Statut** : verrouillée le 2026-12-07

## 1. Intention

- **Ce que l'utilisateur pourra faire** : en cochant « Son du PC », le créateur enregistre aussi ce que son PC fait entendre (une vidéo, une alerte, un son d'application), mélangé à sa voix sans la couvrir, synchronisé avec l'image.
- **User story** : US-014 – Ajouter le son du PC
- **S'appuie sur** : `SPEC-US-004-enregistrer-l-ecran-avec-les-effets.md` (même dossier : démarrage, barre d'enregistrement, vidéo) · `SPEC-US-005-ajouter-la-voix-du-micro.md` (même dossier : voix, synchronisation, voyant du micro, enregistrer sans voix) · `aidd_docs/tasks/curseur-en-evidence/SPEC-US-003-afficher-les-touches-pressees.md` (case du menu de l'icône, décochée à chaque lancement)
- **Remplace ou complète** : aucune

## 2. Périmètre

**Inclus**
- Une case « Son du PC » dans le menu de l'icône, décochée par défaut.
- Le son du PC dans la vidéo, mélangé à la voix sans la couvrir, synchronisé avec l'image.
- Une vidéo valide même si aucun son n'est joué.

**Hors objectifs** (volontairement exclus)
- Réglage du volume de chaque source (non prévu) ; choix d'une seule application (non prévu).
- Mémorisation de la case d'un lancement à l'autre (US-016, US-017) ; la case dans le panneau de l'icône (US-027).
- Le choix du haut-parleur écouté : celui que Windows utilise par défaut.

## 3. Ce que l'utilisateur voit et fait

| Écran | Qui y accède | Ce qu'on y voit | Ce qu'on y fait | Présentation (choisie par la personne) |
|---|---|---|---|---|
| La case « Son du PC » | le créateur, dans le menu de l'icône près de l'horloge | une case à cocher, décochée au lancement | la cocher ou la décocher | sans objet |

**Maquettes** : sans maquette, suivre ces choix

**Situations à prévoir** : en attente — sans objet · rien à afficher — aucun son joué : la vidéo est valide, la voix intacte · échec — aucune sortie son (ni haut-parleur ni casque) : l'enregistrement démarre avec la voix seule, une notification Windows le dit · sur téléphone — sans objet

**Parcours principal**

```mermaid
flowchart LR
    A[Menu de l'icône] -->|cocher « Son du PC »| B[Démarrer l'enregistrement]
    B -->|un son est joué| C[Vidéo : voix + son du PC]
```

## 4. Informations manipulées

### Piste du son du PC

| Information | Obligatoire | Règle | Exemple |
|---|---|---|---|
| Son du PC | non (seulement si la case est cochée au démarrage) | ce que joue la sortie son par défaut de Windows ; mélangé à la voix, dans la même vidéo | la sonnerie d'une alerte Outlook |
| Décalage avec l'image | oui | imperceptible du début à la fin, même après 30 minutes | 0,02 s à la 30e minute |

**Qui peut** : consulter le créateur (dans sa vidéo) · ajouter le créateur, en enregistrant case cochée · modifier — · supprimer le créateur, en supprimant la vidéo

## 5. Règles métier

- Le son du PC est désactivé par défaut et s'active d'une case à cocher ; il se mélange à la voix sans la couvrir. — US-014
- 🔒 Le son du PC reste synchronisé avec l'image et la voix du début à la fin de la vidéo, même après 30 minutes. — US-014 (règle de US-005 étendue)
- Case décochée : aucun son du PC n'entre dans la vidéo. — US-014
- Sans sortie son, l'enregistrement démarre avec la voix seule et une notification Windows le dit. — décidé par vous
- « Son du PC » est une case du menu de l'icône, décochée à chaque lancement. — ajout Pulse accepté
- Le son du PC baisse d'environ moitié quand la voix parle. — ajout Pulse accepté
- La barre d'enregistrement montre une icône de haut-parleur quand le son du PC est enregistré. — ajout Pulse accepté
- Cocher ou décocher pendant un enregistrement vaut pour le suivant ; le menu le dit. — ajout Pulse accepté
- « Enregistrer sans voix » garde le son du PC s'il est coché. — ajout Pulse accepté

## 6. Scénarios

```gherkin
# language: fr
Fonctionnalité: Ajouter le son du PC

  Règle: Le son du PC est désactivé par défaut et s'active d'une case à cocher

    @US-014-1 @manuel
    Exemple: Case cochée, alerte Outlook pendant l'enregistrement : on l'entend avec la voix
      Étant donné « Son du PC » coché dans le menu de l'icône
      Quand Karim enregistre en parlant et que l'alerte d'Outlook sonne
      Alors la vidéo fait entendre sa voix et la sonnerie de l'alerte

    @US-014-2 @manuel
    Exemple: Case décochée : la sonnerie ne s'entend pas
      Étant donné « Son du PC » décoché
      Quand Karim enregistre en parlant et que l'alerte d'Outlook sonne
      Alors la vidéo fait entendre sa voix seulement

    @US-014-2 @manuel
    Exemple: Wouzz relancé : la case est décochée
      Étant donné Karim a coché « Son du PC » puis quitté Wouzz
      Quand Karim relance Wouzz
      Alors « Son du PC » est décoché

  Règle: Le son du PC reste synchronisé avec l'image et la voix

    @US-014-1 @manuel
    Exemple: Vidéo YouTube montrée pendant 10 minutes : le son reste calé sur l'image
      Étant donné « Son du PC » coché
      Quand Karim enregistre 10 minutes en montrant une vidéo dans son navigateur
      Alors à la 10e minute, le son de la vidéo montrée reste calé sur ses images

  Règle: Sans son joué, la vidéo reste valide

    @US-014-3 @manuel
    Exemple: Case cochée, aucun son joué : la vidéo est valide et la voix intacte
      Étant donné « Son du PC » coché
      Quand Karim enregistre 2 minutes sans qu'aucun son ne soit joué
      Alors la vidéo s'ouvre dans le lecteur de Windows
      Et sa voix s'entend du début à la fin
  Règle: Le son du PC ne couvre pas la voix, et le créateur sait ce qui entre dans la vidéo

    @US-014-1 @manuel
    Exemple: Karim parle par-dessus une vidéo montrée : sa voix reste compréhensible
      Étant donné « Son du PC » coché et une vidéo qui joue dans le navigateur
      Quand Karim commente la vidéo pendant l'enregistrement
      Alors dans la vidéo enregistrée, sa voix se comprend par-dessus le son de la vidéo montrée

    @US-014-1 @manuel
    Exemple: Son du PC enregistré : la barre d'enregistrement le montre
      Étant donné « Son du PC » coché
      Quand Karim démarre un enregistrement
      Alors la barre d'enregistrement montre une icône de haut-parleur

    @US-014-2 @manuel
    Exemple: Case cochée pendant un enregistrement : elle vaut pour le suivant
      Étant donné un enregistrement en cours, « Son du PC » décoché
      Quand Karim coche « Son du PC »
      Alors le menu indique « au prochain enregistrement »
      Et la vidéo en cours ne contient pas le son du PC

    @US-014-1 @manuel
    Exemple: Aucun micro, « Enregistrer sans voix » : le son du PC est gardé
      Étant donné « Son du PC » coché et aucun micro branché
      Quand Karim choisit « Enregistrer sans voix » et joue une alerte Outlook
      Alors la vidéo fait entendre la sonnerie de l'alerte

    @US-014-3 @manuel
    Exemple: Aucune sortie son : la vidéo a la voix seule et une notification le dit
      Étant donné « Son du PC » coché et aucun haut-parleur ni casque
      Quand Karim démarre un enregistrement
      Alors une notification Windows dit que le son du PC n'a pas pu être capté
      Et la vidéo fait entendre sa voix
```

## 7. Données personnelles et accès (obligatoire)

1. **Quelles données personnelles sont nécessaires ?** Aucune de plus que la vidéo elle-même. Le son du PC peut contenir la voix d'autres personnes (une visioconférence) : c'est pourquoi il reste décoché par défaut, et rien n'est gardé hors de la vidéo.
2. **Qui a le droit de voir quoi ?** Le créateur seul, sur son PC ; la vidéo ne quitte pas le PC (100 % local).
3. **Que vit l'utilisateur qui remplit mal un formulaire ?** Sans objet : aucun formulaire dans cette US.

## 8. Ajouts proposés par Pulse

| Détail | Proposition | Pourquoi ça compte | Décision |
|---|---|---|---|
| Emplacement | « Son du PC » est une case du menu de l'icône, décochée à chaque lancement (comme « Afficher aussi la frappe ») | La fenêtre Réglages n'arrive qu'avec US-016 | accepté |
| Mélange | Le son du PC entre à volume réduit (environ la moitié) quand la voix parle | « Sans couvrir la voix » : la voix reste compréhensible par-dessus une vidéo | accepté |
| Voyant | La barre d'enregistrement montre une icône de haut-parleur quand le son du PC est enregistré | Le créateur sait d'un coup d'œil ce qui entre dans la vidéo | accepté |
| Pendant l'enregistrement | Cocher ou décocher pendant un enregistrement vaut pour le suivant ; le menu le dit (« au prochain enregistrement ») | Même règle que le micro ; pas de son qui apparaît en plein milieu | accepté |
| Sans voix | « Enregistrer sans voix » garde le son du PC s'il est coché | Montrer une vidéo sans commenter reste possible | accepté |

## 9. Terminé quand

- Case cochée, la vidéo fait entendre la voix et le son du PC, la voix restant compréhensible.
- Case décochée (par défaut), aucun son du PC n'entre dans la vidéo.
- Le son du PC reste calé sur l'image, et une vidéo sans aucun son joué reste valide.

## 10. Questions en suspens

- aucune
