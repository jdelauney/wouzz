# Mémoire technique

La pile et ses règles générales sont dans la section « Stack technique » de `CLAUDE.md` et dans `docs/technical.md` ; les raisons des choix, dans « Décisions techniques » ci-dessous. Ce fichier garde seulement ce qui est **propre à ce projet** et invisible à la seule lecture du code.

## Conventions propres au projet

- Disque SATA lent : jamais deux cargo en même temps ; `-j 3` et `-- --test-threads=3` pour test et clippy, `CARGO_BUILD_JOBS=3` pour `tauri dev`, pas de `tauri dev` pendant un `cargo test`.
- Toute découpe de la bulle caméra passe par `shape_and_place`, sous le verrou du zoom ; la couche Win32 reçoit forme, marge et arrondi en paramètre (`Outline`), sans relire les Réglages.

## Sécurité propre au projet

<!-- Ex. « Seuls les membres du comité voient les adhésions : règle d'accès vérifiée côté serveur ». Supprimer ce commentaire à la première entrée. -->

## Pièges et leçons

- `npx shadcn add` échoue avec `EALLOWSCRIPTS` (réglage `allow-scripts` du `~/.npmrc` personnel) : installer d'abord la dépendance avec `npm install --save-exact`, puis relancer `shadcn add`.
- Biome formate aussi le Markdown : il en est exclu (`biome.json`), pour ne pas réécrire `CLAUDE.md` et les documents Pulse.
- Une fenêtre qui écoute un événement du cœur doit avoir `core:event:allow-listen` dans sa capability, sinon rien n'arrive et aucune erreur ne s'affiche (micro « jamais trouvé » de US-007).
- L'encodeur de `windows-capture` 2.0.1 rogne au lieu de réduire : Wouzz réduit l'image lui-même hors 1080 px.
- La CSP de `tauri.conf.json` ne s'applique pas en `tauri dev` (page servie par Vite) : la vérifier sur l'installeur.
- Un SVG sans `width`/`height` s'étale dans la WebView.
- Un MP4 non renommable 30 s à 1 min après l'arrêt : Wouzz l'a déjà relâché (< 1 ms), le verrou vient d'un autre programme (antivirus, indexeur, aperçu).
- Verr Num allumé, Windows relâche Maj sur le pavé numérique : Ctrl + Maj + pavé ne marche pas, la bulle se place par Ctrl + Alt + pavé.
- Ghosting du clavier : Ctrl + Maj + D + 4 à 6 n'arrive jamais à Windows ; pas d'action liée à plusieurs touches tenues ensemble (forme d'annotation à la molette).
- Un second environnement WebView2 échoue (0x8000FFFF) : toutes les fenêtres partagent l'environnement commun, l'autorisation caméra est réservée à la bulle.
- Media Foundation ne voit pas les caméras DirectShow (NVIDIA Broadcast) : la liste les ajoute par DirectShow.
- `SetWindowPos` depuis un autre fil pendant que le verrou du zoom est tenu peut tout figer.
- Une commande Tauri synchrone tourne sur le fil principal : toute commande qui attend est `async`.
- Un Vite resté ouvert, même d'un autre projet sur le port 1420, bloque `tauri dev` (« Found another Vite dev process ») et l'essai par le verifier : l'arrêter avant.
- L'installeur pose `wouzz.exe` dans `%LOCALAPPDATA%\Wouzz`, à côté de `models` (ne jamais effacer ce dossier).
- La version release n'écrit aucun journal : diagnostiquer en mode dev.
- Whisper ne date ses segments que sur une grille de 1 à 2 s : le début des répliques vient du DTW (`DtwModelPreset::Small`), à changer si le modèle change.
- Tests : jsdom 31 écrit `0px` et non `0`, et Testing Library ne nettoie pas seule : ajouter `afterEach(cleanup)` dans les tests qui affichent un composant.
- Un texte parasite à l'écran (`error && (`) a passé tous les tests : regarder chaque nouvel écran dans un navigateur, avec un faux cœur Tauri, avant de rendre la main.
- Une tâche qui change une fonction publique du cœur lance aussi les tests d'intégration (`src-tauri/tests/`) : `cargo test --lib` seul a laissé passer 5 tests cassés en US-038.
- whisper échoue avec « Could not create named generator Visual Studio 18 2026 » : le CMake de Strawberry Perl passe avant ; mettre `CMAKE=C:/Program Files/CMake/bin/cmake.exe`.
- Dans un worktree, whisper échoue avec `FTK1011` (chemin de plus de 260 caractères) : compiler avec `CARGO_TARGET_DIR` vers un dossier court (`E:/tmp/<nom>`), à supprimer ensuite.
- D'autres projets compilent sur le même disque (nexora…) : vérifier les `cargo.exe` en cours avant une suite complète, sinon délai dépassé et verrou bloqué.

## Décisions techniques

- 2026-12-06 : Rust + Tauri 2, fenêtres de contrôle en React + shadcn/ui + Tailwind – langage maîtrisé, identité CSS reprise telle quelle ; écartés : Rust + Slint (bug de fond transparent sous Windows 11, thème à retraduire), C# .NET 10 + WPF (langage non maîtrisé, exemple de capture sur SharpDX abandonné).
- 2026-12-06 : calque d'effets en fenêtre Win32 + Direct2D, hors WebView – fluidité à 60 i/s et clic-à-travers fiable (bug Tauri #15947 sur la bascule des événements curseur).
- 2026-12-06 : fenêtres de contrôle exclues de la capture par `set_content_protected` (= `WDA_EXCLUDEFROMCAPTURE`, Windows 10 2004+) ; le calque n'est jamais protégé.
- 2026-12-09 : début des sous-titres calé par le DTW de whisper-rs (0,1 à 0,6 s de la parole, temps de calcul inchangé) ; écartés : horodatage par jeton ou par mot seul (restent sur la grille des segments), décalage fixe.
- 2026-12-11 : lecture du prompteur reprise du projet « prompter » ; deux écarts voulus : en Fondu le texte saute au paragraphe en cours, en mode Ligne les calques restent fixes.
- 2026-12-22 : export par `ffmpeg` GPL avec `libx264`, programme séparé repris du PC s'il convient, sinon téléchargé une fois après accord – meilleur rapport qualité/poids, installeur léger ; écarté : version LGPL (encodage par la carte graphique, fichiers plus lourds). (US-039)
