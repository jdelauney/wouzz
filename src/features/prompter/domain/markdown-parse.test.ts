import { describe, expect, it } from "vitest";
import { parse } from "@/features/prompter/domain/markdown-parse";

describe("parse — paragraphes", () => {
  it("découpe un paragraphe en tokens de mots", () => {
    const doc = parse("Bonjour tout le monde");

    expect(doc.tokens.map((t) => t.text)).toEqual([
      "Bonjour",
      "tout",
      "le",
      "monde",
    ]);
  });

  it("crée un bloc paragraphe qui couvre ses tokens", () => {
    const doc = parse("Bonjour tout le monde");

    expect(doc.blocks).toHaveLength(1);
    expect(doc.blocks[0].kind).toBe("paragraph");
    expect(doc.blocks[0].tokenRange).toEqual([0, 4]);
  });

  it("sépare deux paragraphes en deux blocs", () => {
    const doc = parse("Premier paragraphe\n\nSecond paragraphe");

    expect(doc.blocks).toHaveLength(2);
    expect(doc.blocks[0].tokenRange).toEqual([0, 2]);
    expect(doc.blocks[1].tokenRange).toEqual([2, 4]);
  });

  it("rattache chaque token à son bloc", () => {
    const doc = parse("Premier\n\nSecond");

    expect(doc.tokens[0].blockId).toBe(doc.blocks[0].id);
    expect(doc.tokens[1].blockId).toBe(doc.blocks[1].id);
  });

  it("renvoie un document vide sur une entrée vide", () => {
    const doc = parse("");

    expect(doc.tokens).toEqual([]);
    expect(doc.blocks).toEqual([]);
  });
});
