import { describe, expect, it } from "vitest";
import { parse } from "@/features/prompter/domain/markdown-parse";

describe("parse — marks", () => {
  it("marque le gras", () => {
    const doc = parse("un **deux trois** quatre");

    expect(doc.tokens.map((t) => t.marks.bold)).toEqual([
      undefined,
      true,
      true,
      undefined,
    ]);
  });

  it("marque l'italique", () => {
    const doc = parse("un *deux* trois");

    expect(doc.tokens[1].marks.italic).toBe(true);
    expect(doc.tokens[0].marks.italic).toBeUndefined();
  });

  it("cumule gras et italique", () => {
    const doc = parse("un ***deux*** trois");

    expect(doc.tokens[1].marks).toEqual({ bold: true, italic: true });
  });

  it("marque le souligné via la balise HTML inline", () => {
    const doc = parse("un <u>deux trois</u> quatre");

    expect(doc.tokens.map((t) => t.text)).toEqual([
      "un",
      "deux",
      "trois",
      "quatre",
    ]);
    expect(doc.tokens[1].marks.underline).toBe(true);
    expect(doc.tokens[2].marks.underline).toBe(true);
    expect(doc.tokens[3].marks.underline).toBeUndefined();
  });

  it("aplatit un lien à son seul texte", () => {
    const doc = parse("voir [la documentation](https://exemple.fr) ici");

    expect(doc.tokens.map((t) => t.text)).toEqual([
      "voir",
      "la",
      "documentation",
      "ici",
    ]);
  });

  it("aplatit une inline de code, qui est prononcée", () => {
    const doc = parse("j'appelle `useState` puis `useEffect`");

    expect(doc.tokens.map((t) => t.text)).toEqual([
      "j'appelle",
      "useState",
      "puis",
      "useEffect",
    ]);
  });
});
