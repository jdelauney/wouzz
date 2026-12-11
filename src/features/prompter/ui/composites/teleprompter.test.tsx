// @vitest-environment jsdom

import { cleanup, render } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { parse } from "@/features/prompter/domain/markdown-parse";
import { Teleprompter } from "@/features/prompter/ui/composites/teleprompter";
import { DEFAULT_PROMPTER_PREFERENCES } from "@/shared/lib/prompter-preferences-api";

// Sans `globals`, Testing Library ne nettoie pas seul le DOM entre deux tests.
afterEach(() => cleanup());

const DEFAULT_APPEARANCE = DEFAULT_PROMPTER_PREFERENCES.appearance;
const DEFAULT_PLAYBACK = DEFAULT_PROMPTER_PREFERENCES.playback;

const DOC = parse("un deux trois quatre cinq six");

beforeEach(() => {
  // jsdom ne pose aucune mise en page : tout est à zéro, y compris la
  // translation. Ces tests portent sur l'habillage du cadre, pas sur la mesure
  // — celle-ci est éprouvée dans `TokenStage.layout.test.tsx`.
  vi.spyOn(HTMLElement.prototype, "getBoundingClientRect").mockReturnValue({
    top: 0,
    y: 0,
    bottom: 0,
    height: 0,
    left: 0,
    x: 0,
    right: 0,
    width: 0,
    toJSON: () => ({}),
  } as DOMRect);
  vi.stubGlobal(
    "ResizeObserver",
    class {
      observe() {}
      unobserve() {}
      disconnect() {}
    },
  );
});

function renderPrompter(
  appearance = DEFAULT_APPEARANCE,
  playback = DEFAULT_PLAYBACK,
) {
  return render(
    <Teleprompter
      doc={DOC}
      appearance={appearance}
      playback={playback}
      cursor={{ tokenIndex: 2, fraction: 0 }}
    />,
  );
}

const viewport = (c: HTMLElement) =>
  c.querySelector("[data-role='viewport']") as HTMLElement;

