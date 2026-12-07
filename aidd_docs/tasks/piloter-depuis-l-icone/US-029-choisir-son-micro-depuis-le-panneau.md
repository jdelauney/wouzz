# US-029 – Choisir son micro depuis le panneau

> Produit par `/pulse:spirc version` (étape us) le 2026-12-07 · Groupe : Piloter depuis l'icône (`piloter-depuis-l-icone`) · Référentiel : `docs/user-stories.md`.
> Spec : `SPEC-US-029-choisir-son-micro-depuis-le-panneau.md` · Plan : `PLAN-SPEC-US-029-choisir-son-micro-depuis-le-panneau.md` (dans ce même dossier, une fois écrits).
> Ticket : — (fichiers seuls)

**En tant que** créateur, **je souhaite** choisir le micro dans le panneau de l'icône **afin d'**enregistrer ma voix avec le bon micro sans toucher aux réglages de Windows.

**Priorité** : Essentiel · **Taille** : S · **Dépend de** : US-027, US-005

## Règle(s) métier

- Un micro choisi pendant un enregistrement s'applique au suivant ; la voix en cours ne change pas. — *décidé par vous (proposé par Pulse)*
- Le micro choisi est gardé à la relance ; s'il manque, Wouzz prend le micro par défaut de Windows et prévient. — *proposé par Pulse*

## Exemple concret

- Clara a une webcam avec micro et un micro USB « Rode NT-USB » (fictif ici).
- Dans le panneau, elle choisit « Rode NT-USB » au lieu du micro de la webcam.
- Sa vidéo suivante contient sa voix captée par le micro USB.

## Critères d'acceptation

1. **Cas nominal** – **Étant donné** deux micros branchés, **lorsque** le créateur choisit « Rode NT-USB » dans le panneau puis enregistre, **alors** la vidéo contient sa voix captée par ce micro.
2. **Cas limite** – **Étant donné** un enregistrement en cours, **lorsque** le créateur choisit un autre micro, **alors** le panneau indique « au prochain enregistrement » et la voix en cours continue sur le même micro.
3. **Cas d'erreur** – **Étant donné** le micro choisi débranché, **lorsque** le créateur lance un enregistrement, **alors** Wouzz enregistre avec le micro par défaut de Windows et le prévient.
4. **Cas limite** – **Étant donné** aucun micro branché, **lorsque** le créateur ouvre le panneau, **alors** il lit « Aucun micro trouvé » et peut enregistrer sans voix.

## Hors périmètre de cette US

- Le son du PC (US-014) ; le réglage du volume ou du gain du micro.

## Questions ouvertes

- aucune

## Prête (INVEST et Definition of Ready)

- [x] **INVEST** : indépendante, négociable, utile à l'utilisateur, estimable, petite (S ou M), testable
- [x] Critères d'acceptation complets, dont au moins un cas d'erreur ou limite
- [x] Dépendances notées (« Dépend de »)
- [x] Aucune question bloquante
