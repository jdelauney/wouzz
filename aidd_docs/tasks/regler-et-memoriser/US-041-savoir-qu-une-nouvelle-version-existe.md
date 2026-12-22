# US-041 – Savoir qu'une nouvelle version existe

> Produit par `/pulse:spirc` le 2026-12-22 · Groupe : Régler et mémoriser (`regler-et-memoriser`) · Référentiel : `docs/user-stories.md`.
> Spec : `SPEC-US-041-savoir-qu-une-nouvelle-version-existe.md` · Plan : `PLAN-SPEC-US-041-savoir-qu-une-nouvelle-version-existe.md` (dans ce même dossier, une fois écrits).
> Ticket : —

**En tant que** créateur, **je souhaite** être prévenu qu'une nouvelle version de Wouzz est publiée **afin de** profiter des corrections et des nouveautés sans surveiller la page du projet.

**Priorité** : Essentiel · **Taille** : M · **Dépend de** : US-016, US-027

## Règle(s) métier

- Wouzz annonce la nouvelle version et mène à sa page de téléchargement ; il ne télécharge et n'installe rien. — *décidé par vous*
- La vérification se fait à chaque lancement, sauf si le créateur l'a désactivée ; il peut aussi la demander lui-même. — *décidé par vous*
- Une vérification impossible au lancement ne montre rien et ne retarde rien. — *proposé par Pulse, accepté*

## Exemple concret

- Clara utilise Wouzz 0.2.0 ; la version 0.3.0 vient d'être publiée.
- Elle lance Wouzz, puis ouvre le panneau de l'icône.
- Elle lit « Version 0.3.0 disponible » et, d'un clic, ouvre la page de téléchargement dans son navigateur.

## Critères d'acceptation

1. **Nouvelle version** – **Étant donné** Wouzz 0.2.0 et une version 0.3.0 publiée, **lorsque** le créateur lance Wouzz, **alors** le panneau et la rubrique « À propos » annoncent « Version 0.3.0 disponible », avec un lien vers sa page de téléchargement, et rien n'est installé.
2. **Déjà à jour** – **Étant donné** Wouzz à la dernière version publiée, **lorsque** le créateur clique sur « Vérifier les mises à jour », **alors** il lit « Wouzz est à jour » et le panneau n'annonce rien.
3. **Vérification impossible** – **Étant donné** un PC sans connexion, **lorsque** Wouzz se lance, **alors** aucun message n'apparaît ; **lorsque** le créateur clique sur « Vérifier les mises à jour », **alors** un message lui dit que la vérification n'a pas pu se faire.
4. **Vérification désactivée** – **Étant donné** la vérification au lancement désactivée, **lorsque** le créateur relance Wouzz, **alors** aucune vérification ne se fait tant qu'il ne la demande pas.

## Hors périmètre de cette US

- Télécharger ou installer la nouvelle version depuis Wouzz (« En attente » dans le PRD).
- Ignorer une version, afficher les nouveautés dans Wouzz, notification Windows.

## Questions ouvertes

- aucune

## Prête (INVEST et Definition of Ready)

- [x] **INVEST** : indépendante, négociable, utile à l'utilisateur, estimable, petite (S ou M), testable
- [x] Critères d'acceptation complets, dont au moins un cas d'erreur ou limite
- [x] Dépendances notées (« Dépend de »)
- [x] Aucune question bloquante
