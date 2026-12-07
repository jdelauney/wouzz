# US-027 – Ouvrir le panneau de l'icône

> Produit par `/pulse:spirc version` (étape us) le 2026-12-07 · Groupe : Piloter depuis l'icône (`piloter-depuis-l-icone`) · Référentiel : `docs/user-stories.md`.
> Spec : `SPEC-US-027-ouvrir-le-panneau-de-l-icone.md` · Plan : `PLAN-SPEC-US-027-ouvrir-le-panneau-de-l-icone.md` (dans ce même dossier, une fois écrits).
> Ticket : — (fichiers seuls)

**En tant que** créateur, **je souhaite** ouvrir un panneau d'un clic sur l'icône près de l'horloge **afin de** voir et piloter Wouzz sans ouvrir de fenêtre.

**Priorité** : Essentiel · **Taille** : M · **Dépend de** : US-004, US-007

## Règle(s) métier

- Le panneau agit en direct : l'interrupteur général coupé fait disparaître aussitôt les effets, y compris de la vidéo en cours ; pendant un enregistrement, « Enregistrer » devient « Arrêter ». — *décidé par vous*
- Le panneau est une fenêtre de contrôle : il n'apparaît jamais dans la vidéo. — *décidé par vous (PRD)*
- Le clic droit sur l'icône garde un petit menu natif de secours (Enregistrer ou Arrêter, Quitter). — *décidé par vous (proposé par Pulse)*
- « Enregistrer » enregistre l'écran où se trouvait le curseur à l'ouverture du panneau. — *proposé par Pulse*

## Exemple concret

- Clara prépare un tutoriel « Créer un tableau croisé dynamique » sur son écran principal.
- Elle clique sur l'icône de Wouzz : le panneau s'ouvre au-dessus, « Tutoriel » en tête, effets actifs.
- Elle clique sur « Enregistrer » ; plus tard, elle rouvre le panneau et clique sur « Arrêter ».

## Critères d'acceptation

1. **Cas nominal** – **Étant donné** Wouzz lancé, **lorsque** le créateur clique (gauche) sur l'icône près de l'horloge, **alors** le panneau s'ouvre au-dessus de l'icône, avec en tête le préréglage actif (« Tutoriel »), puis l'interrupteur général, « Enregistrer », « Afficher la frappe » et « Quitter ».
2. **Cas alternatif** – **Étant donné** un enregistrement en cours, **lorsque** le créateur ouvre le panneau et coupe l'interrupteur général, **alors** le bouton affiche « Arrêter », les effets disparaissent aussitôt de la vidéo, et le panneau lui-même n'y apparaît jamais.
3. **Cas limite** – **Étant donné** le panneau ouvert, **lorsque** le créateur clique ailleurs ou appuie sur Échap, **alors** le panneau se ferme ; **et** un clic droit sur l'icône ouvre un petit menu de secours (Enregistrer ou Arrêter, Quitter).
4. **Cas limite** – **Étant donné** deux écrans, **lorsque** le créateur ouvre le panneau avec le curseur sur l'écran secondaire et clique sur « Enregistrer », **alors** c'est l'écran secondaire qui est enregistré.

## Hors périmètre de cette US

- Un interrupteur par effet (US-028) ; le choix du micro (US-029) ; le choix du préréglage dans le panneau (US-017) ; l'accès aux réglages (US-016).

## Questions ouvertes

- Position exacte quand la barre des tâches n'est pas en bas (à trancher à la spec).

## Prête (INVEST et Definition of Ready)

- [x] **INVEST** : indépendante, négociable, utile à l'utilisateur, estimable, petite (S ou M), testable
- [x] Critères d'acceptation complets, dont au moins un cas d'erreur ou limite
- [x] Dépendances notées (« Dépend de »)
- [x] Aucune question bloquante
