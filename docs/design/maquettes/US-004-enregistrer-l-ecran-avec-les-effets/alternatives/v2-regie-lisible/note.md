# Variante v2 – v2-regie-lisible

**Thèse** : « Régie lisible » — une barre un peu plus large, façon régie de précision, qui dit tout sans survol : voyant + REC + chrono, l'écran enregistré (« Écran 2 »), et le bouton « Arrêter » accompagné de son raccourci « Ctrl + Maj + R » en chasse fixe ; poignée de déplacement intégrée.

- **Type** : maquette d'écrans
- **Axes de différence** : densité (tout affiché en permanence, aucune info-bulle), organisation (trois zones séparées par des filets : état, écran enregistré, arrêt), interaction (poignée de déplacement visible, raccourci écrit sur le bouton)
- **Écrans couverts** : la barre d'enregistrement (US-004), le compte à rebours au centre de l'écran enregistré, le menu de l'icône près de l'horloge (état prêt), la notification Windows « disque plein »
- **États montrés** : normal = enregistrement en cours (REC 04:12) ; vide = prêt, aucune barre, menu de l'icône ouvert sur « Démarrer l'enregistrement » ; chargement = compte à rebours (« 3 » sur ordinateur, « 2 » sur portable) ; erreur = disque plein, barre disparue, notification Windows. En plus : survol, focus clavier, pression d'Arrêter et poignée saisie
- **S'appuie sur** : docs/design.md et docs/design/identite/retenue/brandkit.json
- **Origine** (pour `retenue/`) : v2, sans hybride

## Ce qui la distingue

La barre se lit d'un coup d'œil, sans survol : le voyant violet qui pulse, REC et le chrono en IBM Plex Mono, puis « Écran 2 · 1920×1080 », puis « Arrêter » avec Ctrl + Maj + R écrit dessus. Elle mesure environ 650 px de large sur 52 px de haut, et garde la même largeur dans tous ses états pour ne pas sauter pendant l'enregistrement. Le compromis : sur un portable de 1366 px, elle couvre près de la moitié de la largeur en haut de l'écran.

**À propos de `mobile.html`** : Wouzz fonctionne seulement sous Windows 11. Ce fichier montre donc la même barre sur un écran d'ordinateur portable de 1366 × 768, en pixels réels (« Écran 1 · 1366×768 »), et non sur un téléphone. Il s'ouvre au mieux dans une fenêtre d'au moins 1366 px de large ; plus étroite, la vue se recadre sur le centre de l'écran, là où se trouve la barre. Les captures automatiques à 390 px montrent donc l'écran recadré : c'est voulu. Sur ce fichier, l'état normal montre le focus clavier posé sur « Arrêter ».

**Point à trancher** : pendant le compte à rebours, « Arrêter » est grisé (désactivé). La spec ne dit pas si on peut annuler pendant le compte à rebours.

## Plan de composition (maquette)

| Section | Composition (`composition.md`) | Pourquoi |
|---|---|---|
| Écran enregistré (Excel « Ventes 2026 ») | Plein cadre | La barre se juge en situation, sur un fond clair, avec l'anneau violet autour du curseur |
| Légende de l'état | Éditoriale asymétrique (4/8) | Le nom de l'état à gauche, ce qui se passe à droite |
| La barre à taille réelle, état par état (ordinateur) ; ce que la barre change sur un petit écran (portable) | Index à filets | Une ligne par état ou par point à vérifier, nom à gauche, barre réelle à droite |

**Mouvement** : la barre arrive en 200 ms (léger glissement vers le bas et fondu) ; le voyant pulse lentement (2,4 s, opacité et échelle) ; l'anneau du compte à rebours se vide en 1 s à vitesse constante ; la notification arrive en 300 ms. Micro-interactions : Arrêter s'éclaircit et monte de 1 px au survol, se resserre à 0,98 à la pression ; la poignée prend un fond au survol et le violet sombre quand on la saisit ; les lignes de l'index prennent un fond au survol. Avec « Réduire les animations », le voyant reste fixe et plein.

## Vérifications

- `pulse-aidd maquettes verifier` : aucun anti-pattern détectable.
- `pulse-aidd maquettes capturer` : aucun défaut détecté (1280 px et 390 px, quatre états).
- Contrastes mesurés hors brandkit : REC violet sur la barre 5,24:1 ; titre d'Excel (texte clair sur vert) 5,68:1 ; en-têtes d'Excel 10,71:1 ; anneau violet sur le fond clair d'Excel 3,28:1 (seuil 3:1 des éléments graphiques), avec un liseré sombre en plus. Focus clavier (violet clair sur la barre) : 10,42:1.
