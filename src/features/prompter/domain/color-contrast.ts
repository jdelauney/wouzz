export type Rgb = { r: number; g: number; b: number };

const HEX = /^#?([0-9a-f]{3,8})$/i;
const RGB_FN = /^rgba?\(\s*(\d+)[\s,]+(\d+)[\s,]+(\d+)/i;

export function parseColor(input: string): Rgb | null {
  const value = input.trim();
  if (value.length === 0) return null;

  const fn = value.match(RGB_FN);
  if (fn) return { r: Number(fn[1]), g: Number(fn[2]), b: Number(fn[3]) };

  const hex = value.match(HEX);
  if (!hex) return null;

  let digits = hex[1];
  if (digits.length === 3 || digits.length === 4) {
    digits = digits
      .slice(0, 3)
      .split("")
      .map((c) => c + c)
      .join("");
  }
  if (digits.length !== 6 && digits.length !== 8) return null;

  return {
    r: parseInt(digits.slice(0, 2), 16),
    g: parseInt(digits.slice(2, 4), 16),
    b: parseInt(digits.slice(4, 6), 16),
  };
}

/** Linéarisation d'un canal sRGB, formule WCAG 2.1. */
function linearize(channel: number): number {
  const c = channel / 255;
  return c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
}

export function relativeLuminance(input: string): number | null {
  const rgb = parseColor(input);
  if (!rgb) return null;
  return (
    0.2126 * linearize(rgb.r) +
    0.7152 * linearize(rgb.g) +
    0.0722 * linearize(rgb.b)
  );
}

/**
 * Point où le contraste avec le noir et avec le blanc s'égalisent selon WCAG.
 * Au-dessus, un texte sombre passe mieux ; en dessous, un texte clair.
 */
const CROSSOVER = 0.179;

export function pickContrastColor(
  fill: string,
  options: { light?: string; dark?: string } = {},
): string {
  const light = options.light ?? "#ffffff";
  const dark = options.dark ?? "#111111";

  const luminance = relativeLuminance(fill);
  if (luminance === null) return light;

  return luminance > CROSSOVER ? dark : light;
}
