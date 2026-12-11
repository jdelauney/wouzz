import { describe, expect, it } from "vitest";
import { parse } from "@/features/prompter/domain/markdown-parse";
import {
  LENGTH_BOUNDS,
  lengthWeight,
  PAUSES,
} from "@/features/prompter/domain/markdown-weights";

describe("poids de longueur", () => {
  it("fait payer un mot long plus cher qu'un mot court", () => {
    // C'est ce qui empêche le surligneur karaoké d'accélérer sur les mots
    // longs : il balaie une largeur proportionnelle au nombre de caractères
    // dans un temps qui l'est aussi.
    const doc = parse("un anticonstitutionnellement");

    expect(doc.tokens[1].weight).toBeGreaterThan(doc.tokens[0].weight);
  });

  it("reste proportionnel à la longueur dans la plage courante", () => {
    // Cinq caractères = un mot au sens des mots par minute ; dix = deux mots.
    expect(lengthWeight("cinqc")).toBeCloseTo(1, 5);
    expect(lengthWeight("dixcaracte")).toBeCloseTo(2, 5);
  });

  it("borne les extrêmes des deux côtés", () => {
    expect(lengthWeight("à")).toBe(LENGTH_BOUNDS.min);
    expect(lengthWeight("a".repeat(200))).toBe(LENGTH_BOUNDS.max);
  });
});

describe("pauses de ponctuation", () => {
  it("n'ajoute rien à un mot sans ponctuation", () => {
    const doc = parse("alpha beta gamma");

    expect(doc.tokens[0].weight).toBeCloseTo(lengthWeight("alpha"), 5);
  });

  it("alourdit un mot suivi d'une virgule", () => {
    const doc = parse("alpha, beta gamma");

    expect(doc.tokens[0].weight).toBeCloseTo(
      lengthWeight("alpha,") + PAUSES.soft,
      5,
    );
  });

  it("alourdit davantage un mot suivi d'un point", () => {
    const doc = parse("alpha. beta gamma");

    expect(doc.tokens[0].weight).toBeCloseTo(
      lengthWeight("alpha.") + PAUSES.hard,
      5,
    );
    expect(PAUSES.hard).toBeGreaterThan(PAUSES.soft);
  });

  it("traite le point d'interrogation comme une ponctuation forte", () => {
    const doc = parse("alpha ? beta");

    expect(doc.tokens[0].weight).toBeCloseTo(
      lengthWeight(doc.tokens[0].text) + PAUSES.hard,
      5,
    );
  });

  it("alourdit le dernier mot d'un paragraphe", () => {
    const doc = parse("alpha beta\n\ngamma delta");

    expect(doc.tokens[1].weight).toBeCloseTo(
      lengthWeight("beta") + PAUSES.paragraphEnd,
      5,
    );
  });

  it("alourdit aussi un bloc qui ne contient qu'un seul mot", () => {
    const doc = parse("alpha\n\nbeta gamma");

    expect(doc.tokens[0].weight).toBeCloseTo(
      lengthWeight("alpha") + PAUSES.paragraphEnd,
      5,
    );
  });

  it("alourdit le plus le dernier mot avant un titre", () => {
    const doc = parse("alpha beta\n\n## Suite\n\ngamma");

    expect(doc.tokens[1].weight).toBeCloseTo(
      lengthWeight("beta") + PAUSES.beforeHeading,
      5,
    );
    expect(PAUSES.beforeHeading).toBeGreaterThan(PAUSES.paragraphEnd);
  });

  it("ajoute la même pause quelle que soit la longueur du mot", () => {
    // Additif, pas multiplicatif : une fin de phrase dure le temps qu'elle
    // dure. Multiplié, le point après un mot long aurait valu une pause de
    // trois mots là où le même point après un mot court n'en vaut qu'une.
    const court = parse("uni. suite");
    const long = parse("anticonstitutionnel. suite");

    const ecartCourt =
      court.tokens[0].weight - lengthWeight(court.tokens[0].text);
    const ecartLong = long.tokens[0].weight - lengthWeight(long.tokens[0].text);

    expect(ecartCourt).toBeCloseTo(ecartLong, 5);
    expect(ecartCourt).toBeCloseTo(PAUSES.hard, 5);
  });

  it("laisse les tokens non prononcés à un poids nul", () => {
    const doc = parse("<!-- une note. -->\n\nalpha");

    expect(doc.tokens[0].weight).toBe(0);
  });

  it("reporte les poids sur le total du document et de la section", () => {
    const doc = parse("alpha beta.");

    expect(doc.totalWeight).toBeCloseTo(
      doc.tokens[0].weight + doc.tokens[1].weight,
      5,
    );
    expect(doc.sections[0].weight).toBeCloseTo(doc.totalWeight, 5);
  });
});