describe("Teleprompter", () => {
  it("dimensionne le cadre pour maxLines de chaque côté du repère", () => {
    const appearance = {
      ...DEFAULT_APPEARANCE,
      fontSize: 40,
      lineHeight: 1.5,
      maxLines: 4,
    };
    const { container } = renderPrompter(appearance);

    // 40 × 1,5 = 60 px la ligne, 4 au-dessus et 4 en dessous.
    expect(viewport(container).style.height).toBe("480px");
  });

  it("applique la marge horizontale symétriquement", () => {
    const { container } = renderPrompter({
      ...DEFAULT_APPEARANCE,
      paddingX: 80,
    });

    // Posée sur le contenu et non sur la zone : les calques du mode ligne couvrent toute la largeur.
    const scroller = container.querySelector(
      "[data-role='scroller']",
    ) as HTMLElement;
    expect(scroller.style.paddingLeft).toBe("80px");
    expect(scroller.style.paddingRight).toBe("80px");
  });

  it("applique la couleur de fond", () => {
    const { container } = renderPrompter({
      ...DEFAULT_APPEARANCE,
      background: "#123456",
    });

    expect(viewport(container).style.backgroundColor).toBe("rgb(18, 52, 86)");
  });

  it("pose le masque sur la fenêtre, jamais sur le contenu qui défile", () => {
    const { container } = renderPrompter();
    const masque = container.querySelector("[data-role='mask']") as HTMLElement;
    const scroller = container.querySelector(
      "[data-role='scroller']",
    ) as HTMLElement;

    expect(masque.style.maskImage).toContain("linear-gradient");
    // Posé sur le contenu, les pourcentages portent sur la hauteur du script
    // entier : « 25 % en haut » estompe toute la surface visible et « 25 % en
    // bas » se retrouve à la fin du document, où l'on n'arrive jamais.
    expect(scroller.style.maskImage).toBe("");
    // Un masque se répète par défaut : sans cela, le contenu qui déborde de la
    // fenêtre serait réestompé par une copie du dégradé.
    expect(masque.style.maskRepeat).toBe("no-repeat");
    expect(masque.style.maskSize).toBe("100% 100%");
  });

  it("affiche la ligne de repère quand elle est visible", () => {
    const { container } = renderPrompter();

    expect(container.querySelector("[data-role='cue-line']")).not.toBeNull();
  });

  it("masque la ligne de repère quand elle est désactivée", () => {
    const { container } = renderPrompter({
      ...DEFAULT_APPEARANCE,
      cueLine: { visible: false, position: 40 },
    });

    expect(container.querySelector("[data-role='cue-line']")).toBeNull();
  });

  it("inverse horizontalement en mode miroir", () => {
    const { container } = renderPrompter({
      ...DEFAULT_APPEARANCE,
      mirror: true,
    });
    const scroller = container.querySelector(
      "[data-role='scroller']",
    ) as HTMLElement;

    expect(scroller.style.transform).toContain("scaleX(-1)");
  });

  it("choisit le rendu par calques en granularité ligne", () => {
    const { container } = renderPrompter(DEFAULT_APPEARANCE, {
      ...DEFAULT_PLAYBACK,
      granularity: "line",
    });

    expect(container.querySelector("[data-layer='band']")).not.toBeNull();
  });

  it("garde les calques fixes : à côté du contenu qui défile, jamais dedans", () => {
    const { container } = renderPrompter(DEFAULT_APPEARANCE, {
      ...DEFAULT_PLAYBACK,
      granularity: "line",
    });
    const scroller = container.querySelector(
      "[data-role='scroller']",
    ) as HTMLElement;
    const racine = container.querySelector(
      "[data-role='layers-root']",
    ) as HTMLElement;

    // Dans le contenu, les pourcentages des calques porteraient sur la hauteur du script entier
    // et les calques partiraient avec le texte.
    for (const nom of ["read", "band", "ahead"]) {
      const calque = container.querySelector(`[data-layer='${nom}']`);
      expect(calque).not.toBeNull();
      expect(scroller.contains(calque)).toBe(false);
      expect(racine.contains(calque)).toBe(true);
    }
    // Le contexte de fusion englobe le texte et les calques ; il ne se déplace pas avec le défilement.
    expect(racine.style.isolation).toBe("isolate");
    expect(racine.contains(scroller)).toBe(true);
    expect(container.textContent).toContain("quatre");
  });

  it("laisse le texte dans sa couleur en granularité ligne", () => {
    const { container } = renderPrompter(DEFAULT_APPEARANCE, {
      ...DEFAULT_PLAYBACK,
      granularity: "line",
    });
    const mots = Array.from(
      container.querySelectorAll("[data-token]"),
    ) as HTMLElement[];

    expect(mots.length).toBeGreaterThan(0);
    expect(mots.every((m) => m.dataset.state === "ahead")).toBe(true);
  });

  it("choisit le rendu par token en granularité mot", () => {
    const { container } = renderPrompter(DEFAULT_APPEARANCE, {
      ...DEFAULT_PLAYBACK,
      granularity: "word",
    });

    expect(container.querySelector("[data-layer]")).toBeNull();
    expect(container.querySelector("[data-token='2']")).not.toBeNull();
  });

  it("active le surligneur d'office en granularité karaoké", () => {
    const { container } = renderPrompter(DEFAULT_APPEARANCE, {
      ...DEFAULT_PLAYBACK,
      granularity: "karaoke",
      highlight: { ...DEFAULT_PLAYBACK.highlight, enabled: false },
    });

    expect(container.querySelector("[data-role='fill']")).not.toBeNull();
  });

  it("laisse tous les blocs opaques en mouvement défilement", () => {
    const { container } = renderPrompter(DEFAULT_APPEARANCE, {
      ...DEFAULT_PLAYBACK,
      granularity: "word",
      motion: "scroll",
    });

    const blocs = Array.from(
      container.querySelectorAll("[data-block]"),
    ) as HTMLElement[];

    // En défilement, `fadeBlockId` doit rester `undefined` et le rendu ne doit
    // pas toucher à l'opacité du tout. Le transmettre inconditionnellement
    // rendrait transparents tous les blocs sauf un — dans le mode par défaut.
    expect(blocs.length).toBeGreaterThan(0);
    expect(blocs.every((b) => b.style.opacity === "")).toBe(true);
  });

  it("n'affiche que le bloc courant en mouvement fondu", () => {
    const { container } = renderPrompter(DEFAULT_APPEARANCE, {
      ...DEFAULT_PLAYBACK,
      granularity: "word",
      motion: "fade",
    });

    const blocs = Array.from(
      container.querySelectorAll("[data-block]"),
    ) as HTMLElement[];
    const visibles = blocs.filter((b) => b.style.opacity !== "0");

    expect(visibles).toHaveLength(1);
  });

  it("ramène la zone à la place disponible dans une petite fenêtre", () => {
    const appearance = {
      ...DEFAULT_APPEARANCE,
      fontSize: 40,
      lineHeight: 1.5,
      maxLines: 5,
      cueLine: { visible: true, position: 50 },
    };
    const { container } = render(
      <Teleprompter
        doc={DOC}
        appearance={appearance}
        playback={DEFAULT_PLAYBACK}
        cursor={{ tokenIndex: 0, fraction: 0 }}
        availableHeight={300}
      />,
    );
    const repere = container.querySelector(
      "[data-role='cue-line']",
    ) as HTMLElement;
    const amorce = container.querySelector("[data-role='lead']") as HTMLElement;

    // Demandée : 600 px (repère à 300). Disponible : 300 px, le repère se pose à 150 px.
    expect(viewport(container).style.height).toBe("300px");
    expect(repere.style.top).toBe("150px");
    expect(amorce.style.height).toBe("90px");
  });

  it("garde la hauteur demandée quand la place suffit", () => {
    const appearance = {
      ...DEFAULT_APPEARANCE,
      fontSize: 40,
      lineHeight: 1.5,
      maxLines: 4,
    };
    const { container } = render(
      <Teleprompter
        doc={DOC}
        appearance={appearance}
        playback={DEFAULT_PLAYBACK}
        cursor={{ tokenIndex: 0, fraction: 0 }}
        availableHeight={900}
      />,
    );

    expect(viewport(container).style.height).toBe("480px");
  });

  it("met la police entre guillemets avec le repli de Wouzz", () => {
    const { container } = renderPrompter({
      ...DEFAULT_APPEARANCE,
      fontFamily: "Source Serif 4",
    });

    expect(viewport(container).style.fontFamily).toContain(
      '"Source Serif 4", IBM Plex Sans',
    );
  });
});

