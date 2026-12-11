import { describe, expect, it } from "vitest";
import { parse } from "@/features/prompter/domain/markdown-parse";

describe("parse — contenus exclus", () => {
  it("affiche un commentaire HTML mais ne le prononce pas", () => {
    const doc = parse("<!-- respirer ici -->\n\nBonjour");

    const comment = doc.tokens.filter((t) => !t.spoken);
    expect(comment.map((t) => t.text)).toEqual(["respirer", "ici"]);
    expect(comment.every((t) => t.weight === 0)).toBe(true);
  });

  // Comparaison de deux documents plutôt qu'un nombre absolu : la Tâche 5
  // introduira les poids de ponctuation et « Bonjour » cessera de peser 1.
  // Ce qui doit rester vrai, c'est que le commentaire n'ajoute rien.
  it("exclut le commentaire du poids total", () => {
    const avec = parse("<!-- une note de mise en scène -->\n\nBonjour");
    const sans = parse("Bonjour");

    expect(avec.totalWeight).toBeCloseTo(sans.totalWeight, 5);
  });

  it("range le commentaire dans un bloc dédié", () => {
    const doc = parse("<!-- une note -->\n\nBonjour");

    expect(doc.blocks[0].kind).toBe("comment");
    expect(doc.blocks[1].kind).toBe("paragraph");
  });

  it("ignore complètement un bloc de code", () => {
    const doc = parse("Avant\n\n```js\nconst x = 1;\n```\n\nAprès");

    expect(doc.tokens.map((t) => t.text)).toEqual(["Avant", "Après"]);
    expect(doc.blocks).toHaveLength(2);
  });

  it("ignore complètement un tableau", () => {
    const doc = parse("Avant\n\n| a | b |\n|---|---|\n| 1 | 2 |\n\nAprès");

    expect(doc.tokens.map((t) => t.text)).toEqual(["Avant", "Après"]);
  });

  it("ignore une image tout en gardant le texte qui l'entoure", () => {
    const doc = parse("voir ![légende](img.png) ici");

    expect(doc.tokens.map((t) => t.text)).toEqual(["voir", "ici"]);
  });
});
