# Design – Wouzz

> Produit par `/pulse:ui identite` (dans `/pulse:nouveau`) le 2026-12-06 à partir de `docs/prd.md`, `docs/brief.md`.
> Planche retenue : `docs/design/identite/retenue/` ; ses valeurs : `docs/design/identite/retenue/brandkit.json` (couleurs en OKLCH), la source que rechargent les maquettes et le thème du code.
> Ce document dit **à quoi ressemble** l'outil et **pourquoi**. Les specs, le plan et le code s'y conforment.

## 1. Registre

Outil (utiliser) pour toutes les fenêtres de contrôle. Les effets à l'écran (anneau, clics, touches, projecteur, zoom, annotations, bulle caméra) forment une couche à part : ils se posent sur n'importe quelle application et doivent rester lisibles sur fond clair comme sombre.

## 2. Pour qui et dans quelle scène

**Scène d'usage** : le créateur règle Wouzz sur son PC Windows 11, juste avant d'enregistrer un tutoriel, concentré, souvent sur grand écran et en intérieur.

Ce que la scène implique : fenêtres sombres (décidé), densité compacte, cibles de 44 px de haut, contrôles discrets qui ne détournent pas l'attention du contenu montré.

## 3. Personnalité

- **Trois mots** : sobre · précis · discret
- **Ne doit pas évoquer** : un jouet coloré, un logiciel de streaming chargé, une page marketing.

## 4. Références et anti-références

| Référence | Ce qu'on en retient |
|---|---|
| Mouzz (mouzz.dev) | Fond presque noir, accent lumineux rare, effets qui guident l'œil |
| Loom | Barre d'enregistrement simple, bulle caméra, enregistrer en un clic |
| pulseia.ch | Le violet électrique `oklch(0.65 0.22 310)` et le fond presque noir légèrement violacé |

| À ne pas imiter | Pourquoi |
|---|---|
| Le rose-magenta de Mouzz | Écarté par vous au profit du violet |
| OBS et ses plugins | Interface chargée, réglages partout : l'inverse de « prêt en un clic » |

## 5. Principes

1. **L'outil s'efface, l'effet guide** : les fenêtres de contrôle sont neutres et compactes ; seuls les effets et l'état d'enregistrement portent la couleur.
2. **Le violet signale ce qui est actif** : REC, voyant d'enregistrement, onglet en cours, effet activé, focus. Jamais en grande surface.
3. **Les chiffres et les touches en chasse fixe** : chrono, raccourcis et valeurs en IBM Plex Mono, pour se lire d'un coup d'œil.

## 6. Couleur

**Stratégie** : Sobre avec une touche

**Valeurs** : `docs/design/identite/retenue/brandkit.json`, la source ; `pulse-aidd brandkit css` les donne en CSS.

