# US-016 – Régler chaque effet

> Produit par `/pulse:nouveau` le 2026-12-06 · Groupe : Régler et mémoriser (`regler-et-memoriser`) · Référentiel : `docs/user-stories.md`.
> Spec : `SPEC-US-016-regler-chaque-effet.md` · Plan : `PLAN-SPEC-US-016-regler-chaque-effet.md` (dans ce même dossier, une fois écrits).
> Ticket : — (fichiers seuls)

**En tant que** créateur, **je souhaite** régler l'apparence de chaque effet **afin de** l'adapter au style de mes tutoriels.

**Priorité** : Essentiel · **Taille** : M · **Dépend de** : US-007

## Règle(s) métier

- Chaque réglage s'applique immédiatement, sans redémarrer, et se conserve après fermeture de l'outil. — *proposé par Pulse*

## Exemple concret

- Karim trouve l'anneau rouge trop voyant pour ses tutoriels sobres.
- Dans Réglages > Curseur, il choisit le bleu et réduit la taille : l'anneau change aussitôt à l'écran.
- Le lendemain, l'anneau est toujours bleu et plus petit.

## Critères d'acceptation

1. **Cas nominal** – **Étant donné** la fenêtre Réglages, **lorsque** le créateur change la couleur ou la taille d'un effet, **alors** l'effet change aussitôt à l'écran.
2. **Cas alternatif** – **Étant donné** des réglages modifiés, **lorsque** le créateur relance l'outil, **alors** ses réglages sont conservés.
3. **Cas d'erreur** – **Étant donné** un fichier de réglages abîmé, **lorsque** l'outil démarre, **alors** il revient aux réglages du préréglage « Tutoriel » et le signale.
4. **Cas alternatif** – **Étant donné** des réglages modifiés, **lorsque** le créateur clique sur « Rétablir », **alors** les réglages de l'onglet reviennent à ceux du préréglage.

## Hors périmètre de cette US

- Raccourcis (US-018) ; préréglages nommés (US-017).

## Questions ouvertes

- Liste exacte des réglages par onglet (à trancher à la spec).

## Prête (INVEST et Definition of Ready)

- [x] **INVEST** : indépendante, négociable, utile à l'utilisateur, estimable, petite (S ou M), testable
- [x] Critères d'acceptation complets, dont au moins un cas d'erreur ou limite
- [x] Dépendances notées (« Dépend de »)
- [x] Aucune question bloquante
