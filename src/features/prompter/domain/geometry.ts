import type { PrompterAppearance } from "@/shared/lib/prompter-preferences-api";

/** Hauteur d'une ligne de texte, en px. */
export function lineHeightPx(appearance: PrompterAppearance): number {
  return appearance.fontSize * appearance.lineHeight;
}

/**
 * `maxLines` compte les lignes d'UN CÔTÉ de la ligne de lecture : autant
 * au-dessus qu'en dessous. La fenêtre fait donc le double.
 *
 * Arrondi : 17 × 1,35 × 5 vaut 114.75000000000001 en virgule flottante, et
 * cette valeur partirait telle quelle dans le DOM.
 */
export function viewportHeight(appearance: PrompterAppearance): number {
  return Math.round(lineHeightPx(appearance) * appearance.maxLines * 2);
}

/**
 * Hauteur réellement utilisée : celle que les réglages demandent, ramenée à la place disponible
 * (mesurée dans la fenêtre). Sans cela, une petite fenêtre coupait le bas de la zone et la ligne de
 * repère sortait de l'écran. `available` à 0 (pas encore mesurée) : la hauteur demandée.
 */
export function effectiveHeight(requested: number, available: number): number {
  return available > 0 ? Math.min(requested, available) : requested;
}

/** Position de la ligne de lecture, en px depuis le haut de la zone de lecture (hauteur `height`). */
export function cueOffset(
  appearance: PrompterAppearance,
  height: number,
): number {
  const pct = Math.max(0, Math.min(100, appearance.cueLine.position));
  return Math.round((height * pct) / 100);
}

/**
 * Où doit se poser le HAUT de la ligne en cours : juste au-dessus de la ligne
 * de lecture, pas dessus. On lit la ligne posée sur le repère, comme un doigt
 * sous le texte.
 *
 * Borné à zéro : un repère très haut donnerait une ancre négative, et le
 * contenu partirait alors vers le bas dès le premier mot.
 */
export function readingAnchor(
  appearance: PrompterAppearance,
  height: number,
): number {
  return Math.max(0, cueOffset(appearance, height) - lineHeightPx(appearance));
}

/**
 * Blanc à insérer AVANT le premier bloc, pour que le premier mot puisse se
 * poser sur la ligne de lecture. Sans lui, le document commence collé en haut
 * de la fenêtre et la ligne de lecture ne rencontre le texte qu'après quelques
 * lignes — c'est le décalage qui faisait que les calques du mode ligne ne
 * correspondaient à rien au démarrage.
 */
export function leadSpace(
  appearance: PrompterAppearance,
  height: number,
): number {
  return readingAnchor(appearance, height);
}

/**
 * Blanc à insérer APRÈS le dernier bloc, pour que la dernière ligne puisse
 * elle aussi atteindre la ligne de lecture au lieu de s'arrêter en bas.
 */
export function tailSpace(
  appearance: PrompterAppearance,
  height: number,
): number {
  return Math.max(
    0,
    height - readingAnchor(appearance, height) - lineHeightPx(appearance),
  );
}

/**
 * Estompage haut et bas par masque, et non par calque noir : un calque noir
 * casserait sur fond clair et sur une fenêtre transparente.
 *
 * Les pourcentages portent sur la HAUTEUR DE LA FENÊTRE. Le masque doit donc
 * être posé sur un élément de cette hauteur, jamais sur le contenu qui défile :
 * appliqué au contenu, « 25 % en haut » estompe le premier quart du script
 * entier — toute la surface visible — et « 25 % en bas » se retrouve à la fin
 * du document, où l'on n'arrive jamais.
 */
export function maskImage(mask: { top: number; bottom: number }): string {
  const haut = Math.max(0, Math.min(100, mask.top));
  // Le schéma valide `top` et `bottom` indépendamment, donc leur somme peut
  // dépasser 100. Les deux bornes noires se croiseraient alors — un arrêt
  // décroissant que le navigateur remonte en silence, raccourcissant le fondu
  // du bas sans le dire. On borne plutôt que de laisser corriger à notre insu.
  const bas = Math.max(0, Math.min(100 - haut, mask.bottom));

  if (haut === 0 && bas === 0) return "none";

  return (
    "linear-gradient(to bottom, " +
    `transparent 0%, black ${haut}%, ` +
    `black ${100 - bas}%, transparent 100%)`
  );
}

export type TranslateOptions = {
  /** Décalage mesuré du token courant, relatif au conteneur de contenu. */
  currentOffset: number;
  /** Décalage du token suivant, égal au courant s'il n'y en a pas. */
  nextOffset: number;
  /** Part du token courant déjà parcourue, entre 0 et 1. */
  fraction: number;
  /** Où poser le haut du token courant, en px depuis le haut de la fenêtre. */
  anchor: number;
};

/**
 * Translation à appliquer au contenu pour amener la ligne en cours sur l'ancre.
 * Négative : le contenu remonte.
 */
export function translateFor({
  currentOffset,
  nextOffset,
  fraction,
  anchor,
}: TranslateOptions): number {
  const target = currentOffset + (nextOffset - currentOffset) * fraction;
  // Garde-fou : avec l'amorce, le premier token est déjà sur l'ancre et cette
  // borne ne mord pas. Elle protège du cas où le contenu serait rendu sans
  // amorce — le texte descendrait alors sous le bas de la fenêtre.
  // `anchor - target` et non `-(target - anchor)` : sur un token déjà posé sur
  // l'ancre, la seconde forme rend -0, qui part tel quel dans le DOM.
  return Math.min(0, anchor - target);
}

