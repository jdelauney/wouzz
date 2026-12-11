import { describe, expect, it } from "vitest";
import {
  backgroundPaint,
  cssFontFamily,
  cueOffset,
  effectiveHeight,
  fadeTranslate,
  layerBounds,
  leadSpace,
  lineHeightPx,
  maskImage,
  readingAnchor,
  tailSpace,
  textLayerMask,
  translateFor,
  viewportHeight,
} from "@/features/prompter/domain/geometry";
import { DEFAULT_PROMPTER_PREFERENCES } from "@/shared/lib/prompter-preferences-api";

const DEFAULT_APPEARANCE = DEFAULT_PROMPTER_PREFERENCES.appearance;

const base = { ...DEFAULT_APPEARANCE, fontSize: 40, lineHeight: 1.5 };

describe("viewportHeight", () => {
  it("compte maxLines de chaque côté de la ligne de lecture", () => {
    // 40 × 1,5 = 60 px la ligne. 4 lignes au-dessus + 4 en dessous = 480.
    expect(viewportHeight({ ...base, maxLines: 4 })).toBe(480);
  });

  it("arrondit une hauteur fractionnaire", () => {
    // 17 × 1,35 × 5 vaut 114.75000000000001 en virgule flottante.
    const appearance = {
      ...DEFAULT_APPEARANCE,
      fontSize: 17,
      lineHeight: 1.35,
      maxLines: 5,
    };

    expect(viewportHeight(appearance)).toBe(230);
  });

  it("suit le nombre de lignes visibles", () => {
    expect(viewportHeight({ ...base, maxLines: 6 })).toBe(
      viewportHeight({ ...base, maxLines: 3 }) * 2,
    );
  });
});

describe("readingAnchor", () => {
  it("pose la ligne en cours JUSTE AU-DESSUS de la ligne de lecture", () => {
    const appearance = {
      ...base,
      maxLines: 5,
      cueLine: { visible: true, position: 50 },
    };

    // Fenêtre 600, repère à 300, ligne de 60 : le haut de la ligne en cours
    // tombe à 240 pour que son bas touche le repère.
    expect(cueOffset(appearance, viewportHeight(appearance))).toBe(300);
    expect(readingAnchor(appearance, viewportHeight(appearance))).toBe(240);
    expect(
      readingAnchor(appearance, viewportHeight(appearance)) +
        lineHeightPx(appearance),
    ).toBe(cueOffset(appearance, viewportHeight(appearance)));
  });

  it("ne descend jamais sous zéro", () => {
    // Repère à 5 % : l'ancre calculée serait négative, et le contenu partirait
    // vers le bas dès le premier mot au lieu de rester en place.
    const appearance = {
      ...base,
      maxLines: 5,
      cueLine: { visible: true, position: 5 },
    };

    expect(
      cueOffset(appearance, viewportHeight(appearance)) -
        lineHeightPx(appearance),
    ).toBeLessThan(0);
    expect(readingAnchor(appearance, viewportHeight(appearance))).toBe(0);
  });
});

describe("leadSpace et tailSpace", () => {
  it("l'amorce place le premier mot pile sur l'ancre", () => {
    const appearance = {
      ...base,
      maxLines: 5,
      cueLine: { visible: true, position: 50 },
    };

    // Le premier token est mesuré à `leadSpace` du haut du contenu ; il doit
    // s'y trouver sans qu'aucune translation soit nécessaire.
    const y = translateFor({
      currentOffset: leadSpace(appearance, viewportHeight(appearance)),
      nextOffset: leadSpace(appearance, viewportHeight(appearance)),
      fraction: 0,
      anchor: readingAnchor(appearance, viewportHeight(appearance)),
    });

    expect(y).toBe(0);
  });

  it("la fin laisse de quoi amener la dernière ligne sur l'ancre", () => {
    const appearance = {
      ...base,
      maxLines: 5,
      cueLine: { visible: true, position: 50 },
    };

    // Sous la dernière ligne posée sur l'ancre, il reste exactement la hauteur
    // qui la sépare du bas de la fenêtre.
    expect(tailSpace(appearance, viewportHeight(appearance))).toBe(
      viewportHeight(appearance) -
        readingAnchor(appearance, viewportHeight(appearance)) -
        lineHeightPx(appearance),
    );
    expect(tailSpace(appearance, viewportHeight(appearance))).toBeGreaterThan(
      0,
    );
  });
});

