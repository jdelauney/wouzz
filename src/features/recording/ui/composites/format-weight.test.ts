import { describe, expect, it } from "vitest";
import { formatWeight, weightComparison } from "./format-weight";

const MEGABYTE = 1_000_000;
// L'espace insécable se lit comme une espace dans les attentes.
const plain = (text: string) => text.replace(/\u00a0/g, " ");

describe("poids d'un export", () => {
  it("compare le poids de l'export à celui de la vidéo, plus léger ou plus lourd", () => {
    const lighter = {
      exportedBytes: 95 * MEGABYTE,
      sourceBytes: 310 * MEGABYTE,
    };
    const heavier = {
      exportedBytes: 420 * MEGABYTE,
      sourceBytes: 310 * MEGABYTE,
    };

    expect(plain(weightComparison(lighter))).toBe("95 Mo au lieu de 310 Mo");
    expect(plain(weightComparison(heavier))).toBe("420 Mo au lieu de 310 Mo");
  });

  it("choisit l'unité, avec une virgule pour les petits nombres", () => {
    expect(plain(formatWeight(0))).toBe("1 Ko");
    expect(plain(formatWeight(850_000))).toBe("850 Ko");
    expect(plain(formatWeight(4.5 * MEGABYTE))).toBe("4,5 Mo");
    expect(plain(formatWeight(1400 * MEGABYTE))).toBe("1,4 Go");
  });
});
