import { describe, expect, it } from "vitest";
import { parse } from "@/features/prompter/domain/markdown-parse";
import {
  buildProgress,
  findResumePoint,
  resumeWordProgress,
  sameProgress,
} from "@/features/prompter/domain/resume-point";

describe("buildProgress", () => {
  it("capture le contexte autour de la position", () => {
    const doc = parse("un deux trois quatre cinq six sept huit neuf dix");
    const progress = buildProgress(doc, 5);

    expect(progress.wordIndex).toBe(5);
    // La fenêtre démarre 4 mots avant la position, donc à « deux », pas à « un ».
    expect(progress.contextSnippet).toEqual([
      "deux",
      "trois",
      "quatre",
      "cinq",
      "six",
      "sept",
      "huit",
      "neuf",
    ]);
    expect(progress.contextOffset).toBe(4);
  });

  it("tronque le contexte en début de document", () => {
    const doc = parse("un deux trois quatre cinq six");
    const progress = buildProgress(doc, 1);

    expect(progress.contextSnippet[0]).toBe("un");
    expect(progress.contextOffset).toBe(1);
  });

  it("enregistre le titre de la section portant la position", () => {
    const doc = parse("# Un\n\nalpha\n\n# Deux\n\nbeta gamma");
    const index = doc.tokens.findIndex((t) => t.text === "gamma");
    const progress = buildProgress(doc, index);

    expect(progress.sectionTitle).toBe("Deux");
  });
});

describe("findResumePoint", () => {
  it("retrouve la position exacte sur un document inchangé", () => {
    const doc = parse("un deux trois quatre cinq six sept huit neuf dix");
    const progress = buildProgress(doc, 5);

    expect(findResumePoint(doc, progress)).toEqual({
      tokenIndex: 5,
      via: "snippet",
    });
  });

  it("suit la position quand du texte est inséré avant", () => {
    const avant = parse("un deux trois quatre cinq six sept huit neuf dix");
    const progress = buildProgress(avant, 5);

    const apres = parse(
      "phrase ajoutée en tête\n\nun deux trois quatre cinq six sept huit neuf dix",
    );
    const point = findResumePoint(apres, progress);

    expect(point.via).toBe("snippet");
    expect(apres.tokens[point.tokenIndex].text).toBe("six");
  });

  it("ne bouge pas quand du texte est inséré après", () => {
    const avant = parse("un deux trois quatre cinq six sept huit neuf dix");
    const progress = buildProgress(avant, 5);

    const apres = parse(
      "un deux trois quatre cinq six sept huit neuf dix\n\net une suite",
    );

    expect(findResumePoint(apres, progress).tokenIndex).toBe(5);
  });

  it("ignore la ponctuation et la casse dans la correspondance", () => {
    const avant = parse("un deux trois quatre cinq six sept huit neuf dix");
    const progress = buildProgress(avant, 5);

    const apres = parse(
      "Un, deux. Trois quatre cinq — six ! sept huit neuf dix",
    );
    const point = findResumePoint(apres, progress);

    expect(point.via).toBe("snippet");
    expect(apres.tokens[point.tokenIndex].text.toLowerCase()).toContain("six");
  });

  it("retombe sur le début de la section quand le contexte a disparu", () => {
    const avant = parse("# Un\n\nalpha beta\n\n# Deux\n\ngamma delta epsilon");
    const index = avant.tokens.findIndex((t) => t.text === "delta");
    const progress = buildProgress(avant, index);

    const apres = parse(
      "# Un\n\nalpha beta\n\n# Deux\n\ntexte entièrement réécrit",
    );
    const point = findResumePoint(apres, progress);

    expect(point.via).toBe("section");
    expect(apres.tokens[point.tokenIndex].text).toBe("Deux");
  });

  it("retombe au début quand la section a disparu aussi", () => {
    const avant = parse("# Un\n\nalpha beta gamma");
    const progress = buildProgress(avant, 2);

    const apres = parse("# Titre différent\n\ncontenu entièrement différent");

    expect(findResumePoint(apres, progress)).toEqual({
      tokenIndex: 0,
      via: "start",
    });
  });

  it("retombe au début sur une progression vierge", () => {
    const doc = parse("alpha beta");
    const vierge = {
      wordIndex: 0,
      contextSnippet: [],
      contextOffset: 0,
      sectionTitle: "",
    };

    expect(findResumePoint(doc, vierge)).toEqual({
      tokenIndex: 0,
      via: "start",
    });
  });

  it("retrouve la position même quand la fenêtre contient de la ponctuation isolée", () => {
    // Un tiret cadratin se normalise en chaîne vide : il ne peut pas servir de
    // repère, et les deux côtés doivent l'écarter de la même façon. Sinon la
    // reprise dérive d'un mot sur un document pourtant intact.
    const doc = parse("alpha beta — gamma delta epsilon zeta eta theta");
    const index = doc.tokens.findIndex((t) => t.text === "delta");
    const progress = buildProgress(doc, index);

    const point = findResumePoint(doc, progress);

    expect(point.via).toBe("snippet");
    expect(doc.tokens[point.tokenIndex].text).toBe("delta");
  });

  it("retrouve la position quand seule la fin du contexte a été réécrite", () => {
    const avant = parse("un deux trois quatre cinq six sept huit neuf dix");
    const index = avant.tokens.findIndex((t) => t.text === "six");
    const progress = buildProgress(avant, index);

    // Tout ce qui suit « six » est remplacé : la queue du fragment ne correspond
    // plus, seule sa tête reste valable. C'est le raccourcissement progressif
    // qui sauve la position ici.
    const apres = parse("un deux trois quatre cinq six alpha beta gamma");
    const point = findResumePoint(apres, progress);

    expect(point.via).toBe("snippet");
    expect(apres.tokens[point.tokenIndex].text).toBe("six");
  });

  it("ignore les accents dans la correspondance", () => {
    const avant = parse("le café était très chaud ce matin là voilà");
    const index = avant.tokens.findIndex((t) => t.text === "chaud");
    const progress = buildProgress(avant, index);

    const apres = parse("le cafe etait tres chaud ce matin la voila");
    const point = findResumePoint(apres, progress);

    expect(point.via).toBe("snippet");
    expect(apres.tokens[point.tokenIndex].text).toBe("chaud");
  });

  it("retombe au début sur un document vide", () => {
    const doc = parse("");
    const progress = {
      wordIndex: 42,
      contextSnippet: ["alpha", "beta"],
      contextOffset: 1,
      sectionTitle: "Un",
    };

    expect(findResumePoint(doc, progress)).toEqual({
      tokenIndex: 0,
      via: "start",
    });
  });
});

