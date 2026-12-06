# Direction 1 – d1-studio-nocturne

**Thèse** : « Studio nocturne » – famille Moderne, style « Logiciel sombre haut de gamme » : un studio calme où seul ce qui compte s'allume. Noir teinté violet-bleu (teinte ~285), surfaces en léger relief plus claires que le fond, accent rose-magenta lumineux (proche oklch(0.69 0.25 346)) réservé au bouton d'enregistrement, à l'état actif et à l'anneau par défaut ; une grotesque aux formes douces (hors polices réflexes : pas Inter, Roboto, Poppins, Montserrat, Space Grotesk, DM Sans…), arrondis moyens (2 rayons au plus), densité normale, mouvement court.

- **Type** : planche d'identité
- **Axes de différence** : couleur des neutres (noir teinté violet, et non graphite neutre), densité (normale, et non compacte), forme (arrondis moyens de 8 et 14 px, et non petits), typographie (une seule grotesque douce, Onest, sans police à chasse fixe)
- **Écrans couverts** : planche
- **États montrés** : normal, survol, focus, actif, désactivé, chargement, vide, erreur, alerte, succès (sur la planche)
- **S'appuie sur** : direction provisoire : personnalité « sobre, précis, discret », ambiance sombre, couleur « comme Mouzz » (fond presque noir, accent rose-magenta rare), registre outil, scène d'usage : le créateur règle Wouzz sur son PC juste avant d'enregistrer, concentré, souvent sur grand écran
- **Origine** : direction d1

## Ce qui la distingue

Le fond est un noir légèrement violet (teinte 285). Les surfaces sont un cran plus claires, comme posées en léger relief. Une seule couleur vive, le rose-magenta `oklch(0.69 0.25 346)`, marque le bouton « Démarrer l'enregistrement », le point REC, l'effet actif et l'anneau par défaut : tout le reste se tait.

La police Onest est une grotesque (une police sans empattements, aux formes simples) aux courbes douces. Elle sert pour tout, en deux tailles de rayon d'arrondi (8 px pour les contrôles, 14 px pour les cartes) et des animations courtes (120 à 400 ms).

Choix à noter :
- Le texte posé sur l'accent est presque noir, comme chez Mouzz : 4,5:1 au moins sur les trois nuances d'accent (repos, survol, pression).
- Le chrono de la barre d'enregistrement pourra employer les chiffres à largeur égale d'Onest (`font-variant-numeric: tabular-nums`), sans seconde police.
- Les couleurs de rôle (succès, alerte, erreur) prennent leur nuance claire pour le texte et leur nuance foncée pour le fond, comme le veut un thème sombre.
