# Spécification – Wouzz – US-034 Choisir le style des sous-titres

> Produit par `/pulse:spirc` (étape spec) le 2026-12-11 à partir de `US-034-choisir-le-style-des-sous-titres.md` (même dossier) et de `docs/prd.md`.
> Une spec par user story. Groupe : Caméra et sous-titres (`aidd_docs/tasks/camera-et-sous-titres/`) · Plan associé : `PLAN-SPEC-US-034-choisir-le-style-des-sous-titres.md` (même dossier).
> La spec décrit **ce que** l'outil doit permettre, du point de vue de l'utilisateur. Le **comment** (pile, stockage, fichiers) est décidé dans le plan.

**Statut** : verrouillée le 2026-12-11 (validation déléguée : objectif du créateur « sans me poser de questions » ; les ajouts et choix de Pulse sont à revoir au test groupé)

## 1. Intention

- **Ce que l'utilisateur pourra faire** : régler l'apparence des sous-titres incrustés (police, taille, couleur du texte, couleur et opacité du fond) dans les Réglages, avec un aperçu.
- **User story** : US-034 – Choisir le style des sous-titres (demande d'origine : « choisir police, taille et couleur du texte des sous-titres, plus la couleur et l'opacité du fond »).
- **S'appuie sur** : `SPEC-US-013-incruster-les-sous-titres.md` (incrustation, bandeau, 3 lignes au plus) ; `aidd_docs/tasks/regler-et-memoriser/SPEC-US-016-regler-chaque-effet.md` (fenêtre Réglages, rubriques, pastilles de la palette).
- **Remplace ou complète** : complète `SPEC-US-013-incruster-les-sous-titres.md` : son texte blanc sur bandeau sombre et sa hauteur de texte deviennent le **style d'origine**, désormais réglable.