describe("sameProgress", () => {
  it("reconnaît deux positions identiques et distingue les autres", () => {
    const doc = parse("alpha beta gamma delta epsilon");
    const a = buildProgress(doc, 2);

    expect(sameProgress(a, buildProgress(doc, 2))).toBe(true);
    expect(sameProgress(a, buildProgress(doc, 3))).toBe(false);
  });
});

describe("resumeWordProgress", () => {
  const doc = parse("un deux trois quatre cinq six sept huit neuf dix");

  it("reprend à la position gardée, pas au début", () => {
    const progress = buildProgress(doc, 4);

    expect(resumeWordProgress(doc, progress)).toBeGreaterThan(0);
    expect(findResumePoint(doc, progress).tokenIndex).toBe(4);
  });

  it("repart du début quand le texte était lu jusqu'au dernier mot", () => {
    expect(resumeWordProgress(doc, buildProgress(doc, 9))).toBe(0);
  });

  it("repart du début sans position gardée", () => {
    const vierge = {
      wordIndex: 0,
      contextSnippet: [],
      contextOffset: 0,
      sectionTitle: "",
    };

    expect(resumeWordProgress(doc, vierge)).toBe(0);
  });
});

describe("bornes de la position gardée (celles du cœur)", () => {
  const chars = (text: string) => Array.from(text).length;

  it("coupe un titre de section à 500 caractères Unicode", () => {
    // Un paragraphe suivi de `---` devient un titre (titre souligné).
    const long = "é😀".repeat(300);
    const doc = parse(`${long}\n---\n\nalpha beta`);
    const progress = buildProgress(doc, 0);

    expect(chars(progress.sectionTitle)).toBe(500);
  });

  it("coupe chaque mot de contexte à 200 caractères Unicode", () => {
    const doc = parse(`${"𝒜".repeat(450)} deux trois`);
    const progress = buildProgress(doc, 1);

    expect(progress.contextSnippet.every((w) => chars(w) <= 200)).toBe(true);
    expect(chars(progress.contextSnippet[0])).toBe(200);
  });

  it("garde au plus 8 mots de contexte, un décalage dans le contexte et un indice borné", () => {
    const doc = parse("un deux trois quatre cinq six sept huit neuf dix onze");
    const progress = buildProgress(doc, 6);

    expect(progress.contextSnippet.length).toBeLessThanOrEqual(8);
    expect(progress.contextOffset).toBeLessThanOrEqual(
      progress.contextSnippet.length,
    );
    expect(progress.wordIndex).toBeLessThanOrEqual(20_000);
  });

  it("retrouve la position malgré la coupe d'un mot ou d'un titre long", () => {
    const longWord = "𝒜".repeat(450);
    const doc = parse(`alpha ${longWord} gamma delta epsilon`);
    const progress = buildProgress(doc, 3);

    expect(findResumePoint(doc, progress)).toEqual({
      tokenIndex: 3,
      via: "snippet",
    });

    const titled = parse(`${"x".repeat(600)}\n---\n\nun deux`);
    const title = buildProgress(titled, 1);
    expect(findResumePoint(titled, { ...title, contextSnippet: [] }).via).toBe(
      "section",
    );
  });
});
