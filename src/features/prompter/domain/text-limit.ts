// La limite de longueur du texte du prompteur, côté saisie. Quand une frappe ou un collage dépasse la
// limite, seule la partie insérée est coupée : le texte qui suit le curseur reste intact (couper la
// fin du texte entier effacerait, à 20 000 caractères, ce que la personne n'a pas touché).
// Tout se compte en caractères Unicode comme le cœur : un emoji compte pour un.

export type ClippedText = {
  text: string;
  /** Position du curseur dans `text`, en unités de la zone de texte (UTF-16). */
  caret: number;
};

/** Le nombre de caractères Unicode du texte. */
export function countCharacters(text: string): number {
  return Array.from(text).length;
}

function commonPrefixLength(a: string[], b: string[]): number {
  let length = 0;
  while (length < a.length && length < b.length && a[length] === b[length]) {
    length += 1;
  }
  return length;
}

/**
 * Le texte après une saisie, ramené à `maxChars` : on retire de la partie insérée (entre le début du
 * changement et le curseur) ce qui dépasse, la fin du texte reste intacte.
 * `previous` : le texte avant la saisie ; `typed` : la valeur de la zone ; `caret` : son `selectionStart`.
 */
export function clipInsertion(
  previous: string,
  typed: string,
  caret: number,
  maxChars: number,
): ClippedText {
  const typedChars = Array.from(typed);
  if (typedChars.length <= maxChars) return { text: typed, caret };

  const caretChars = countCharacters(typed.slice(0, caret));
  const prefixLength = Math.min(
    commonPrefixLength(Array.from(previous), typedChars),
    caretChars,
  );
  const prefix = typedChars.slice(0, prefixLength);
  const inserted = typedChars.slice(prefixLength, caretChars);
  const suffix = typedChars.slice(caretChars);

  const room = Math.max(0, maxChars - prefix.length - suffix.length);
  const kept = [...prefix, ...inserted.slice(0, room), ...suffix];
  // Garde-fou : un texte déjà trop long avant la saisie (fichier ancien) est ramené à la limite.
  const text = kept.slice(0, maxChars).join("");
  const keptCaret = prefix.length + Math.min(inserted.length, room);
  return {
    text,
    caret: Array.from(text).slice(0, keptCaret).join("").length,
  };
}
