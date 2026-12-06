# US-003 – Afficher les touches pressées

> Produit par `/pulse:nouveau` le 2026-12-06 · Groupe : Mettre le curseur en évidence (`curseur-en-evidence`) · Référentiel : `docs/user-stories.md`.
> Spec : `SPEC-US-003-afficher-les-touches-pressees.md` · Plan : `PLAN-SPEC-US-003-afficher-les-touches-pressees.md` (dans ce même dossier, une fois écrits).
> Ticket : — (fichiers seuls)

**En tant que** créateur, **je souhaite** que mes raccourcis clavier s'affichent à l'écran **afin que** le spectateur sache quelles touches je presse.

**Priorité** : Indispensable · **Taille** : M · **Dépend de** : US-001

## Règle(s) métier

- Seuls les raccourcis (touche avec Ctrl, Alt, Maj ou Windows, et les touches spéciales comme Entrée ou Échap) s'affichent ; la saisie dans un champ de mot de passe ne s'affiche jamais. — *proposé par Pulse, accepté*

## Exemple concret

- Claire sélectionne un tableau et presse Ctrl + T.
- Un bandeau discret affiche « Ctrl + T » en bas de l'écran pendant deux secondes.
- Plus tard, elle se connecte à son compte : rien ne s'affiche pendant qu'elle tape son mot de passe.

## Critères d'acceptation

1. **Cas nominal** – **Étant donné** l'affichage des touches activé, **lorsque** le créateur presse Ctrl + T, **alors** « Ctrl + T » s'affiche à l'écran puis s'efface après environ deux secondes.
2. **Cas d'erreur (sécurité)** – **Étant donné** le curseur de saisie dans un champ de mot de passe, **lorsque** le créateur tape des caractères, **alors** aucune touche ne s'affiche.
3. **Cas limite** – **Étant donné** une frappe de texte ordinaire (lettres sans modificateur), **lorsque** le créateur écrit une phrase, **alors** les lettres ne s'affichent pas.
4. **Cas alternatif** – **Étant donné** plusieurs raccourcis enchaînés, **lorsque** le créateur presse Ctrl + C puis Ctrl + V, **alors** les deux s'affichent dans l'ordre, sans se chevaucher.

## Hors périmètre de cette US

- Les 6 styles d'affichage et le choix de la position (US-016) ; l'affichage de toutes les lettres tapées.

## Questions ouvertes

- Faut-il une option pour afficher aussi la frappe ordinaire ? (à trancher à la spec, non bloquant)

## Prête (INVEST et Definition of Ready)

- [x] **INVEST** : indépendante, négociable, utile à l'utilisateur, estimable, petite (S ou M), testable
- [x] Critères d'acceptation complets, dont au moins un cas d'erreur ou limite
- [x] Dépendances notées (« Dépend de »)
- [x] Aucune question bloquante
