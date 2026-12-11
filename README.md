# mouzz-windows

Clone pour Windows de Mouzz Pro (https://mouzz.dev/fr) : mise en évidence du curseur, enregistreur d'écran, sous-titres, affichage des touches, zoom

## Confidentialité

Wouzz fonctionne entièrement sur votre PC : aucun compte, aucun serveur, aucune donnée envoyée. Vos vidéos restent dans `Vidéos\Wouzz` (ou le dossier choisi), vos réglages dans `%APPDATA%\Wouzz`, la transcription est calculée sur le PC.

- **Seul accès à Internet** : le téléchargement unique du modèle de sous-titres (`ggml-small-q5_1.bin`, environ 190 Mo, en HTTPS depuis Hugging Face), proposé à la première activation des sous-titres et jamais lancé sans votre accord.
- **Affichage des touches** : il montre les touches pressées à l'écran et dans la vidéo. L'option « Afficher la frappe » montre aussi le texte tapé : coupez-la avant de saisir un mot de passe ou une donnée sensible. Les champs de mot de passe ne sont jamais affichés.
- **Fenêtres de contrôle** : elles n'apparaissent jamais dans les vidéos ; seuls les effets et la bulle caméra y figurent.
- **Désinstallation** : vos réglages (`%APPDATA%\Wouzz`) et le modèle (`%LOCALAPPDATA%\Wouzz\models`) peuvent rester sur le PC ; supprimez ces dossiers pour tout effacer. Vos vidéos ne sont jamais supprimées.

## Tester en local

Voir « Commandes du projet » dans `docs/technical.md` (rempli par `/pulse:tech`).

## Mettre en ligne

Dépôt distant (privé) : https://github.com/jdelauney/wouzz

Voir « Hébergement et mise en ligne » dans `docs/technical.md`.

## Documents du projet

| Document | Contenu |
|---|---|
| `docs/brief.md` | L'idée, racontée simplement |
| `docs/prd.md` | Le besoin et le périmètre de la première version |
| `docs/technical.md` | Les choix techniques et leurs raisons |
| `docs/user-stories.md` | Le référentiel des user stories, par groupe |
| `aidd_docs/tasks/<epic>/` | Pour chaque user story : son fichier (`US-XXX-…`), sa spécification (`SPEC-US-XXX-…`) et son plan, avec les tâches et leur avancement (`PLAN-SPEC-US-XXX-…`) |
| `aidd_docs/memory/project.md` | La mémoire fonctionnelle durable du projet |
| `aidd_docs/memory/technical.md` | Les choix techniques, contraintes et pièges à conserver |
| `aidd_docs/memory/glossary.md` | Les mots du métier et leur définition commune |
| `aidd_docs/memory/internal/decisions/` | Les décisions difficiles à défaire, et pourquoi |
| `aidd_docs/tasks/` | Les traces de sessions et notes de travail |

Projet construit avec la méthode Pulse (PulseIA).
