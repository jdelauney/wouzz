# Spécification – Wouzz – US-027 Ouvrir le panneau de l'icône

> Produit par `/pulse:spec` le 2026-12-07 à partir de `US-027-ouvrir-le-panneau-de-l-icone.md` (même dossier) et de `docs/prd.md`.
> Une spec par user story. Groupe : Piloter depuis l'icône (`aidd_docs/tasks/piloter-depuis-l-icone/`) · Plan associé : `PLAN-SPEC-US-027-ouvrir-le-panneau-de-l-icone.md` (même dossier).
> La spec décrit **ce que** l'outil doit permettre, du point de vue de l'utilisateur. Le **comment** (pile, stockage, fichiers) est décidé dans le plan.
> Une question sans réponse s'écrit `TBD: <question précise>` à l'endroit concerné. Une spec verrouillée se lit sans se réécrire : un changement passe par une nouvelle US et sa spec.

**Statut** : verrouillée le 2026-12-07

## 1. Intention

- **Ce que l'utilisateur pourra faire** : d'un clic gauche sur l'icône près de l'horloge, le créateur ouvre un panneau, comme ceux du son et du Wi-Fi de Windows 11, qui montre le préréglage actif et lui permet de couper les effets, d'enregistrer ou d'arrêter, et de quitter ; le panneau n'apparaît jamais dans la vidéo.
- **User story** : US-027 – Ouvrir le panneau de l'icône
- **S'appuie sur** : `aidd_docs/tasks/enregistrer-une-video/SPEC-US-004-enregistrer-l-ecran-avec-les-effets.md` (démarrer et arrêter, écran du curseur, fenêtres de contrôle hors de la vidéo) · `aidd_docs/tasks/demarrer-sans-configuration/SPEC-US-007-demarrer-avec-le-prereglage-tutoriel.md` (préréglage « Tutoriel ») · `aidd_docs/tasks/curseur-en-evidence/SPEC-US-003-afficher-les-touches-pressees.md` (« Afficher aussi la frappe » et son avertissement) · les specs de US-011, US-012, US-014 et US-015 (cases « Bulle caméra », « Sous-titres », « Son du PC », « Pause » du menu de l'icône)
- **Remplace ou complète** : complète le menu de l'icône de US-001 à US-004 et les cases ajoutées par US-011, US-012, US-014 et US-015 : le clic gauche ouvre le panneau, qui reprend ces cases ; le clic droit ouvre un menu de secours

## 2. Périmètre

**Inclus**
- Ouvrir le panneau d'un clic gauche, au-dessus de l'icône ; le fermer en cliquant ailleurs ou par Échap.
- En tête, le préréglage actif ; puis l'interrupteur général des effets, « Enregistrer » ou « Arrêter », « Afficher la frappe », « Quitter ».
- Un menu de secours au clic droit : « Enregistrer » ou « Arrêter », « Quitter ».
- Enregistrer l'écran où se trouvait le curseur à l'ouverture du panneau.

**Hors objectifs** (volontairement exclus)
- Un interrupteur par effet (US-028) ; le choix du micro (US-029).
- Choisir le préréglage dans le panneau (US-017) ; ouvrir les réglages (US-016).

## 3. Ce que l'utilisateur voit et fait