describe("maskImage", () => {
  it("produit un dégradé transparent aux deux extrémités", () => {
    const css = maskImage({ top: 20, bottom: 30 });

    expect(css).toContain("transparent 0%");
    expect(css).toContain("black 20%");
    expect(css).toContain("black 70%");
    expect(css).toContain("transparent 100%");
  });

  it("renvoie none quand les deux estompages sont nuls", () => {
    expect(maskImage({ top: 0, bottom: 0 })).toBe("none");
  });

  it("estompe le bas seul sans toucher au haut", () => {
    const css = maskImage({ top: 0, bottom: 25 });

    // Noir dès 0 % : rien n'est estompé en haut.
    expect(css).toContain("transparent 0%, black 0%");
    expect(css).toContain("black 75%");
  });

  it("ne laisse pas les deux bornes noires se croiser", () => {
    // 60 + 60 dépasse 100. Sans bornage on écrirait « black 60% » puis
    // « black 40% » : un arrêt décroissant que le navigateur remonte de
    // lui-même, raccourcissant le fondu du bas sans le signaler.
    const css = maskImage({ top: 60, bottom: 60 });

    expect(css).toContain("black 60%, black 60%");
    expect(css).not.toContain("black 40%");
  });
});

describe("translateFor", () => {
  it("amène le token courant sur l'ancre", () => {
    const y = translateFor({
      currentOffset: 500,
      nextOffset: 500,
      fraction: 0,
      anchor: 120,
    });

    expect(y).toBe(-380);
  });

  it("interpole entre le token courant et le suivant", () => {
    const y = translateFor({
      currentOffset: 100,
      nextOffset: 200,
      fraction: 0.5,
      anchor: 100,
    });

    expect(y).toBe(-50);
  });

  it("ne fait jamais descendre le contenu", () => {
    const y = translateFor({
      currentOffset: 0,
      nextOffset: 0,
      fraction: 0,
      anchor: 120,
    });

    expect(y).toBe(0);
  });
});

describe("effectiveHeight", () => {
  it("garde la hauteur demandée quand la place suffit", () => {
    expect(effectiveHeight(600, 900)).toBe(600);
  });

  it("ramène la hauteur à la place disponible dans une petite fenêtre", () => {
    expect(effectiveHeight(600, 320)).toBe(320);
  });

  it("garde la hauteur demandée tant que la place n'est pas mesurée", () => {
    expect(effectiveHeight(600, 0)).toBe(600);
  });
});

describe("géométrie dans une fenêtre plus petite que la zone demandée", () => {
  const appearance = {
    ...base,
    maxLines: 5,
    cueLine: { visible: true, position: 50 },
  };
  const small = effectiveHeight(viewportHeight(appearance), 300);

  it("garde le repère dans la fenêtre", () => {
    // Avec la hauteur demandée (600), le repère serait à 300 px : au bord du bas d'une fenêtre de 300.
    expect(small).toBe(300);
    expect(cueOffset(appearance, small)).toBe(150);
    expect(cueOffset(appearance, small)).toBeLessThan(small);
  });

  it("pose la ligne en cours juste au-dessus du repère", () => {
    expect(readingAnchor(appearance, small)).toBe(90);
    expect(readingAnchor(appearance, small) + lineHeightPx(appearance)).toBe(
      cueOffset(appearance, small),
    );
  });

  it("l'amorce et la fin tiennent dans la hauteur", () => {
    expect(
      leadSpace(appearance, small) +
        lineHeightPx(appearance) +
        tailSpace(appearance, small),
    ).toBe(small);
  });
});

