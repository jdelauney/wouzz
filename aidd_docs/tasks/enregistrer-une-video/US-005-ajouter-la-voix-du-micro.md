# US-005 – Ajouter la voix du micro

> Produit par `/pulse:nouveau` le 2026-12-06 · Groupe : Enregistrer une vidéo (`enregistrer-une-video`) · Référentiel : `docs/user-stories.md`.
> Spec : `SPEC-US-005-ajouter-la-voix-du-micro.md` · Plan : `PLAN-SPEC-US-005-ajouter-la-voix-du-micro.md` (dans ce même dossier, une fois écrits).
> Ticket : — (fichiers seuls)

**En tant que** créateur, **je souhaite** que ma voix soit enregistrée avec l'écran **afin d'**expliquer ce que je montre.

**Priorité** : Indispensable · **Taille** : M · **Dépend de** : US-004

## Règle(s) métier

- Le son de la voix reste synchronisé avec l'image du début à la fin de la vidéo. — *proposé par Pulse*

## Exemple concret

- Claire a branché un micro-casque USB.
- Elle démarre un enregistrement et dit « Je clique sur Insertion, puis Tableau croisé dynamique » au moment où elle clique.
- Dans la vidéo, sa voix et son clic arrivent au même moment, y compris à la 10e minute.

## Critères d'acceptation

1. **Cas nominal** – **Étant donné** un micro disponible, **lorsque** le créateur parle pendant l'enregistrement, **alors** sa voix s'entend dans la vidéo, synchronisée avec l'image.
2. **Cas d'erreur** – **Étant donné** aucun micro branché, **lorsque** le créateur démarre un enregistrement, **alors** un message l'en avertit et lui propose d'enregistrer sans voix.
3. **Cas d'erreur (accès)** – **Étant donné** l'accès au micro refusé dans Windows, **lorsque** le créateur démarre un enregistrement, **alors** un message explique comment l'autoriser.
4. **Cas limite** – **Étant donné** un enregistrement de 30 minutes, **lorsque** le créateur le regarde, **alors** le décalage entre la voix et l'image reste imperceptible.

## Hors périmètre de cette US

- Choix du micro dans les réglages (US-016 ; ici le micro par défaut de Windows) ; son du PC (US-014) ; réduction du bruit.

## Questions ouvertes

- aucune

## Prête (INVEST et Definition of Ready)

- [x] **INVEST** : indépendante, négociable, utile à l'utilisateur, estimable, petite (S ou M), testable
- [x] Critères d'acceptation complets, dont au moins un cas d'erreur ou limite
- [x] Dépendances notées (« Dépend de »)
- [x] Aucune question bloquante