**Nuances** (OKLCH ; l'hexadécimal pour information) :

| Nuance | OKLCH | Hexadécimal |
|---|---|---|
| `--graphite-50` | oklch(0.97 0.004 286) | #f5f5f8 |
| `--graphite-100` | oklch(0.93 0.005 286) | #e7e7eb |
| `--graphite-300` | oklch(0.72 0.02 296) | #a5a2b0 |
| `--graphite-500` | oklch(0.58 0.008 286) | #7a7a7f |
| `--graphite-700` | oklch(0.31 0.008 286) | #303034 |
| `--graphite-800` | oklch(0.22 0.006 286) | #1a1a1d |
| `--graphite-900` | oklch(0.18 0.006 286) | #111114 |
| `--graphite-950` | oklch(0.141 0.005 285.8) | #09090b |
| `--violet-100` | oklch(0.94 0.03 308) | #f1e6fb |
| `--violet-300` | oklch(0.82 0.1 308) | #d6b3f6 |
| `--violet-400` | oklch(0.74 0.17 309) | #ca89fb |
| `--violet-500` | oklch(0.65 0.22 310) | #b85df1 |
| `--violet-700` | oklch(0.5 0.2 308) | #8334b8 |
| `--violet-900` | oklch(0.24 0.08 306) | #29123d |
| `--vert-100` | oklch(0.95 0.04 150) | #dcf7e1 |
| `--vert-300` | oklch(0.82 0.13 150) | #83dc97 |
| `--vert-500` | oklch(0.66 0.15 150) | #3eab5e |
| `--vert-700` | oklch(0.48 0.11 150) | #246e3a |
| `--vert-900` | oklch(0.28 0.05 150) | #15301b |
| `--ambre-100` | oklch(0.96 0.035 80) | #fef0d8 |
| `--ambre-300` | oklch(0.86 0.13 80) | #fec766 |
| `--ambre-500` | oklch(0.76 0.15 75) | #e8a127 |
| `--ambre-700` | oklch(0.52 0.1 70) | #8d5d1c |
| `--ambre-900` | oklch(0.3 0.05 70) | #3e290f |
| `--rouge-100` | oklch(0.95 0.018 25) | #fbeae8 |
| `--rouge-300` | oklch(0.78 0.12 25) | #fb9890 |
| `--rouge-500` | oklch(0.64 0.19 25) | #e9504d |
| `--rouge-700` | oklch(0.48 0.16 25) | #a5292b |
| `--rouge-900` | oklch(0.3 0.08 25) | #4f1a18 |

**Rôles** (chaque rôle cite une nuance) :

| Rôle | Valeur | Contraste mesuré | Usage |
|---|---|---|---|
| `--fond` | `var(--graphite-950)` | — | Fond de la page |
| `--surface` | `var(--graphite-900)` | — | Cartes, champs, zones posées sur le fond |
| `--filet` | `var(--graphite-700)` | 1,50:1 sur fond | Séparations décoratives |
| `--contour` | `var(--graphite-500)` | 4,63:1 sur fond ; 4,38:1 sur surface | Contour des champs et des boutons secondaires |
| `--texte` | `var(--graphite-50)` | 18,22:1 sur fond ; 17,24:1 sur surface ; 15,44:1 sur accent-doux ; 13,12:1 sur succes-fond ; 12,60:1 sur alerte-fond ; 12,91:1 sur erreur-fond | Texte courant et titres |
| `--texte-secondaire` | `var(--graphite-300)` | 7,97:1 sur fond ; 7,54:1 sur surface | Aides, dates, détails |
| `--accent` | `var(--violet-500)` | — | Bouton REC, voyant d'enregistrement, onglet de réglages en cours, filet de l'effet actif, focus clavier ; jamais en grande surface |
| `--accent-survol` | `var(--violet-400)` | — | Bouton principal au survol |
| `--accent-actif` | `var(--violet-300)` | — | Bouton principal pressé |
| `--accent-doux` | `var(--violet-900)` | — | Fond d'un élément choisi, survol discret |
| `--texte-sur-accent` | `var(--graphite-950)` | 5,54:1 sur accent ; 8,06:1 sur accent-survol ; 11,02:1 sur accent-actif | Texte posé sur l'accent |
| `--lien` | `var(--violet-500)` | 5,54:1 sur fond ; 4,69:1 sur accent-doux | Liens dans le texte |
| `--focus` | `var(--violet-300)` | 11,02:1 sur fond ; 10,42:1 sur surface | Contour du focus clavier |
| `--succes` | `var(--vert-300)` | 11,95:1 sur fond ; 8,61:1 sur succes-fond | Texte et icône de succès |
| `--succes-fond` | `var(--vert-900)` | — | Fond d'un message de succès |
| `--alerte` | `var(--ambre-300)` | 8,88:1 sur alerte-fond | Texte et icône d'alerte |
| `--alerte-fond` | `var(--ambre-900)` | — | Fond d'un message d'alerte |
| `--erreur` | `var(--rouge-300)` | 9,46:1 sur fond ; 8,95:1 sur surface ; 6,70:1 sur erreur-fond | Texte et icône d'erreur, action destructive |
| `--erreur-fond` | `var(--rouge-900)` | — | Fond d'un message d'erreur |
| `--desactive-fond` | `var(--graphite-800)` | — | Fond d'un bouton ou d'un champ désactivé |
| `--desactive-texte` | `var(--graphite-500)` | 4,03:1 sur desactive-fond | Texte désactivé |
| `--surface-relevee` | `var(--graphite-800)` | — |  |

## 7. Typographie

| Niveau | Police | Taille | Graisse | Interligne | Approche |
|---|---|---|---|---|---|
| Titre de page (`--typo-titre-1-*`) | IBM Plex Sans | 2.074 rem (33.2 px) | 600 | 1.15 | -0.02 em |
| Titre de section (`--typo-titre-2-*`) | IBM Plex Sans | 1.728 rem (27.6 px) | 600 | 1.2 | -0.015 em |
| Sous-titre (`--typo-titre-3-*`) | IBM Plex Sans | 1.44 rem (23 px) | 600 | 1.25 | -0.01 em |
| Petit titre (`--typo-titre-4-*`) | IBM Plex Sans | 1.2 rem (19.2 px) | 600 | 1.3 | 0 em |
| Texte courant (`--typo-texte-*`) | IBM Plex Sans | 1 rem (16 px) | 400 | 1.5 | 0 em |
| Petit texte (`--typo-petit-*`) | IBM Plex Sans | 0.875 rem (14 px) | 400 | 1.45 | 0 em |

Rapport de l'échelle : 1,2. Polices de secours : titre → "Segoe UI", system-ui, sans-serif ; texte → "Segoe UI", system-ui, sans-serif ; mono → Consolas, "Cascadia Mono", monospace. Longueur de ligne : 65 à 75 caractères.

## 8. Espacement, arrondis, ombres

- **Échelle d'espacement** : `--e-1` 4 px, `--e-2` 8 px, `--e-3` 12 px, `--e-4` 16 px, `--e-5` 20 px, `--e-6` 24 px, `--e-7` 32 px, `--e-8` 48 px
- **Arrondis** : `--rayon-controle` 4 px, `--rayon-carte` 6 px, `--rayon-pilule` arrondi complet ; boutons : `--rayon-controle`
- **Cibles** : boutons et champs de 44 px de haut ; contour des champs : 1 px ; texte des boutons en graisse 500
- **Ombres / élévation** : `--ombre-legere` 0 1px 0 oklch(0.1 0.005 286 / 0.6) ; `--ombre-flottante` 0 12px 32px oklch(0.08 0.005 286 / 0.7), 0 0 0 1px oklch(0.31 0.008 286)
- **Mouvement** : `--duree-rapide` 120 ms, `--duree-moyenne` 200 ms, `--duree-lente` 400 ms ; entrée `--courbe-entree` cubic-bezier(0.25, 1, 0.5, 1), sortie `--courbe-sortie` cubic-bezier(0.5, 0, 0.75, 0) ; `--decalage` 40 ms entre deux apparitions

## 9. Composants et états

| Composant | États prévus | Particularités |
|---|---|---|
| Bouton principal | normal, survol, focus visible, actif, désactivé, chargement | Violet ; « Démarrer l'enregistrement » est l'action principale de chaque écran qui la porte |
| Bouton REC (barre flottante) | prêt, compte à rebours, enregistrement (voyant violet qui pulse lentement), pause, arrêt | Chrono en IBM Plex Mono ; la barre n'apparaît jamais dans la vidéo |
| Champ de saisie | normal, focus visible, erreur, désactivé | Contour `--contour` 1 px ; champ de raccourci affiche les touches en chasse fixe |
| Interrupteur d'effet | activé (filet violet), désactivé, focus visible | Un par effet dans les réglages et le menu de l'icône |
| Liste (préréglages) | chargement, vide, erreur | « Tutoriel » toujours présent |
| Navigation (onglets de réglages) | normal, survol, en cours (filet violet), focus visible | Curseur · Clics · Touches · Zoom · Enregistrement · Sous-titres · Caméra · Raccourcis · Préréglages |
| Message (succès, alerte, erreur) | succès (vert), alerte (ambre), erreur (rouge) | Toujours doublé d'une icône et d'un mot ; le rouge n'est jamais REC |
| Effets à l'écran | anneau, onde de clic, bandeau des touches | Violet bordé d'un liseré sombre, lisible sur fond clair (3,3:1) et sombre (5,5:1) |

## 10. Mouvement

Valeurs : la ligne « Mouvement » de la section 8 (`--duree-*`, `--courbe-*`, `--decalage`). Règles : `regles-ui.md` § 6.

- **Séquence d'ouverture** : aucune.
- **Défilement** : aucun.
- **Micro-interactions** : bouton (fond plus clair au survol, échelle 0,98 à la pression) ; onglet (filet violet qui glisse vers l'onglet choisi) ; interrupteur (bascule 120 ms) ; champ (contour violet au focus). Les effets à l'écran (onde de clic, bandeau des touches) s'effacent en moins d'une seconde.

## 11. À faire / à éviter

- ✅ Garder le violet pour ce qui est actif ou en cours.
- ✅ Tester chaque effet à l'écran sur un fond blanc (Excel, Word) et sur un fond sombre (VS Code).
- ✅ Suivre les conventions Windows 11 pour la zone de notification et les raccourcis.
- ❌ Du rouge pour REC (réservé aux erreurs).
- ❌ Des fenêtres de contrôle visibles dans les vidéos.
- ❌ Des grandes surfaces colorées, des dégradés décoratifs.
- Voir aussi la liste des anti-patterns de Pulse (`pulse-aidd reference ui/anti-patterns.md`).

## 12. Dans le code

- **Fichier du thème** : [src/styles/theme.css](../src/styles/theme.css) (fenêtres de contrôle React). Le calque d'effets (Rust + Direct2D) reprendra les mêmes nuances OKLCH, converties dans un module de couleurs du cœur Rust.
- **Règle** : les composants emploient ces valeurs par leur nom de rôle (fond, texte, accent…), plutôt qu'une valeur écrite en dur. Un changement d'identité se fait dans ce seul fichier.
- **Correspondance**, en trois couches : nuances en OKLCH (copiées telles quelles depuis `pulse-aidd brandkit css`) → rôles de la section 6 → variables de shadcn/ui et de Tailwind :
  - `--background` → `--fond` ; `--foreground` → `--texte` ; `--card` / `--muted` → `--surface` ; `--popover` / `--secondary` → `--surface-relevee` ;
  - `--primary` → `--accent` (violet) ; `--primary-foreground` → `--texte-sur-accent` ; `--muted-foreground` → `--texte-secondaire` ;
  - `--accent` de shadcn (survol discret) → `--accent-doux`, renommé `--accent-shadcn` pour ne pas écraser le rôle `--accent` ;
  - `--destructive` → `--erreur` ; `--border` → `--filet` ; `--input` → `--contour` ; `--ring` → `--focus` ;
  - classes Tailwind en plus : `text-succes`, `bg-succes-fond`, `text-alerte`, `bg-alerte-fond`, `text-erreur`, `bg-erreur-fond` ; `font-mono` = IBM Plex Mono.
- **Polices** : embarquées par `@fontsource` (aucun chargement réseau).

## 13. Sources

- Planche retenue : `docs/design/identite/retenue/` (hybride `d3-hybride-regie-violette` : d2 « Régie de précision » + violet de pulseia.ch)
- Décisions notées dans la mémoire : à proposer (registre outil, stratégie « sobre avec une touche »)
- Dernière mise à jour : 2026-12-06
