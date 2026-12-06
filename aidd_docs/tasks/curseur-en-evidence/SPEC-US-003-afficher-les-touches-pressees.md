# Spécification – Wouzz – US-003 Afficher les touches pressées

> Produit par `/pulse:spec` le 2026-12-06 à partir de `US-003-afficher-les-touches-pressees.md` (même dossier) et de `docs/prd.md`.
> Une spec par user story. Groupe : Mettre le curseur en évidence (`aidd_docs/tasks/curseur-en-evidence/`) · Plan associé : `PLAN-SPEC-US-003-afficher-les-touches-pressees.md` (même dossier).
> La spec décrit **ce que** l'outil doit permettre, du point de vue de l'utilisateur. Le **comment** (pile, stockage, fichiers) est décidé dans le plan.
> Une question sans réponse s'écrit `TBD: <question précise>` à l'endroit concerné. Une spec verrouillée se lit sans se réécrire : un changement passe par une nouvelle US et sa spec.

**Statut** : verrouillée le 2026-12-06

## 1. Intention

- **Ce que l'utilisateur pourra faire** : les raccourcis clavier du créateur s'affichent dans un bandeau en bas de l'écran, pour que le spectateur sache quelles touches il presse, sans jamais révéler un mot de passe.
- **User story** : US-003 – Afficher les touches pressées
- **S'appuie sur** : `aidd_docs/tasks/curseur-en-evidence/SPEC-US-001-reperer-le-curseur-grace-a-un-anneau.md` (effets, « Couper les effets »)
- **Remplace ou complète** : aucune

## 2. Périmètre

**Inclus**
- L'affichage des touches : un bandeau qui montre chaque raccourci (touche avec Ctrl, Alt, Maj ou Windows) et chaque touche spéciale, puis s'efface après environ deux secondes.
- Plusieurs raccourcis enchaînés, montrés dans l'ordre sans se chevaucher.
- Le silence complet dans un champ de mot de passe.
- Une option « Afficher aussi la frappe » dans le menu de l'icône près de l'horloge, décochée par défaut, qui montre aussi le texte tapé (décidé par vous à la spec).

**Hors objectifs** (volontairement exclus)
- Les 6 styles d'affichage et le choix de la position (US-016).
- La mémorisation de l'option « Afficher aussi la frappe » d'un lancement à l'autre (réglages mémorisés : US-007, US-016).
- Les sons de frappe.

## 3. Ce que l'utilisateur voit et fait

| Écran | Qui y accède | Ce qu'on y voit | Ce qu'on y fait | Présentation (choisie par la personne) |
|---|---|---|---|---|
| L'affichage des touches | le créateur (et le spectateur, dans les vidéos) | un bandeau discret en bas, au centre de l'écran où se trouve le curseur ; chaque touche écrite en chasse fixe (« Ctrl + T »), bordé d'un liseré, lisible sur fond clair et sombre (`docs/design.md` § 9) | rien : il apparaît au raccourci et s'efface seul | sans objet |
| L'option « Afficher aussi la frappe » | le créateur | une case à cocher dans le menu de l'icône près de l'horloge, décochée par défaut | la cocher ou la décocher | sans objet |

**Maquettes** : sans maquette, suivre ces choix

**Situations à prévoir** : en attente — sans objet · rien à afficher — frappe ordinaire (option décochée), champ de mot de passe ou effets coupés : aucun bandeau · échec — sans objet · sur téléphone — sans objet

**Parcours principal**

```mermaid
flowchart LR
    A[Effets actifs] -->|Ctrl + T| B[Bandeau « Ctrl + T »]
    B -->|environ 2 s| A
    A -->|frappe dans un mot de passe| A
```

## 4. Informations manipulées

### Raccourci affiché

| Information | Obligatoire | Règle | Exemple |
|---|---|---|---|
| Modificateurs | non | Ctrl, Alt, Maj, Win, dans cet ordre | Ctrl + Maj |
| Touche | oui | nom en français, selon la disposition du clavier (AZERTY : « Ctrl + Z ») | T, Entrée, Échap, F5 |

