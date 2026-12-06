# Direction 2 – d2-regie-de-precision

**Thèse** : « Régie de précision » – famille Technique, style « Sombre pour développeurs » : une régie vidéo où chaque réglage se lit d'un coup d'œil. Graphite presque neutre (saturation minimale), accent rose-magenta (proche oklch(0.69 0.25 346)) utilisé en fins filets, indicateurs et bouton REC ; densité compacte, petits rayons (≈4 px), grotesque d'interface nette (hors polices réflexes : pas Inter, Roboto, Poppins, Montserrat, Space Grotesk, DM Sans…) + une police à chasse fixe pour le chrono, les raccourcis clavier (Ctrl + T) et les valeurs numériques ; mouvement minimal.

- **Type** : planche d'identité
- **Axes de différence** : teinte des neutres (graphite presque neutre, contre noir teinté violet en d1) ; densité (compacte, contre normale) ; forme (rayons de 4 et 6 px, séparation par filets, contre surfaces en relief) ; typographie (grotesque IBM Plex Sans + chasse fixe IBM Plex Mono)
- **Écrans couverts** : planche
- **États montrés** : normal, survol, focus, désactivé, chargement, vide, erreur, alerte, succès (modèle commun de la planche)
- **S'appuie sur** : direction provisoire : registre outil, ambiance sombre, personnalité « sobre, précis, discret », couleur « comme Mouzz » (fond presque noir, accent rose-magenta rare)
- **Origine** (pour `retenue/`) : direction d2

## Ce qui la distingue

Les fonds sont en graphite presque neutre (saturation 0,004 à 0,005) : ils ne tirent ni vers le violet ni vers le bleu. Le rose-magenta `oklch(0.69 0.25 346)` est réservé au bouton REC, aux voyants, à l'onglet en cours et au focus. Il couvre moins de 10 % de la surface. Les blocs se séparent par des filets fins plutôt que par des reliefs. Les rayons restent petits : 4 px pour les contrôles, 6 px pour les cartes.

La police à chasse fixe (chaque caractère a la même largeur) IBM Plex Mono sert au chrono (00:12:47), aux raccourcis (Ctrl + Maj + R) et aux valeurs (48 px, 1080p). Les chiffres ne bougent donc pas pendant le décompte. La grotesque (police sans empattements aux formes régulières) IBM Plex Sans porte le reste de l'interface.

## Points à savoir

- Le brandkit n'accepte que les niveaux de texte standard. Le rôle de la police à chasse fixe est donc décrit dans `usages.chasse-fixe` ; les maquettes l'appliqueront au chrono, aux raccourcis et aux valeurs.
- La hauteur des boutons et des champs (`formes.cible`) est fixée à 44 px, le minimum exigé par l'outil. Pour une app de bureau pilotée à la souris, une hauteur plus compacte (32 px) resterait possible. Cet écart serait à justifier dans `docs/design.md`.
- Les couleurs de rôle (succès, alerte, erreur) utilisent des nuances claires sur fonds sombres, pour rester lisibles sur le graphite.
