import { describe, expect, it } from "vitest";
import {
  parseColor,
  pickContrastColor,
  relativeLuminance,
} from "@/features/prompter/domain/color-contrast";

describe("parseColor", () => {
  it("lit la forme longue", () => {
    expect(parseColor("#ff8800")).toEqual({ r: 255, g: 136, b: 0 });
  });

  it("lit la forme courte", () => {
    expect(parseColor("#f80")).toEqual({ r: 255, g: 136, b: 0 });
  });

  it("ignore le canal alpha", () => {
    expect(parseColor("#ff880080")).toEqual({ r: 255, g: 136, b: 0 });
  });

  it("accepte l'absence de dièse et la casse", () => {
    expect(parseColor("FF8800")).toEqual({ r: 255, g: 136, b: 0 });
  });

  it("lit une notation rgb()", () => {
    expect(parseColor("rgb(255, 136, 0)")).toEqual({ r: 255, g: 136, b: 0 });
  });

  it("renvoie null sur une entrée illisible", () => {
    expect(parseColor("bleu-canard")).toBeNull();
    expect(parseColor("")).toBeNull();
  });
});

describe("relativeLuminance", () => {
  it("vaut 0 sur le noir et 1 sur le blanc", () => {
    expect(relativeLuminance("#000000")).toBeCloseTo(0, 5);
    expect(relativeLuminance("#ffffff")).toBeCloseTo(1, 5);
  });

  it("place le vert au-dessus du rouge", () => {
    const vert = relativeLuminance("#00ff00") ?? 0;
    const rouge = relativeLuminance("#ff0000") ?? 1;

    expect(vert).toBeGreaterThan(rouge);
  });

  it("renvoie null sur une couleur illisible", () => {
    expect(relativeLuminance("nope")).toBeNull();
  });
});

describe("pickContrastColor", () => {
  it("choisit un texte sombre sur un fond clair", () => {
    expect(pickContrastColor("#ffffff")).toBe("#111111");
    expect(pickContrastColor("#ffe680")).toBe("#111111");
  });

  it("choisit un texte clair sur un fond sombre", () => {
    expect(pickContrastColor("#000000")).toBe("#ffffff");
    expect(pickContrastColor("#1e3a8a")).toBe("#ffffff");
  });

  it("respecte les pôles fournis", () => {
    expect(pickContrastColor("#000000", { light: "#eeeeee" })).toBe("#eeeeee");
    expect(pickContrastColor("#ffffff", { dark: "#222222" })).toBe("#222222");
  });

  it("retombe sur le pôle clair si la couleur est illisible", () => {
    expect(pickContrastColor("bleu-canard")).toBe("#ffffff");
  });
});