**Qui peut** : consulter le créateur et le spectateur (le bandeau) · ajouter — (chaque raccourci produit son affichage, rien n'est gardé) · modifier — · supprimer —

### Option « Afficher aussi la frappe »

| Information | Obligatoire | Règle | Exemple |
|---|---|---|---|
| Afficher aussi la frappe | oui | cochée ou décochée ; décochée à chaque lancement | décochée |

**Qui peut** : consulter et modifier le créateur, depuis le menu de l'icône · ajouter — · supprimer —

## 5. Règles métier

- Seuls les raccourcis (touche avec Ctrl, Alt, Maj ou Windows) et les touches spéciales s'affichent ; la frappe de texte ordinaire ne s'affiche pas, sauf si l'option « Afficher aussi la frappe » est cochée. — US-003, option décidée par vous
- 🔒 La saisie dans un champ de mot de passe ne s'affiche jamais, raccourcis, touches spéciales et frappe ordinaire compris, même avec l'option « Afficher aussi la frappe » cochée. — US-003
- Un raccourci s'affiche environ deux secondes ; plusieurs raccourcis enchaînés s'affichent dans l'ordre, sans se chevaucher. — US-003
- Les touches spéciales qui s'affichent seules sont Entrée, Échap, Tab, Retour arrière, Suppr et F1 à F12 ; les flèches ne s'affichent pas seules. — décidé par vous
- Avec l'option cochée, le texte tapé s'affiche dans le bandeau au fil de la frappe, et s'efface environ deux secondes après la dernière touche. — décidé par vous
- AltGr + touche (€, @, #) est de la frappe ordinaire ; une majuscule faite avec Maj aussi. — ajout Pulse accepté
- « Couper les effets » coupe aussi l'affichage des touches. — ajout Pulse accepté
- Le bandeau s'affiche en bas de l'écran où se trouve le curseur. — ajout Pulse accepté
- Un même raccourci répété s'affiche avec son nombre de répétitions (« Ctrl + Z ×3 »). — ajout Pulse accepté

## 6. Scénarios

```gherkin
# language: fr
Fonctionnalité: Afficher les touches pressées

  Règle: Seuls les raccourcis et les touches spéciales s'affichent

    @US-003-1 @manuel
    Exemple: Ctrl + T dans Excel : « Ctrl + T » s'affiche puis s'efface après environ deux secondes
      Étant donné l'affichage des touches activé et un tableau sélectionné dans Excel
      Quand Claire presse Ctrl + T
      Alors « Ctrl + T » s'affiche en bas de l'écran
      Et le bandeau s'efface après environ deux secondes

    @US-003-3 @manuel
    Exemple: Phrase tapée dans une cellule : aucune lettre ne s'affiche
      Étant donné l'affichage des touches activé et la cellule A2 en cours de saisie
      Quand Claire tape « Total du trimestre »
      Alors aucun bandeau n'apparaît

    @US-003-3 @manuel
    Exemple: Majuscule tapée avec Maj : c'est de la frappe ordinaire, rien ne s'affiche
      Étant donné l'affichage des touches activé et la cellule A2 en cours de saisie
      Quand Claire tape « Ventes » avec Maj pour le « V »
      Alors aucun bandeau n'apparaît

    @US-003-1 @manuel
    Exemple: Touche Entrée seule : elle s'affiche
      Étant donné l'affichage des touches activé
      Quand Claire valide la cellule A2 avec Entrée
      Alors « Entrée » s'affiche en bas de l'écran

    @US-003-3 @manuel
    Exemple: Flèche seule : elle ne s'affiche pas
      Étant donné l'affichage des touches activé et la cellule A2 sélectionnée
      Quand Claire presse la flèche du bas trois fois
      Alors aucun bandeau n'apparaît

    @US-003-3 @manuel
    Exemple: « @ » tapé avec AltGr : c'est de la frappe ordinaire, rien ne s'affiche
      Étant donné l'affichage des touches activé et la cellule A2 en cours de saisie
      Quand Claire tape « claire@exemple.test » avec AltGr + à pour le « @ »
      Alors aucun bandeau n'apparaît

    @US-003-3 @manuel
    Exemple: Option « Afficher aussi la frappe » cochée : la phrase tapée s'affiche
      Étant donné l'option « Afficher aussi la frappe » cochée dans le menu de l'icône
      Quand Claire tape « Total du trimestre » dans la cellule A2
      Alors « Total du trimestre » s'affiche dans le bandeau au fil de la frappe
      Et le bandeau s'efface environ deux secondes après la dernière touche

    @US-003-1 @manuel
    Exemple: Ctrl + Z pressé trois fois : « Ctrl + Z ×3 »
      Étant donné l'affichage des touches activé
      Quand Claire presse Ctrl + Z trois fois de suite
      Alors le bandeau affiche « Ctrl + Z ×3 »

    @US-003-1 @manuel
    Exemple: Effets coupés : aucun bandeau
      Étant donné les effets coupés depuis l'icône près de l'horloge
      Quand Claire presse Ctrl + T
      Alors aucun bandeau n'apparaît

  Règle: La saisie dans un champ de mot de passe ne s'affiche jamais

    @US-003-2 @integration @securite
    Exemple: Mot de passe tapé dans un champ de mot de passe : aucune touche ne s'affiche
      Étant donné l'affichage des touches activé
      Et le curseur de saisie dans le champ « Mot de passe » de la page de connexion de « compta-demo.test »
      Quand Claire tape « Soleil-2026 » puis presse Entrée
      Alors aucun bandeau n'apparaît

    @US-003-2 @integration @securite
    Exemple: Raccourci pressé dans un champ de mot de passe : il ne s'affiche pas non plus
      Étant donné le curseur de saisie dans le champ « Mot de passe »
      Quand Claire presse Ctrl + V pour coller un mot de passe
      Alors aucun bandeau n'apparaît

    @US-003-2 @integration @securite
    Exemple: Option « Afficher aussi la frappe » cochée et champ de mot de passe : rien ne s'affiche
      Étant donné l'option « Afficher aussi la frappe » cochée
      Et le curseur de saisie dans le champ « Mot de passe »
      Quand Claire tape « Soleil-2026 »
      Alors aucun bandeau n'apparaît

    @US-003-2 @integration @securite
    Exemple: Sortie du champ de mot de passe : les raccourcis s'affichent de nouveau
      Étant donné le curseur de saisie passé du champ « Mot de passe » au champ « Recherche »
      Quand Claire presse Ctrl + A
      Alors « Ctrl + A » s'affiche

  Règle: Plusieurs raccourcis enchaînés s'affichent dans l'ordre, sans se chevaucher

    @US-003-4 @manuel
    Exemple: Ctrl + C puis Ctrl + V : les deux s'affichent dans l'ordre
      Étant donné l'affichage des touches activé et une cellule sélectionnée
      Quand Claire presse Ctrl + C puis Ctrl + V en moins d'une seconde
      Alors « Ctrl + C » puis « Ctrl + V » s'affichent dans cet ordre, sans se chevaucher
```

## 7. Données personnelles et accès (obligatoire)

1. **Quelles données personnelles sont nécessaires ?** Aucune n'est gardée. Les touches pressées sont lues pour décider de l'affichage, puis oubliées : jamais écrites dans un fichier ni dans un journal. La frappe dans un champ de mot de passe n'est pas même transmise au bandeau.
2. **Qui a le droit de voir quoi ?** Le créateur sur son PC ; le bandeau est visible de tous ceux qui voient l'écran (et, plus tard, dans les vidéos) : d'où le silence complet dans les champs de mot de passe.
3. **Que vit l'utilisateur qui remplit mal un formulaire ?** Sans objet : aucun formulaire dans cette US.

## 8. Ajouts proposés par Pulse

| Détail | Proposition | Pourquoi ça compte | Décision |
|---|---|---|---|
| AltGr | AltGr + touche (€, @, #) est de la frappe ordinaire : rien ne s'affiche | Sous Windows, AltGr se comporte comme Ctrl + Alt : sans cette règle, « @ » d'une adresse s'afficherait | accepté |
| Effets coupés | « Couper les effets » (US-001) coupe aussi l'affichage des touches | Un seul geste pour un écran propre | accepté |
| Écran du curseur | Le bandeau s'affiche en bas de l'écran où se trouve le curseur | C'est là que regarde le spectateur, et l'écran enregistré (US-004) | accepté |
| Répétition | Un même raccourci répété (Ctrl + Z trois fois) s'affiche « Ctrl + Z ×3 » | Évite un bandeau qui clignote et montre clairement trois annulations | accepté |
| Emplacement de l'option | « Afficher aussi la frappe » est une case du menu de l'icône, décochée à chaque lancement | La fenêtre Réglages n'arrive qu'avec US-016 ; décochée par défaut, aucune frappe n'est montrée par surprise | accepté (suite de votre choix « Oui, dès cette version ») |

## 9. Terminé quand

- Le créateur presse un raccourci : le spectateur le lit en bas de l'écran pendant environ deux secondes.
- Une phrase tapée normalement n'affiche rien.
- Rien, jamais, ne s'affiche pendant la saisie dans un champ de mot de passe.

## 10. Questions en suspens

- aucune
