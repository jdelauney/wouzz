import type { TextProblemReason } from "@/shared/lib/captions-api";

// Les limites d'un texte de sous-titres, répétées ici pour le confort (message tout de suite) : le
// cœur les revérifie à l'enregistrement et fait foi (`caption_cues.rs`, `caption_edit.rs`).
export const MAX_LINES = 2;
export const MAX_LINE_CHARS = 42;

const CONTROL_CHARACTER = /[\p{Cc}]/u;
const LINE_BREAK = /[\n\r]/;

/**
 * Pourquoi ce texte ne peut pas être enregistré, ou `null` s'il convient. Un texte vide convient : la
 * phrase sera retirée à l'enregistrement.
 */
export function checkCaptionText(text: string): TextProblemReason | null {
  if (hasForbiddenControlCharacter(text)) return "control-character";
  const lines = text
    .split(LINE_BREAK)
    .map((line) => line.trim())
    .filter((line) => line !== "");
  if (lines.length > MAX_LINES) return "too-many-lines";
  if (lines.some((line) => [...line].length > MAX_LINE_CHARS)) {
    return "line-too-long";
  }
  return null;
}

// Les retours à la ligne sont des caractères de contrôle permis : ils séparent les lignes.
function hasForbiddenControlCharacter(text: string): boolean {
  return [...text].some(
    (letter) =>
      CONTROL_CHARACTER.test(letter) && letter !== "\n" && letter !== "\r",
  );
}

const PROBLEM_MESSAGES: Record<TextProblemReason, string> = {
  "too-many-lines": `Deux lignes au plus : raccourcissez ce texte.`,
  "line-too-long": `Une ligne ne dépasse pas ${MAX_LINE_CHARS} caractères : passez à la ligne ou raccourcissez.`,
  "control-character":
    "Ce texte contient un caractère que les sous-titres ne peuvent pas afficher.",
};

/** Le message pour le créateur : ce qui ne va pas, et quoi faire. */
export function captionProblemMessage(reason: TextProblemReason): string {
  return PROBLEM_MESSAGES[reason];
}