describe("Teleprompter : mouvement fondu", () => {
  const PAS = 100;
  const LONG = parse("un deux\n\ntrois quatre\n\ncinq six");
  const scroller = (c: HTMLElement) =>
    c.querySelector("[data-role='scroller']") as HTMLElement;

  beforeEach(() => {
    // Chaque mot est posé sur sa propre ligne de 100 px (le conteneur à 0).
    vi.spyOn(HTMLElement.prototype, "getBoundingClientRect").mockImplementation(
      function (this: HTMLElement) {
        const index = this.dataset.token;
        const top = index === undefined ? 0 : Number(index) * PAS;
        return {
          top,
          y: top,
          bottom: top,
          height: 0,
          left: 0,
          x: 0,
          right: 0,
          width: 0,
          toJSON: () => ({}),
        } as DOMRect;
      },
    );
  });

  const appearance = {
    ...DEFAULT_APPEARANCE,
    fontSize: 40,
    lineHeight: 1.5,
    maxLines: 5,
    cueLine: { visible: true, position: 50 },
  };
  const fade = (granularity: "word" | "line", tokenIndex: number) =>
    render(
      <Teleprompter
        doc={LONG}
        appearance={appearance}
        playback={{ ...DEFAULT_PLAYBACK, granularity, motion: "fade" }}
        cursor={{ tokenIndex, fraction: 0.5 }}
      />,
    );

  it("pose un bloc lointain sur l'ancre : ancre moins décalage, sans glissement", () => {
    // Ancre : 300 - 60 = 240. Le bloc « cinq six » commence au mot 4, décalage 400.
    const { container } = fade("word", 4);

    expect(scroller(container).style.transform).toBe(
      "translate3d(0px, -160px, 0px)",
    );
    expect(scroller(container).style.transition).toBe("");
  });

  it("garde un bloc court immobile pendant sa lecture", () => {
    const first = fade("word", 4);
    const before = scroller(first.container).style.transform;
    cleanup();
    const second = fade("word", 5);

    expect(scroller(second.container).style.transform).toBe(before);
  });

  it("ne rend rien d'étrange sur un texte vide", () => {
    const { container } = render(
      <Teleprompter
        doc={parse("")}
        appearance={appearance}
        playback={{ ...DEFAULT_PLAYBACK, motion: "fade" }}
        cursor={{ tokenIndex: 0, fraction: 0 }}
      />,
    );

    expect(scroller(container).style.transform).toBe(
      "translate3d(0px, 0px, 0px)",
    );
  });
});

describe("Teleprompter : opacités du fond et du texte", () => {
  const text = (c: HTMLElement) =>
    c.querySelector("[data-role='text']") as HTMLElement;

  it("garde le rendu d'origine à fond et texte pleins", () => {
    const { container } = renderPrompter(DEFAULT_APPEARANCE, {
      ...DEFAULT_PLAYBACK,
      granularity: "line",
    });

    expect(text(container).style.opacity).toBe("");
    expect(text(container).style.maskImage).toBe("");
    expect(viewport(container).style.backgroundColor).toBe("rgb(10, 10, 10)");
  });

  it("applique l'opacité du texte à un conteneur qui n'a ni les calques ni le repère", () => {
    const { container } = renderPrompter(
      { ...DEFAULT_APPEARANCE, textOpacity: 0.5 },
      { ...DEFAULT_PLAYBACK, granularity: "line" },
    );
    const conteneur = text(container);

    expect(conteneur.style.opacity).toBe("0.5");
    expect(
      conteneur.contains(
        container.querySelector("[data-role='scroller']") as HTMLElement,
      ),
    ).toBe(true);
    expect(conteneur.querySelector("[data-layer]")).toBeNull();
    expect(conteneur.querySelector("[data-role='cue-line']")).toBeNull();
  });

  it("garde la différence lu / à venir sur le texte quand le fond est transparent (mode ligne)", () => {
    const { container } = renderPrompter(
      { ...DEFAULT_APPEARANCE, backgroundOpacity: 0 },
      { ...DEFAULT_PLAYBACK, granularity: "line" },
    );

    expect(text(container).style.maskImage).toContain("linear-gradient");
    // Les calques, eux, n'assombrissent plus le fond.
    const lu = container.querySelector("[data-layer='read']") as HTMLElement;
    expect(lu.style.opacity).toBe("0");
  });

  it("ne masque rien hors du mode ligne", () => {
    const { container } = renderPrompter(
      { ...DEFAULT_APPEARANCE, backgroundOpacity: 0 },
      { ...DEFAULT_PLAYBACK, granularity: "word" },
    );

    expect(text(container).style.maskImage).toBe("");
  });
});
