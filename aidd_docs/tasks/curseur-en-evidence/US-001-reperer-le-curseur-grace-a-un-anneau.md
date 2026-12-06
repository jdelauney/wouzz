# US-001 – Repérer le curseur grâce à un anneau

> Produit par `/pulse:nouveau` le 2026-12-06 · Groupe : Mettre le curseur en évidence (`curseur-en-evidence`) · Référentiel : `docs/user-stories.md`.
> Spec : `SPEC-US-001-reperer-le-curseur-grace-a-un-anneau.md` · Plan : `PLAN-SPEC-US-001-reperer-le-curseur-grace-a-un-anneau.md` (dans ce même dossier, une fois écrits).
> Ticket : — (fichiers seuls)

**En tant que** créateur, **je souhaite** qu'un anneau entoure mon curseur **afin que** le spectateur le repère à tout moment.

**Priorité** : Indispensable · **Taille** : M · **Dépend de** : —

## Règle(s) métier

- L'anneau suit le curseur sur tous les écrans, sans jamais gêner les clics ni la saisie. — *proposé par Pulse*

## Exemple concret

- Claire Martin, formatrice Excel, prépare un tutoriel « Tableaux croisés dynamiques » sur deux écrans.
- Elle active les effets depuis l'icône près de l'horloge.
- Un anneau entoure son curseur ; quand elle passe sur le second écran, l'anneau suit, et ses clics atteignent bien les cellules sous l'anneau.

## Critères d'acceptation

1. **Cas nominal** – **Étant donné** les effets activés, **lorsque** le créateur déplace la souris, **alors** un anneau entoure le curseur et le suit sans décalage visible.
2. **Cas limite** – **Étant donné** l'anneau affiché au-dessus d'un bouton, **lorsque** le créateur clique, **alors** le clic atteint le bouton comme si l'anneau n'existait pas.
3. **Cas alternatif** – **Étant donné** deux écrans, **lorsque** le curseur passe d'un écran à l'autre, **alors** l'anneau le suit sur le second écran.
4. **Activer et couper** – **Étant donné** l'icône près de l'horloge, **lorsque** le créateur choisit « Couper les effets », **alors** l'anneau disparaît, et réapparaît avec « Activer les effets ».

## Hors périmètre de cette US

- Couleur, taille et style de l'anneau réglables (US-016) ; pulsation de l'anneau ; enregistrement (US-004).

## Questions ouvertes

- aucune

## Prête (INVEST et Definition of Ready)

- [x] **INVEST** : indépendante, négociable, utile à l'utilisateur, estimable, petite (S ou M), testable
- [x] Critères d'acceptation complets, dont au moins un cas d'erreur ou limite
- [x] Dépendances notées (« Dépend de »)
- [x] Aucune question bloquante
