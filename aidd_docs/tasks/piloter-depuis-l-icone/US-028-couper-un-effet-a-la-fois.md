# US-028 – Couper un effet à la fois depuis le panneau

> Produit par `/pulse:spirc version` (étape us) le 2026-12-07 · Groupe : Piloter depuis l'icône (`piloter-depuis-l-icone`) · Référentiel : `docs/user-stories.md`.
> Spec : `SPEC-US-028-couper-un-effet-a-la-fois.md` · Plan : `PLAN-SPEC-US-028-couper-un-effet-a-la-fois.md` (dans ce même dossier, une fois écrits).
> Ticket : — (fichiers seuls)

**En tant que** créateur, **je souhaite** couper un seul effet depuis le panneau de l'icône **afin de** garder seulement ceux qui servent mon tutoriel.

**Priorité** : Essentiel · **Taille** : S · **Dépend de** : US-027

## Règle(s) métier

- Un effet coupé disparaît aussitôt, vidéo en cours comprise. — *décidé par vous*
- L'interrupteur général garde les choix effet par effet : réactivé, il rend les mêmes effets. — *proposé par Pulse*
- Les interrupteurs par effet ne sont pas gardés à la relance : le préréglage actif décide (comme US-007). — *proposé par Pulse*

## Exemple concret

- Karim montre une formule Excel : les ondes de clic gênent la lecture.
- Dans le panneau, il coupe « Effets de clic » : l'anneau et l'affichage des touches restent.
- Le lendemain, Wouzz redémarre avec les effets de « Tutoriel ».

## Critères d'acceptation

1. **Cas nominal** – **Étant donné** le panneau ouvert, **lorsque** le créateur coupe « Effets de clic », **alors** ses clics ne montrent plus d'onde, et l'anneau et l'affichage des touches restent visibles.
2. **Cas alternatif** – **Étant donné** « Effets de clic » coupé, **lorsque** le créateur coupe puis réactive l'interrupteur général, **alors** l'anneau et l'affichage des touches reviennent, et les effets de clic restent coupés.
3. **Cas limite** – **Étant donné** un enregistrement en cours, **lorsque** le créateur coupe l'anneau dans le panneau, **alors** l'anneau disparaît aussitôt de la vidéo.
4. **Cas limite** – **Étant donné** un effet coupé, **lorsque** le créateur relance Wouzz, **alors** les effets actifs sont ceux du préréglage actif.

## Hors périmètre de cette US

- Les réglages d'apparence de chaque effet (US-016) ; les effets à la demande (zoom, annotations), pilotés par leurs raccourcis.

## Questions ouvertes

- Liste exacte des interrupteurs selon les effets déjà réalisés (anneau, effets de clic, affichage des touches, projecteur, bulle caméra), à trancher à la spec.

## Prête (INVEST et Definition of Ready)

- [x] **INVEST** : indépendante, négociable, utile à l'utilisateur, estimable, petite (S ou M), testable
- [x] Critères d'acceptation complets, dont au moins un cas d'erreur ou limite
- [x] Dépendances notées (« Dépend de »)
- [x] Aucune question bloquante
