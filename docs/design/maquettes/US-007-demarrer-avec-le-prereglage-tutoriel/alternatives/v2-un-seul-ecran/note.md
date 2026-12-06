# Variante v2 – v2-un-seul-ecran

**Thèse** : « Un seul écran, deux sections » — pas de navigation : les étapes 1 (préréglage) et 2 (micro) sont deux sections numérotées empilées dans la même fenêtre, la section 2 s'active quand la 1 est choisie, un seul bouton « Terminer » en bas ; le plus court chemin vers le premier enregistrement.

- **Type** : maquette d'écrans
- **Axes de différence** : organisation (une seule fenêtre qui défile, sans « Suivant » ni « Précédent ») ; interaction (un seul bouton, « Terminer », toujours visible en bas) ; densité (tout se lit d'un coup sur un écran d'ordinateur, contrairement à l'assistant pas à pas de v1 et à l'aperçu animé de v3)
- **Écrans couverts** : accueil du premier lancement, étape 1 (préréglage « Tutoriel ») et étape 2 (micro), dans la même fenêtre
- **États montrés** : normal (micro-casque USB trouvé, jauge qui bouge) ; vide (aucun micro trouvé) ; chargement (vérification du micro en cours) ; erreur (accès au micro refusé par Windows, avec « Ouvrir les paramètres du micro »)
- **S'appuie sur** : docs/design.md et docs/design/identite/retenue/brandkit.json
- **Origine** (pour `retenue/`) : v2

## Ce qui la distingue

Les deux étapes de la spec deviennent deux sections numérotées, reliées par un rail violet. La carte « Tutoriel » arrive déjà choisie : la section 1 porte une coche, le rail se trace jusqu'à la section 2, qui devient la section en cours. Le créateur lit le préréglage, voit la jauge bouger, et clique sur « Terminer » : un seul clic sépare le lancement du premier enregistrement.

**À propos de `mobile.html`** : Wouzz est réservé à Windows 11, il n'a pas de version pour téléphone. `mobile.html` montre donc l'accueil sur un petit portable : écran de 1366 × 768 avec une mise à l'échelle de 150 %, soit 911 × 512 points visibles (le point est l'unité d'affichage après mise à l'échelle). Sur un écran aussi bas, la fenêtre défile et le pied (le rappel du raccourci et « Terminer ») reste collé en bas. La page s'adapte aussi à 390 px de large pour les captures de contrôle.

**Écart avec la spec, à trancher** : la spec prévoit un bouton « Suivant » entre les étapes. Cette variante le supprime, c'est sa thèse. Si elle est retenue, la spec reste valable sur le fond (2 étapes, « Terminer ») ; seul « Suivant » disparaît du parcours.

**Choix proposés dans la maquette** (à confirmer) : « Terminer » reste actif pendant la vérification du micro, pour ne pas faire attendre ; en cas d'absence de micro ou d'accès refusé, une ligne sous « Terminer » rappelle « Wouzz enregistrera sans voix », et la ligne « Voix du micro » de la carte indique « sans voix pour l'instant ». La croix de la barre de titre porte le nom « Fermer l'accueil et quitter Wouzz » (règle de la spec : l'accueil revient au lancement suivant).

## Plan de composition (maquette)

| Section | Composition (`composition.md`) | Pourquoi |
|---|---|---|
| Ouverture (« Bienvenue dans Wouzz ») | Titre de page aligné à gauche, sur la ligne du contenu | Registre outil : un titre net, sans affiche ; la phrase d'appui dit ce qui suit |
| Section 1 : le préréglage | Éditoriale asymétrique (titre dans une colonne étroite, carte « Tutoriel » dans la large) sur ordinateur ; empilée sur le portable | Une seule carte, déjà choisie : elle se lit comme un résumé, pas comme un choix |
| Section 2 : le micro | Index à filets (lignes « Micro » et « Niveau de votre voix » séparées par des filets) ; message teinté pour « aucun micro » et « accès refusé » | Deux informations à lire d'un coup d'œil : le nom du micro, la jauge |
| Pied : rappel et « Terminer » | Bandeau d'action collé en bas de la fenêtre | Le rappel « Démarrez un enregistrement… » et l'action principale restent visibles, même sur un écran bas |

**Mouvement** : aucune séquence d'ouverture (registre outil). Le rail entre les deux repères se trace une fois à l'ouverture (400 ms, ralenti à l'arrivée), pour signaler que la section 1 est faite et que la 2 est active. Le contenu de la section 2 apparaît en fondu court (200 ms) à chaque changement d'état. La jauge suit la voix en continu ; une roue tourne à vitesse constante pendant la vérification. Micro-interactions : boutons (fond plus clair et légère élévation au survol, échelle 0,98 à la pression), flèche de « Ouvrir les paramètres du micro » qui glisse de 2 px, carte « Tutoriel » qui monte de 1 px au survol, contour violet au focus clavier. Avec « Réduire les animations », la jauge reste fixe à mi-hauteur et le rail s'affiche d'un coup.

**Contrastes mesurés hors brandkit** (`pulse-aidd contraste`) : texte secondaire sur fond choisi (violet foncé) 6,76:1 ; texte secondaire sur surface relevée 6,94:1 ; texte secondaire sur fond d'erreur 5,65:1 ; jauge violette sur son rail 4,82:1 ; violet sur surface 5,24:1 ; succès sur surface 11,30:1.
