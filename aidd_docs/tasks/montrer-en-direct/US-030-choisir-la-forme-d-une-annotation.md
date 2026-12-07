# US-030 – Choisir la forme d'une annotation

> Produit par `/pulse:us` le 2026-12-07 · Groupe : Montrer en direct (`montrer-en-direct`) · Référentiel : `docs/user-stories.md`.
> Spec : `SPEC-US-030-choisir-la-forme-d-une-annotation.md` · Plan : `PLAN-SPEC-US-030-choisir-la-forme-d-une-annotation.md` (dans ce même dossier, une fois écrits).
> Ticket : — (fichiers seuls)

**En tant que** créateur, **je souhaite** choisir la forme de mon annotation **afin de** désigner un élément proprement, sans tracé tremblé.

**Priorité** : Essentiel · **Taille** : M · **Dépend de** : US-010

## Règle(s) métier

- Une annotation a une forme parmi : libre, ligne, flèche, rectangle (coins arrondis ou droits), cercle ou ellipse ; la forme choisie reste choisie jusqu'au prochain changement. — *décidé par vous*

## Exemple concret

- Nadia montre dans Excel la cellule F12 qui contient le total du trimestre.
- Elle choisit la flèche, maintient Ctrl + Maj + D et glisse du titre vers F12.
- Une flèche droite, nette, pointe sur F12, à l'écran et dans la vidéo.

## Critères d'acceptation

1. **Cas nominal** – **Étant donné** la forme « Rectangle arrondi » choisie, **lorsque** le créateur glisse en annotant, **alors** un rectangle aux coins arrondis suit la souris pendant le geste et reste affiché une fois relâché.
2. **Cas alternatif** – **Étant donné** la forme « Cercle ou ellipse » choisie, **lorsque** le créateur glisse en diagonale, **alors** une ellipse inscrite dans la zone parcourue apparaît.
3. **Cas limite** – **Étant donné** une forme choisie, **lorsque** le créateur clique sans glisser en annotant, **alors** rien n'est dessiné.

## Hors périmètre de cette US

- Surligneur, texte, repères numérotés.
- Déplacer ou modifier une forme déjà dessinée.

## Questions ouvertes

- Comment se choisit la forme (panneau, Réglages, touche pendant le maintien) : à trancher dans la spec.

## Prête (INVEST et Definition of Ready)

- [x] **INVEST** : indépendante, négociable, utile à l'utilisateur, estimable, petite (S ou M), testable
- [x] Critères d'acceptation complets, dont au moins un cas d'erreur ou limite
- [x] Dépendances notées (« Dépend de »)
- [x] Aucune question bloquante
