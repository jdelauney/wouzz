import { describe, expect, it } from "vitest";
import { parse } from "@/features/prompter/domain/markdown-parse";
import {
  cumulativeWeights,
  resolveCursor,
  sectionStartWeight,
  weightAtToken,
} from "@/features/prompter/domain/playback-cursor";

describe("cumulativeWeights", () => {
  it("commence à zéro et finit au poids total", () => {
    const doc = parse("alpha beta gamma");
    const cum = cumulativeWeights(doc);

    expect(cum).toHaveLength(doc.tokens.length + 1);
    expect(cum[0]).toBe(0);
    expect(cum[cum.length - 1]).toBeCloseTo(doc.totalWeight, 5);
  });

  it("est croissant au sens large", () => {
    const doc = parse("<!-- note -->\n\nalpha beta");
    const cum = cumulativeWeights(doc);

    for (let i = 1; i < cum.length; i += 1) {
      expect(cum[i]).toBeGreaterThanOrEqual(cum[i - 1]);
    }
  });
});

describe("resolveCursor", () => {
  it("pointe le premier token à progression nulle", () => {
    const doc = parse("alpha beta gamma");
    const cum = cumulativeWeights(doc);

    expect(resolveCursor(doc, cum, 0)).toEqual({ tokenIndex: 0, fraction: 0 });
  });

  it("donne la fraction parcourue à l'intérieur du token courant", () => {
    const doc = parse("alpha beta gamma");
    const cum = cumulativeWeights(doc);
    const milieu = cum[0] + weightAtToken(cum, 0) / 2;

    const cursor = resolveCursor(doc, cum, milieu);
    expect(cursor.tokenIndex).toBe(0);
    expect(cursor.fraction).toBeCloseTo(0.5, 5);
  });

  it("passe au token suivant à la frontière exacte", () => {
    const doc = parse("alpha beta gamma");
    const cum = cumulativeWeights(doc);

    expect(resolveCursor(doc, cum, cum[1]).tokenIndex).toBe(1);
  });

  it("ne s'arrête jamais sur un token non prononcé", () => {
    const doc = parse("alpha\n\n<!-- une note -->\n\nbeta");
    const cum = cumulativeWeights(doc);

    for (let i = 0; i <= 40; i += 1) {
      const p = (doc.totalWeight * i) / 40;
      const { tokenIndex } = resolveCursor(doc, cum, p);
      expect(doc.tokens[tokenIndex].spoken).toBe(true);
    }
  });

  it("borne la progression à la fin du document", () => {
    const doc = parse("alpha beta");
    const cum = cumulativeWeights(doc);

    const cursor = resolveCursor(doc, cum, doc.totalWeight + 999);
    expect(cursor.tokenIndex).toBe(doc.tokens.length - 1);
    expect(cursor.fraction).toBeCloseTo(1, 5);
  });

  it("recule sur le dernier mot prononcé si le document finit par un commentaire", () => {
    const doc = parse("alpha beta\n\n<!-- note de fin -->");
    const cum = cumulativeWeights(doc);

    const cursor = resolveCursor(doc, cum, doc.totalWeight);

    expect(doc.tokens[cursor.tokenIndex].spoken).toBe(true);
    expect(doc.tokens[cursor.tokenIndex].text).toBe("beta");
    expect(cursor.fraction).toBeCloseTo(1, 5);
  });

  it("borne une progression négative au début", () => {
    const doc = parse("alpha beta");
    const cum = cumulativeWeights(doc);

    expect(resolveCursor(doc, cum, -50)).toEqual({
      tokenIndex: 0,
      fraction: 0,
    });
  });

  it("survit à un document vide", () => {
    const doc = parse("");
    const cum = cumulativeWeights(doc);

    expect(resolveCursor(doc, cum, 0)).toEqual({ tokenIndex: 0, fraction: 0 });
  });
});

describe("sectionStartWeight", () => {
  it("donne le poids cumulé au début d'une section", () => {
    const doc = parse("# Un\n\nalpha beta\n\n# Deux\n\ngamma");
    const cum = cumulativeWeights(doc);
    const deuxieme = doc.sections[1];

    expect(sectionStartWeight(doc, cum, deuxieme.id)).toBeCloseTo(
      cum[deuxieme.tokenRange[0]],
      5,
    );
  });

  it("renvoie zéro pour une section inconnue", () => {
    const doc = parse("alpha");
    const cum = cumulativeWeights(doc);

    expect(sectionStartWeight(doc, cum, "inexistante")).toBe(0);
  });
});
