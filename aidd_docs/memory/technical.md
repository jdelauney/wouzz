# Mémoire technique

La pile et ses règles générales sont dans la section « Stack technique » de `CLAUDE.md` et dans `docs/technical.md` ; les raisons des choix, dans « Décisions techniques » ci-dessous. Ce fichier garde seulement ce qui est **propre à ce projet** et invisible à la seule lecture du code.

## Conventions propres au projet

<!-- Une ligne par convention qui s'ajoute à la pile (ex. « Les dates sont stockées en ISO, affichées au format local »). Une convention vérifiable porte son contrôle en fin de ligne (« — Contrôle : … »). Supprimer ce commentaire à la première entrée. -->

## Sécurité propre au projet

<!-- Ex. « Seuls les membres du comité voient les adhésions : règle d'accès vérifiée côté serveur ». Supprimer ce commentaire à la première entrée. -->

## Pièges et leçons

- `npx shadcn add` échoue avec `EALLOWSCRIPTS` (réglage `allow-scripts` du `~/.npmrc` personnel) : installer d'abord la dépendance avec `npm install --save-exact`, puis relancer `shadcn add`.
- Biome formate aussi le Markdown : il en est exclu (`biome.json`), pour ne pas réécrire `CLAUDE.md` et les documents Pulse.

## Décisions techniques

- 2026-12-06 : Rust + Tauri 2, fenêtres de contrôle en React + shadcn/ui + Tailwind – langage maîtrisé, identité CSS reprise telle quelle ; écartés : Rust + Slint (bug de fond transparent sous Windows 11, thème à retraduire), C# .NET 10 + WPF (langage non maîtrisé, exemple de capture sur SharpDX abandonné).
- 2026-12-06 : calque d'effets en fenêtre Win32 + Direct2D, hors WebView – fluidité à 60 i/s et clic-à-travers fiable (bug Tauri #15947 sur la bascule des événements curseur).
- 2026-12-06 : fenêtres de contrôle exclues de la capture par `set_content_protected` (= `WDA_EXCLUDEFROMCAPTURE`, Windows 10 2004+) ; le calque n'est jamais protégé.
