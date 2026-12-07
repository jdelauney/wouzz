# Mémoire technique

La pile et ses règles générales sont dans la section « Stack technique » de `CLAUDE.md` et dans `docs/technical.md` ; les raisons des choix, dans « Décisions techniques » ci-dessous. Ce fichier garde seulement ce qui est **propre à ce projet** et invisible à la seule lecture du code.

## Conventions propres au projet

- Disque SATA lent : jamais deux cargo en même temps ; `-j 3` et `-- --test-threads=3` pour test et clippy, `CARGO_BUILD_JOBS=3` pour `tauri dev`, pas de `tauri dev` pendant un `cargo test`.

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

## Décisions techniques

- 2026-12-06 : Rust + Tauri 2, fenêtres de contrôle en React + shadcn/ui + Tailwind – langage maîtrisé, identité CSS reprise telle quelle ; écartés : Rust + Slint (bug de fond transparent sous Windows 11, thème à retraduire), C# .NET 10 + WPF (langage non maîtrisé, exemple de capture sur SharpDX abandonné).
- 2026-12-06 : calque d'effets en fenêtre Win32 + Direct2D, hors WebView – fluidité à 60 i/s et clic-à-travers fiable (bug Tauri #15947 sur la bascule des événements curseur).
- 2026-12-06 : fenêtres de contrôle exclues de la capture par `set_content_protected` (= `WDA_EXCLUDEFROMCAPTURE`, Windows 10 2004+) ; le calque n'est jamais protégé.