export type FadeTranslateOptions = {
  /** Décalage du premier mot du bloc courant, relatif au conteneur de contenu. */
  blockOffset: number;
  /** Décalage du mot courant. */
  wordOffset: number;
  /** Où poser le haut de la ligne en cours, en px depuis le haut de la zone (voir `readingAnchor`). */
  anchor: number;
  /** Hauteur effective de la zone de lecture. */
  height: number;
  /** Hauteur d'une ligne de texte. */
  lineHeight: number;
  /** Estompage du bas, en % de la hauteur. */
  maskBottom: number;
  /** Granularité ligne : le bandeau doit rester sur la ligne lue, la page n'est qu'une ligne. */
  isLines: boolean;
};

/**
 * Translation du contenu en mouvement fondu : le contenu ne glisse pas, il saute. Le premier mot du bloc
 * courant se pose sur l'ancre et le bloc reste immobile tant que sa ligne courante est visible au-dessus
 * de l'estompage du bas. Un bloc plus haut que la place avance par pages de lignes entières.
 */
export function fadeTranslate({
  blockOffset,
  wordOffset,
  anchor,
  height,
  lineHeight,
  maskBottom,
  isLines,
}: FadeTranslateOptions): number {
  const bottom = Math.max(0, Math.min(100, maskBottom));
  const room = height * (1 - bottom / 100) - anchor - lineHeight;
  const page = isLines
    ? lineHeight
    : Math.max(1, Math.floor(room / lineHeight) + 1) * lineHeight;
  const jump = Math.floor((wordOffset - blockOffset + 0.5) / page) * page;
  // `anchor - …` et non `-(… - anchor)` : évite -0, comme `translateFor`.
  return Math.min(0, anchor - (blockOffset + jump));
}

/**
 * La famille de police pour le CSS : le nom choisi entre guillemets (« Source Serif 4 » n'est pas un
 * identifiant valide : il contient un chiffre en début de mot), puis le repli de l'interface de Wouzz.
 * Un réglage qui contient déjà une virgule ou un guillemet est gardé tel quel, le repli s'ajoute.
 */
export const FONT_FALLBACK = '"IBM Plex Sans", "Segoe UI", sans-serif';

export function cssFontFamily(setting: string): string {
  const name = setting.trim();
  if (name === "") return FONT_FALLBACK;
  if (/[,"']/.test(name)) return `${name}, ${FONT_FALLBACK}`;
  return `"${name}", ${FONT_FALLBACK}`;
}

/**
 * Où finissent la zone lue et le bandeau, en % de la hauteur de la zone de lecture. Le bandeau se
 * termine SUR le repère et remonte de sa hauteur. Borné : la position et la hauteur sont validées
 * séparément, leur différence peut sortir de [0, 100] (une hauteur négative est ignorée du navigateur).
 */
export function layerBounds(
  cuePosition: number,
  bandHeight: number,
): { bandTop: number; bandBottom: number } {
  const bandBottom = Math.max(0, Math.min(100, cuePosition));
  const bandTop = Math.max(0, bandBottom - Math.max(0, bandHeight));
  return { bandTop, bandBottom };
}

/**
 * La couleur du fond à l'opacité demandée, sans rien superposer : `color-mix` garde l'alpha d'une
 * couleur `#rrggbbaa` (80 % d'une couleur à 50 % donne 40 %). À 100 %, la valeur d'origine inchangée.
 */
export function backgroundPaint(color: string, opacity: number): string {
  if (opacity >= 1) return color;
  const percent = Math.round(Math.max(0, opacity) * 100);
  return `color-mix(in srgb, ${color} ${percent}%, transparent)`;
}

/**
 * Mode ligne, fond partiellement transparent : les calques « lu » et « à venir » sont atténués par
 * l'opacité du fond (ils recouvrent aussi le fond), donc la différence lu / à venir doit se retrouver
 * sur le texte. Masque vertical à arrêts nets : alpha `1 - opacité(calque) × (1 - fond)` dans la zone
 * lue et dans la zone à venir, 1 dans le bandeau. À fond plein : aucun masque, rendu inchangé.
 */
export function textLayerMask(
  layers: { readOpacity: number; aheadOpacity: number },
  cuePosition: number,
  bandHeight: number,
  backgroundOpacity: number,
): string {
  if (backgroundOpacity >= 1) return "none";
  const missing = 1 - Math.max(0, backgroundOpacity);
  const read = 1 - layers.readOpacity * missing;
  const ahead = 1 - layers.aheadOpacity * missing;
  const { bandTop, bandBottom } = layerBounds(cuePosition, bandHeight);
  const stop = (alpha: number, from: number, to: number) =>
    `rgba(0, 0, 0, ${alpha}) ${from}%, rgba(0, 0, 0, ${alpha}) ${to}%`;
  return `linear-gradient(to bottom, ${stop(read, 0, bandTop)}, ${stop(1, bandTop, bandBottom)}, ${stop(ahead, bandBottom, 100)})`;
}
