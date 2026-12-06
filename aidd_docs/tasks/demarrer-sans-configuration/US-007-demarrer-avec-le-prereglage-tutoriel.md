# US-007 – Démarrer avec le préréglage « Tutoriel »

> Produit par `/pulse:nouveau` le 2026-12-06 · Groupe : Démarrer sans configuration (`demarrer-sans-configuration`) · Référentiel : `docs/user-stories.md`.
> Spec : `SPEC-US-007-demarrer-avec-le-prereglage-tutoriel.md` · Plan : `PLAN-SPEC-US-007-demarrer-avec-le-prereglage-tutoriel.md` (dans ce même dossier, une fois écrits).
> Ticket : — (fichiers seuls)

**En tant que** créateur, **je souhaite** choisir le préréglage « Tutoriel » au premier lancement **afin d'**être prêt à enregistrer sans rien configurer.

**Priorité** : Indispensable · **Taille** : M · **Dépend de** : US-003, US-005

## Règle(s) métier

- Le préréglage « Tutoriel » active l'anneau, les effets de clic, l'affichage des touches et le micro, en 1080p ; le choix est mémorisé pour les lancements suivants. — *proposé par Pulse, accepté*

## Exemple concret

- Claire installe l'outil sur son PC Windows 11 et le lance.
- Un accueil en 2 étapes lui propose le préréglage « Tutoriel », puis vérifie l'accès au micro.
- Moins de 2 minutes après l'installation, elle démarre son premier enregistrement depuis l'icône près de l'horloge.

## Critères d'acceptation

1. **Cas nominal** – **Étant donné** un premier lancement, **lorsque** le créateur choisit « Tutoriel » et termine l'accueil, **alors** l'anneau, les clics, les touches et le micro sont actifs, et l'icône apparaît près de l'horloge.
2. **Cas alternatif** – **Étant donné** l'accueil déjà terminé, **lorsque** le créateur relance l'outil, **alors** l'accueil ne s'affiche plus et le préréglage « Tutoriel » est toujours actif.
3. **Cas d'erreur** – **Étant donné** l'accès au micro refusé pendant l'accueil, **lorsque** le créateur termine l'accueil, **alors** l'outil fonctionne sans voix et affiche comment autoriser le micro plus tard.

## Hors périmètre de cette US

- Création de préréglages personnels (US-017) ; démarrage automatique avec Windows ; programme d'installation (tâche de mise en ligne).

## Questions ouvertes

- aucune

## Prête (INVEST et Definition of Ready)

- [x] **INVEST** : indépendante, négociable, utile à l'utilisateur, estimable, petite (S ou M), testable
- [x] Critères d'acceptation complets, dont au moins un cas d'erreur ou limite
- [x] Dépendances notées (« Dépend de »)
- [x] Aucune question bloquante