> **Révision du 2026-12-11, demandée par le créateur au test** (prime en cas d'écart) : la taille n'est plus un choix entre quatre noms mais une **valeur en px** (24 à 120, 54 à l'origine), choisie dans une liste ou tapée. Elle vaut pour une vidéo de 1080 px de haut et suit la hauteur des autres vidéos. Les anciens choix deviennent 42, 54, 68 et 83 px. La fenêtre Réglages est 30 % plus large.

## 2. Périmètre

**Inclus**
- Une rubrique « Sous-titres » dans les Réglages : police, taille, couleur du texte, couleur du fond, opacité du fond, et un aperçu d'une réplique.
- L'incrustation (US-013) applique ce style.
- Le style est gardé d'une session à l'autre.

**Hors objectifs** (volontairement exclus)
- Styles d'apparition (karaoké, mot par mot, fondu, surligneur) : « En attente » du PRD.
- Le style dans l'éditeur de sous-titres (US-033), dans le `.srt` (texte seul) et dans les sous-titres en direct (US-026).
- Le style dans les préréglages (US-017) : il reste à part, quel que soit le préréglage actif.
- Une police installée au choix (seulement une liste fermée), une couleur libre hors palette.

## 3. Ce que l'utilisateur voit et fait

| Écran | Qui y accède | Ce qu'on y voit | Ce qu'on y fait | Présentation (choisie par la personne) |
|---|---|---|---|---|
| Réglages > Sous-titres | le créateur | Police, Taille, Couleur du texte, Couleur du fond, Opacité du fond, et l'aperçu « Voici une réplique de sous-titre » dans le style courant | choisir chaque valeur ; l'aperçu suit aussitôt | comme les autres rubriques (US-016) : liste déroulante pour la police (6 choix), boutons d'option pour la taille (4 choix), pastilles pour les couleurs, curseur pour l'opacité ; enregistrement immédiat (proposé par Pulse) |
| La vidéo sous-titrée (US-013) | le spectateur | les répliques dans le style choisi | — | sans objet |

**Maquettes** : sans maquette, suivre ces choix (rythme rapide).

**Situations à prévoir** : en attente : sans objet (changement immédiat) · rien à afficher : sans objet · échec : un style abîmé dans le fichier revient au style d'origine, sans toucher aux autres réglages · pendant un enregistrement : la rubrique reste consultable ; les changements suivent la règle des autres réglages (US-016).

## 4. Informations manipulées

### Style des sous-titres

| Information | Obligatoire | Règle | Exemple |
|---|---|---|---|
| Police | oui | une des 6 : Segoe UI (origine), Arial, Calibri, Verdana, Georgia, Consolas | Georgia |
| Taille | oui | Petite, Moyenne (origine, celle de US-013), Grande, Très grande | Grande |
| Couleur du texte | oui | une pastille de la palette (11) ; Blanc à l'origine | Jaune |
| Couleur du fond | oui | Noir (origine) ou une pastille de la palette | Bleu |
| Opacité du fond | oui | de 0 à 100 %, par pas de 5 ; 70 % à l'origine | 50 % |

**Qui peut** : consulter, modifier : le créateur, sur son PC · ajouter, supprimer : sans objet (un seul style).

## 5. Règles métier

- Les sous-titres incrustés suivent le style choisi ; sans choix, ils gardent le style d'origine (Segoe UI, Moyenne, Blanc, fond Noir à 70 %). — US-034
- 🔒 Un style abîmé dans le fichier de réglages ne fait jamais perdre les autres réglages : seul le style des sous-titres revient à l'origine. — US-034

## 6. Scénarios

```gherkin
# language: fr
Fonctionnalité: Choisir le style des sous-titres

  Règle: Les sous-titres incrustés suivent le style choisi

    @US-034-1 @manuel
    Exemple: Georgia, Grande, Jaune sur Bleu à 50 % : l'aperçu et la vidéo suivent
      Étant donné le style d'origine des sous-titres
      Quand Camille choisit Georgia, Grande, texte Jaune, fond Bleu à 50 % dans Réglages > Sous-titres
      Alors l'aperçu de la rubrique montre aussitôt ce style
      Et la vidéo sous-titrée suivante montre ses répliques dans ce style

    @US-034-2 @manuel
    Exemple: Fond à 0 % : texte sans bandeau
      Étant donné un fond réglé à 0 %
      Quand une vidéo de 30 secondes est sous-titrée
      Alors ses répliques s'affichent sans bandeau visible

    @US-034-1 @integration
    Exemple: Taille Grande : texte plus haut qu'en Moyenne
      Étant donné une image de 1080 pixels de haut
      Quand la taille Grande est choisie
      Alors la hauteur du texte dépasse les 54 pixels de la taille Moyenne

  Règle: Le style est gardé et un style abîmé revient à l'origine seul

    @US-034-3 @integration
    Exemple: Style relu après un redémarrage
      Étant donné le style Georgia, Grande, Jaune, fond Bleu à 50 % enregistré
      Quand Wouzz relit ses réglages
      Alors il retrouve Georgia, Grande, Jaune, fond Bleu à 50 %

    @US-034-4 @integration
    Plan du scénario: Style abîmé : seul le style revient à l'origine
      Étant donné un fichier de réglages avec un anneau Vert et un style des sous-titres où <abîmé>
      Quand Wouzz relit ses réglages
      Alors le style des sous-titres est celui d'origine
      Et l'anneau reste Vert

      Exemples:
        | abîmé                         |
        | l'opacité vaut 250            |
        | la police vaut « Comic Neue » |
```

## 7. Données personnelles et accès (obligatoire)

1. **Quelles données personnelles sont nécessaires ?** aucune : des préférences d'affichage.
2. **Qui a le droit de voir quoi ?** le créateur seul, sur son PC (100 % local).
3. **Que vit l'utilisateur qui remplit mal un formulaire ?** les choix sont fermés (liste, pastilles, curseur borné) : aucune saisie invalide possible ; un fichier abîmé revient au style d'origine (règle 🔒).

## 8. Ajouts proposés par Pulse

| Détail | Proposition | Pourquoi ça compte | Décision |
|---|---|---|---|
| Aperçu | une réplique d'exemple dans la rubrique, dans le style courant | voir le résultat sans enregistrer une vidéo | accepté (validation déléguée) |
| Polices | liste fermée de 6 polices présentes sur tout Windows 11 | une police absente donnerait une vidéo différente de l'aperçu | accepté (validation déléguée) |
| Taille | 4 tailles nommées plutôt qu'un nombre | la mise en page des 3 lignes reste sûre | changé par le créateur le 2026-12-11 : valeur en px |
| Fond Noir | Noir en plus des 11 pastilles, et choix d'origine | c'est le fond actuel (US-013), absent de la palette | accepté (validation déléguée) |
| Hors préréglages | le style ne change pas avec le préréglage | un style de marque reste le même pour toutes les vidéos | accepté (validation déléguée) |

## 9. Terminé quand

- Le créateur règle police, taille, couleurs et opacité dans Réglages > Sous-titres et voit l'aperçu suivre.
- La vidéo sous-titrée suivante montre ce style.
- Le style est retrouvé après un redémarrage ; un style abîmé revient à l'origine sans toucher au reste.

## 10. Questions en suspens

- Exigence qui se contredit : un texte et un fond de même couleur, ou un fond à 0 % sur un écran clair, rendent les sous-titres illisibles. Choix retenu : laisser le choix au créateur, l'aperçu le montre (pas de blocage).
- aucune autre