| Écran | Qui y accède | Ce qu'on y voit | Ce qu'on y fait | Présentation (choisie par la personne) |
|---|---|---|---|---|
| Le panneau de l'icône | le créateur (jamais dans la vidéo) | en tête le préréglage actif (« Tutoriel ») ; l'interrupteur général des effets ; « Enregistrer » (« Arrêter » pendant un enregistrement) ; « Afficher la frappe » et son avertissement ; puis « Son du PC », « Sous-titres », « Bulle caméra » ; « Pause » pendant un enregistrement ; « Quitter » | couper ou rétablir les effets, enregistrer ou arrêter, mettre en pause, cocher la frappe, le son du PC, les sous-titres, la bulle caméra, quitter ; fermer (clic ailleurs, Échap, second clic sur l'icône) | une seule colonne, préréglage en tête, interrupteurs et cases en lignes, bouton principal « Enregistrer » ; sans maquette, d'après `docs/design.md` |
| Le menu de secours | le créateur | au clic droit sur l'icône : « Enregistrer » ou « Arrêter », « Quitter » | enregistrer ou arrêter, quitter | sans objet |

**Maquettes** : sans maquette, suivre ces choix

**Situations à prévoir** : en attente — sans objet (le panneau s'ouvre aussitôt) · rien à afficher — sans objet · échec — le panneau ne peut pas être protégé de la capture : il ne s'ouvre pas, le menu de secours reste disponible · sur téléphone — sans objet

**Parcours principal**

```mermaid
flowchart LR
    A[Clic gauche sur l'icône] --> B[Panneau : Tutoriel, effets, Enregistrer]
    B -->|Enregistrer| C[Écran du curseur enregistré]
    C -->|rouvrir le panneau| D[« Arrêter »]
    B -->|clic ailleurs, Échap| E[Panneau fermé]
```

## 4. Informations manipulées

### État de Wouzz montré dans le panneau

| Information | Obligatoire | Règle | Exemple |
|---|---|---|---|
| Préréglage actif | oui | son nom, en tête | « Tutoriel » |
| Effets | oui | actifs ou coupés ; même état que les raccourcis et le menu de secours | actifs |
| Enregistrement | oui | en cours ou non : le bouton dit « Enregistrer » ou « Arrêter » | « Arrêter » |
| Frappe | oui | affichée ou non, comme US-003 | non affichée |
| Son du PC, Sous-titres, Bulle caméra | oui | cochées ou non, mêmes règles que leurs US | « Sous-titres » coché |
| Pause | pendant un enregistrement | en pause ou non, comme US-015 | en pause |
| Écran à enregistrer | oui | celui où se trouvait le curseur à l'ouverture du panneau | l'écran secondaire |

**Qui peut** : consulter le créateur · ajouter — · modifier le créateur (effets, enregistrement, frappe) · supprimer —

## 5. Règles métier

- Le panneau agit en direct : l'interrupteur général coupé fait disparaître aussitôt les effets, y compris de la vidéo en cours. — US-027
- Pendant un enregistrement, « Enregistrer » devient « Arrêter ». — US-027
- Le panneau est une fenêtre de contrôle : il n'apparaît jamais dans la vidéo. — US-027
- Le clic droit sur l'icône ouvre un petit menu de secours : « Enregistrer » ou « Arrêter », « Quitter ». — US-027
- « Enregistrer » enregistre l'écran où se trouvait le curseur à l'ouverture du panneau. — US-027
- Le panneau se ferme quand le créateur clique ailleurs ou appuie sur Échap. — US-027
- Le panneau s'ouvre au-dessus de l'icône, entièrement visible, sans couvrir la barre des tâches (Windows 11 la place toujours en bas). — US-027
- Les cases « Son du PC », « Sous-titres » et « Bulle caméra », et « Pause » pendant un enregistrement, passent du menu de l'icône au panneau, avec les mêmes règles. — décidé par vous
- Le panneau suit `docs/design.md`, sans maquette. — décidé par vous
- Le panneau se ferme dès « Enregistrer » ou « Arrêter ». — ajout Pulse accepté
- Tout le panneau se pilote au clavier (Tab, Espace, Entrée), le focus visible. — ajout Pulse accepté
- Un second clic sur l'icône referme le panneau. — ajout Pulse accepté

## 6. Scénarios

```gherkin
# language: fr
Fonctionnalité: Ouvrir le panneau de l'icône

  Règle: Un clic gauche ouvre le panneau, préréglage actif en tête

    @US-027-1 @manuel
    Exemple: Clic gauche sur l'icône : le panneau s'ouvre au-dessus, « Tutoriel » en tête
      Étant donné Wouzz lancé avec le préréglage « Tutoriel »
      Quand Clara clique sur l'icône de Wouzz près de l'horloge
      Alors le panneau s'ouvre au-dessus de l'icône
      Et il montre « Tutoriel » en tête, puis l'interrupteur des effets, « Enregistrer », « Afficher la frappe » et « Quitter »

    @US-027-1 @manuel
    Exemple: « Enregistrer » puis « Arrêter » depuis le panneau
      Étant donné le panneau ouvert
      Quand Clara clique sur « Enregistrer », puis rouvre le panneau et clique sur « Arrêter »
      Alors l'enregistrement démarre puis s'arrête, et la fenêtre de fin s'ouvre

    @US-027-1 @manuel
    Exemple: Panneau ouvert : les cases « Son du PC », « Sous-titres » et « Bulle caméra » y sont
      Étant donné Wouzz lancé, sans enregistrement
      Quand Clara ouvre le panneau
      Alors elle y trouve « Son du PC », « Sous-titres » et « Bulle caméra », mais pas « Pause »

    @US-027-1 @manuel
    Exemple: Pendant un enregistrement : « Pause » apparaît dans le panneau
      Étant donné un enregistrement en cours
      Quand Clara ouvre le panneau et clique sur « Pause »
      Alors l'enregistrement se met en pause

    @US-027-1 @manuel
    Exemple: Panneau au clavier : Tab jusqu'à « Enregistrer », Entrée
      Étant donné le panneau ouvert
      Quand Clara appuie sur Tab jusqu'à « Enregistrer », puis sur Entrée
      Alors le focus est visible à chaque pas, l'enregistrement démarre et le panneau se ferme

  Règle: Le panneau agit en direct et n'apparaît jamais dans la vidéo

    @US-027-2 @manuel
    Exemple: Effets coupés pendant l'enregistrement : ils disparaissent aussitôt de la vidéo
      Étant donné un enregistrement en cours, effets actifs
      Quand Clara ouvre le panneau et coupe l'interrupteur des effets
      Alors le bouton affiche « Arrêter »
      Et les effets disparaissent aussitôt de la vidéo, où le panneau n'apparaît jamais

  Règle: Le panneau se ferme d'un clic ailleurs ou par Échap ; le clic droit garde un menu de secours

    @US-027-3 @manuel
    Exemple: Clic ailleurs : le panneau se ferme
      Étant donné le panneau ouvert
      Quand Clara clique sur le bureau
      Alors le panneau se ferme

    @US-027-3 @manuel
    Exemple: Échap : le panneau se ferme
      Étant donné le panneau ouvert
      Quand Clara appuie sur Échap
      Alors le panneau se ferme

    @US-027-3 @manuel
    Exemple: Clic droit sur l'icône : le menu de secours
      Étant donné Wouzz lancé, sans enregistrement
      Quand Clara fait un clic droit sur l'icône
      Alors un petit menu propose « Enregistrer » et « Quitter »

    @US-027-3 @manuel
    Exemple: Second clic sur l'icône : le panneau se ferme
      Étant donné le panneau ouvert
      Quand Clara clique de nouveau sur l'icône
      Alors le panneau se ferme

  Règle: « Enregistrer » enregistre l'écran du curseur à l'ouverture du panneau

    @US-027-4 @manuel
    Exemple: Curseur sur l'écran secondaire à l'ouverture : l'écran secondaire est enregistré
      Étant donné deux écrans, le curseur sur l'écran secondaire
      Quand Clara ouvre le panneau et clique sur « Enregistrer »
      Alors c'est l'écran secondaire qui est enregistré
```

## 7. Données personnelles et accès (obligatoire)

1. **Quelles données personnelles sont nécessaires ?** Aucune : le panneau montre l'état de Wouzz seulement.
2. **Qui a le droit de voir quoi ?** Le créateur sur son PC ; le panneau n'apparaît jamais dans les vidéos.
3. **Que vit l'utilisateur qui remplit mal un formulaire ?** Sans objet : aucun formulaire dans cette US.

## 8. Ajouts proposés par Pulse

| Détail | Proposition | Pourquoi ça compte | Décision |
|---|---|---|---|
| Fermeture après Enregistrer | Le panneau se ferme dès « Enregistrer » ou « Arrêter » | Le compte à rebours et l'écran restent dégagés | accepté |
| Clavier | Tout le panneau se pilote au clavier (Tab, Espace, Entrée), le focus visible | Accessibilité ; même usage que les panneaux de Windows | accepté |
| Clic sur l'icône, panneau ouvert | Un second clic sur l'icône referme le panneau | Le geste habituel des panneaux de Windows 11 | accepté |

## 9. Terminé quand

- Un clic gauche sur l'icône ouvre le panneau au-dessus d'elle, « Tutoriel » en tête, et il se ferme d'un clic ailleurs ou par Échap.
- Depuis le panneau, le créateur coupe les effets, enregistre l'écran du curseur, arrête et quitte, en direct ; le panneau n'apparaît jamais dans la vidéo.
- Le clic droit sur l'icône ouvre un menu de secours « Enregistrer » ou « Arrêter », « Quitter ».

## 10. Questions en suspens

- aucune
