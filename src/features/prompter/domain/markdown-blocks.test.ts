import { describe, expect, it } from "vitest";
import { parse } from "@/features/prompter/domain/markdown-parse";

describe("parse — blocs", () => {
  it("reconnaît un titre et son niveau", () => {
    const doc = parse("## Introduction\n\nDu texte");

    expect(doc.blocks[0].kind).toBe("heading");
    expect(doc.blocks[0].level).toBe(2);
    expect(doc.blocks[1].kind).toBe("paragraph");
  });

  it("prononce le texte du titre", () => {
    const doc = parse("## Introduction\n\nDu texte");

    expect(doc.tokens.map((t) => t.text)).toEqual([
      "Introduction",
      "Du",
      "texte",
    ]);
  });

  it("reconnaît une citation", () => {
    const doc = parse("> Une citation");

    expect(doc.blocks[0].kind).toBe("quote");
    expect(doc.tokens.map((t) => t.text)).toEqual(["Une", "citation"]);
  });

  it("crée un bloc par item de liste", () => {
    const doc = parse("- premier item\n- second item");

    expect(doc.blocks).toHaveLength(2);
    expect(doc.blocks[0].kind).toBe("listItem");
    expect(doc.blocks[1].kind).toBe("listItem");
    expect(doc.blocks[1].tokenRange).toEqual([2, 4]);
  });

  it("ouvre une section à chaque titre", () => {
    const doc = parse("# Un\n\nalpha\n\n# Deux\n\nbeta");

    expect(doc.sections.map((s) => s.title)).toEqual(["Un", "Deux"]);
    expect(doc.sections[0].tokenRange).toEqual([0, 2]);
    expect(doc.sections[1].tokenRange).toEqual([2, 4]);
  });

  it("range le contenu situé avant tout titre dans une section implicite", () => {
    const doc = parse("alpha\n\n# Un\n\nbeta");

    expect(doc.sections.map((s) => s.title)).toEqual(["Début", "Un"]);
    expect(doc.sections[0].tokenRange).toEqual([0, 1]);
  });

  it("rattache chaque bloc à sa section", () => {
    const doc = parse("# Un\n\nalpha\n\n# Deux\n\nbeta");

    const sectionOf = (i: number) => doc.blocks[i].sectionId;
    expect(sectionOf(0)).toBe(doc.sections[0].id);
    expect(sectionOf(1)).toBe(doc.sections[0].id);
    expect(sectionOf(2)).toBe(doc.sections[1].id);
    expect(sectionOf(3)).toBe(doc.sections[1].id);
  });

  it("ne crée aucune section sur un document sans titre", () => {
    const doc = parse("alpha beta");

    expect(doc.sections).toHaveLength(1);
    expect(doc.sections[0].title).toBe("Début");
  });
});