describe("fadeTranslate", () => {
  // Zone de 600 px, repère à 50 %, ligne de 60 : ancre à 240. Place sous l'ancre avant l'estompage du
  // bas (25 %) : 600 × 0,75 - 240 - 60 = 150, soit 2 lignes entières de plus que la première.
  const base = {
    anchor: 240,
    height: 600,
    lineHeight: 60,
    maskBottom: 25,
    isLines: false,
  };

  it("pose un bloc lointain sur l'ancre, sans glissement", () => {
    expect(fadeTranslate({ ...base, blockOffset: 800, wordOffset: 800 })).toBe(
      -560,
    );
    // Le mot courant est dans la première page du bloc : même translation.
    expect(fadeTranslate({ ...base, blockOffset: 800, wordOffset: 860 })).toBe(
      -560,
    );
  });

  it("laisse un bloc court immobile", () => {
    const y = (wordOffset: number) =>
      fadeTranslate({ ...base, blockOffset: 800, wordOffset });

    expect(y(800)).toBe(y(920));
  });

  it("fait avancer un bloc plus haut que la place par pages de lignes entières", () => {
    // room = 150 : page = (floor(150 / 60) + 1) × 60 = 180.
    const y = (wordOffset: number) =>
      fadeTranslate({ ...base, blockOffset: 800, wordOffset });

    expect(y(800 + 120)).toBe(-560);
    expect(y(800 + 180)).toBe(-740);
    expect(y(800 + 360)).toBe(-920);
    expect((y(800) - y(800 + 180)) % 60).toBe(0);
  });

  it("avance d'une ligne à la fois en granularité ligne", () => {
    const y = (wordOffset: number) =>
      fadeTranslate({
        ...base,
        isLines: true,
        blockOffset: 800,
        wordOffset,
      });

    expect(y(800)).toBe(-560);
    expect(y(860)).toBe(-620);
    expect(y(920)).toBe(-680);
  });

  it("ne descend jamais le contenu", () => {
    expect(fadeTranslate({ ...base, blockOffset: 100, wordOffset: 100 })).toBe(
      0,
    );
  });
});

describe("cssFontFamily", () => {
  it("met le nom entre guillemets et ajoute le repli de Wouzz", () => {
    expect(cssFontFamily("Source Serif 4")).toBe(
      '"Source Serif 4", "IBM Plex Sans", "Segoe UI", sans-serif',
    );
  });

  it("garde tel quel un réglage qui contient une virgule ou un guillemet", () => {
    expect(cssFontFamily('"Inter", Arial')).toBe(
      '"Inter", Arial, "IBM Plex Sans", "Segoe UI", sans-serif',
    );
    expect(cssFontFamily("'Fira Sans'")).toBe(
      '\'Fira Sans\', "IBM Plex Sans", "Segoe UI", sans-serif',
    );
  });

  it("se rabat sur la police de Wouzz si le nom est vide", () => {
    expect(cssFontFamily("  ")).toBe('"IBM Plex Sans", "Segoe UI", sans-serif');
  });
});

describe("layerBounds", () => {
  it("termine le bandeau sur le repère et le fait remonter de sa hauteur", () => {
    expect(layerBounds(50, 10)).toEqual({ bandTop: 40, bandBottom: 50 });
  });

  it("reste dans [0, 100] sur un repère extrême", () => {
    expect(layerBounds(0, 100)).toEqual({ bandTop: 0, bandBottom: 0 });
    expect(layerBounds(150, -5)).toEqual({ bandTop: 100, bandBottom: 100 });
  });
});

describe("backgroundPaint", () => {
  it("rend la couleur d'origine inchangée à 100 %", () => {
    expect(backgroundPaint("#0a0a0acc", 1)).toBe("#0a0a0acc");
  });

  it("mélange avec le transparent, en gardant l'alpha de la couleur", () => {
    expect(backgroundPaint("#0a0a0acc", 0.3)).toBe(
      "color-mix(in srgb, #0a0a0acc 30%, transparent)",
    );
    expect(backgroundPaint("#123456", 0)).toBe(
      "color-mix(in srgb, #123456 0%, transparent)",
    );
  });
});

describe("textLayerMask", () => {
  const layers = { readOpacity: 0.6, aheadOpacity: 0.35 };

  it("n'ajoute aucun masque quand le fond est plein", () => {
    expect(textLayerMask(layers, 50, 10, 1)).toBe("none");
  });

  it("à fond transparent, atténue le texte lu et à venir comme le feraient les calques", () => {
    const css = textLayerMask(layers, 50, 10, 0);

    // Lu : 1 - 0,6 = 0,4 jusqu'à 40 % ; bandeau : 1 ; à venir : 1 - 0,35 = 0,65 dès 50 %.
    expect(css).toBe(
      "linear-gradient(to bottom, rgba(0, 0, 0, 0.4) 0%, rgba(0, 0, 0, 0.4) 40%, rgba(0, 0, 0, 1) 40%, rgba(0, 0, 0, 1) 50%, rgba(0, 0, 0, 0.65) 50%, rgba(0, 0, 0, 0.65) 100%)",
    );
  });

  it("atténue moins quand le fond est à moitié opaque", () => {
    const css = textLayerMask(layers, 50, 10, 0.5);

    expect(css).toContain("rgba(0, 0, 0, 0.7) 0%");
    expect(css).toContain("rgba(0, 0, 0, 0.825) 50%");
  });
});
