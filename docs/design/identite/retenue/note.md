# Direction 3 – d3-hybride-regie-violette

**Thèse** : Hybride : tout de d2 Régie de précision (famille Technique, densité compacte, petits rayons 4/6 px, filets fins, IBM Plex Sans + IBM Plex Mono pour chrono/raccourcis/valeurs, mouvement minimal), sauf l'accent : la personne n'aime pas le magenta et veut un violet « purple » comme sur pulseia.ch

- **Type** : planche d'identité
- **Axes de différence** : couleur d'accent (violet électrique à la place du magenta de d2) ; teinte des neutres (graphite à peine violacé, au lieu d'un graphite neutre) ; tout le reste repris de d2
- **Écrans couverts** : planche
- **États montrés** : normal, survol, focus, désactivé, chargement, vide, erreur, alerte, succès (modèle commun de la planche)
- **S'appuie sur** : direction d2 retenue par la personne, et le relevé de pulseia.ch (violet `oklch(0.65 0.22 310)`, fond `oklch(0.141 0.005 285.8)`, texte secondaire `oklch(0.7 0.03 300)`)
- **Origine** (pour `retenue/`) : hybride de d2-regie-de-precision (accent violet repris de pulseia.ch)

## Ce qui la distingue

Tout vient de d2 : densité compacte, rayons de 4 et 6 px, filets fins, IBM Plex Sans pour l'interface et IBM Plex Mono (police à chasse fixe : chaque caractère a la même largeur) pour le chrono, les raccourcis et les valeurs. Seul l'accent change : un violet électrique `oklch(0.65 0.22 310)`, décliné en 6 nuances de même teinte. Les neutres prennent une très légère teinte violette (saturation 0,004 à 0,008), comme sur pulseia.ch.

## Points à savoir

- **Contrastes mesurés** : texte sombre sur bouton violet 5,5:1 (4,5:1 exigé) ; focus violet clair sur le fond 11:1 (3:1 exigé).
- **Fond de l'accent doux** : la nuance violet-900 a été assombrie (luminosité 0,24) pour que le texte violet reste lisible dessus (4,7:1).
- **Bouton REC et voyant** : ils passent au violet. Le rouge sert seulement aux erreurs. Les deux teintes sont très éloignées (310 contre 25), et une erreur porte toujours une icône et un message écrit.
- **Anneau autour du curseur** : violet-500 de 4 px, bordé d'un liseré sombre de 1 px à l'extérieur. Il atteint 5,5:1 sur un fond sombre et 3,3:1 sur une fenêtre blanche (3:1 exigé). Le brandkit n'a pas de rôle dédié : la règle est notée dans `usages.anneau-curseur`.
- **Texte secondaire** : `oklch(0.72 0.02 296)`, proche de celui de pulseia.ch, un peu plus clair pour rester lisible sur les surfaces relevées (6,9:1).
- Le corail de pulseia.ch et sa police Figtree ne sont pas repris.
- La hauteur des boutons et des champs reste à 44 px, comme dans d2.
