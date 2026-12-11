# US-036 – Lire son texte au prompteur

> Produit par `/pulse:spirc` (étape us) le 2026-12-11 · Groupe : Enregistrer une vidéo (`enregistrer-une-video`) · Référentiel : `docs/user-stories.md`.
> Spec : `SPEC-US-036-lire-son-texte-au-prompteur.md` · Plan : `PLAN-SPEC-US-036-lire-son-texte-au-prompteur.md` (dans ce même dossier, une fois écrits).
> Ticket : — (fichiers seuls)

**En tant que** créateur, **je souhaite** lire mon texte dans un prompteur qui défile devant moi **afin de** dire mon tutoriel sans hésiter, sans que le texte apparaisse dans la vidéo.

**Priorité** : Essentiel · **Taille** : M · **Dépend de** : US-004, US-018

## Règle(s) métier

- Le prompteur est une fenêtre de contrôle : visible par le créateur, jamais dans la vidéo ; s'il ne peut pas être caché de la capture, il ne s'affiche pas. — *décidé par vous (le prompteur) · proposé par Pulse (le refus de s'afficher, règle des fenêtres de contrôle)*

## Exemple concret

- Camille colle dans le prompteur le texte de « Créer une facture dans Atelier Compta » (380 mots).
- Elle lance l'enregistrement, puis la lecture avec Ctrl + Alt + Pavé 5 : le texte monte à 140 mots par minute vers la ligne de lecture.
- Elle met en pause d'un Ctrl + Alt + Pavé 5 pour faire une démonstration, puis reprend. La vidéo ne montre jamais le prompteur.

## Critères d'acceptation

1. **Cas nominal** – **Étant donné** un texte de 380 mots dans le prompteur, **lorsque** le créateur lance la lecture, **alors** le texte défile de façon continue à la vitesse choisie (140 mots par minute à l'origine) et le prompteur n'apparaît pas dans la vidéo enregistrée.
2. **Raccourci** – **Étant donné** la lecture en cours et une autre application au premier plan, **lorsque** le créateur appuie sur Ctrl + Alt + Pavé 5, **alors** le défilement s'arrête, et reprend au même endroit au Ctrl + Alt + Pavé 5 suivant.
3. **Mémorisé** – **Étant donné** un texte écrit dans le prompteur, **lorsque** le créateur ferme le prompteur, quitte puis relance Wouzz et le rouvre, **alors** il retrouve son texte.
4. **Cas limite** – **Étant donné** un prompteur sans texte, **lorsque** le créateur veut lancer la lecture, **alors** la lecture reste impossible et le prompteur l'invite à écrire ou coller son texte ; au-delà de 20 000 caractères, la saisie s'arrête et le compteur le signale.
5. **Lecture animée** – **Étant donné** la granularité Karaoké, Mot par mot ou Ligne, **lorsque** le créateur lance la lecture, **alors** le rendu est celui du projet « prompter ».
6. **Reprise** – **Étant donné** une lecture arrêtée au milieu, **lorsque** le prompteur est rouvert, **alors** il reprend à la même position, même si le texte a changé plus loin.
7. **Préférences** – **Étant donné** les Réglages ouverts à la rubrique « Prompteur », **lorsque** le créateur change une valeur, **alors** le prompteur ouvert la suit aussitôt et elle est gardée.
8. **Commandes discrètes** – **Étant donné** la vue « Lire », **lorsque** le créateur clique sur l'icône « Commandes », **alors** une barre de petits boutons apparaît tout en bas de la fenêtre ; son bouton « Fermer » la cache.

## Hors périmètre de cette US

- Les styles d'apparition du prompteur (mot par mot, karaoké, fondu, surligneur) et le miroir : « En attente » du PRD.
- L'ouverture d'un fichier Markdown ou d'une bibliothèque de textes.
- Le suivi de la voix (défilement piloté par la parole).

## Questions ouvertes

- aucune

## Prête (INVEST et Definition of Ready)

- [x] **INVEST** : indépendante, négociable, utile à l'utilisateur, estimable, petite (S ou M), testable
- [x] Critères d'acceptation complets, dont au moins un cas d'erreur ou limite
- [x] Dépendances notées (« Dépend de »)
- [x] Aucune question bloquante
