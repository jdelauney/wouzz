import { describe, expect, it } from "vitest";
import { parse } from "@/features/prompter/domain/markdown-parse";
import {
  documentDuration,
  estimateMs,
  remainingMs,
} from "@/features/prompter/domain/playback-duration";

describe("estimateMs", () => {
  it("convertit un poids en millisecondes au wpm donné", () => {
    expect(estimateMs(150, 150)).toBe(60_000);
    expect(estimateMs(75, 150)).toBe(30_000);
  });

  it("renvoie 0 pour un poids nul", () => {
    expect(estimateMs(0, 150)).toBe(0);
  });

  it("renvoie 0 plutôt qu'un infini si le wpm est nul ou négatif", () => {
    expect(estimateMs(100, 0)).toBe(0);
    expect(estimateMs(100, -10)).toBe(0);
  });
});

describe("documentDuration", () => {
  it("donne la durée totale du document", () => {
    const doc = parse("alpha beta gamma");
    const { totalMs } = documentDuration(doc, 150);

    expect(totalMs).toBeCloseTo(estimateMs(doc.totalWeight, 150), 5);
  });

  it("donne une durée par section dont la somme fait le total", () => {
    const doc = parse("# Un\n\nalpha beta\n\n# Deux\n\ngamma");
    const { totalMs, sections } = documentDuration(doc, 150);

    expect(sections.map((s) => s.title)).toEqual(["Un", "Deux"]);
    expect(sections[0].ms).toBeGreaterThan(0);
    expect(sections.reduce((sum, s) => sum + s.ms, 0)).toBeCloseTo(totalMs, 5);
  });

  it("double la durée quand le wpm est divisé par deux", () => {
    const doc = parse("alpha beta gamma delta");

    expect(documentDuration(doc, 75).totalMs).toBeCloseTo(
      documentDuration(doc, 150).totalMs * 2,
      5,
    );
  });

  it("exclut les commentaires de la durée", () => {
    const avec = parse("<!-- une longue note de mise en scène -->\n\nalpha");
    const sans = parse("alpha");

    expect(documentDuration(avec, 150).totalMs).toBeCloseTo(
      documentDuration(sans, 150).totalMs,
      5,
    );
  });
});

describe("remainingMs", () => {
  it("vaut la durée totale au début", () => {
    const doc = parse("alpha beta gamma");

    expect(remainingMs(doc, 0, 150)).toBeCloseTo(
      documentDuration(doc, 150).totalMs,
      5,
    );
  });

  it("vaut zéro à la fin", () => {
    const doc = parse("alpha beta gamma");

    expect(remainingMs(doc, doc.totalWeight, 150)).toBe(0);
  });

  it("ne descend jamais sous zéro au-delà de la fin", () => {
    const doc = parse("alpha beta");

    expect(remainingMs(doc, doc.totalWeight + 100, 150)).toBe(0);
  });
});
