// @vitest-environment jsdom

import { act, cleanup, render } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { useTokenOffsets } from "@/features/prompter/ui/containers/use-token-offsets";

// Sans `globals`, Testing Library ne nettoie pas seul le DOM entre deux tests.
afterEach(() => cleanup());

function Probe({
  onRender,
}: {
  onRender: (h: ReturnType<typeof useTokenOffsets>) => void;
}) {
  const offsets = useTokenOffsets([]);
  onRender(offsets);

  return (
    <div ref={offsets.contentRef}>
      <span ref={offsets.register(0)}>un</span>
      <span ref={offsets.register(1)}>deux</span>
    </div>
  );
}

describe("useTokenOffsets", () => {
  /** Position simulée des spans. Modifiable pour distinguer une mesure fraîche d'une périmée. */
  let hauteur = 42;
  /** Position simulée du conteneur : les décalages en sont relatifs. */
  let origine = 0;
  /** Callback confié au ResizeObserver, pour le déclencher à la main. */
  let surRedimensionnement: (() => void) | null = null;
  /** Résout la promesse `document.fonts.ready`. */
  let policesPretes: (() => void) | null = null;

  beforeEach(() => {
    hauteur = 42;
    origine = 0;
    surRedimensionnement = null;

    // jsdom ne fait aucune mise en page : tous les rectangles y sont nuls. On
    // les pilote donc à la main, et surtout on les FAIT VARIER — un stub
    // constant ne permettrait pas de distinguer une remesure d'une valeur figée
    // au montage. Le conteneur et les spans sont distingués, pour que la mesure
    // relative soit réellement exercée.
    vi.spyOn(HTMLElement.prototype, "getBoundingClientRect").mockImplementation(
      function (this: HTMLElement) {
        const top = this.tagName === "DIV" ? origine : hauteur;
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

    vi.stubGlobal(
      "ResizeObserver",
      class {
        constructor(callback: () => void) {
          surRedimensionnement = callback;
        }
        observe() {}
        unobserve() {}
        disconnect() {}
      },
    );

    // jsdom n'expose pas `document.fonts` : sans ce stub, l'effet des polices
    // sort immédiatement et son chemin ne serait couvert par rien.
    const ready = new Promise<void>((resolve) => {
      policesPretes = resolve;
    });
    Object.defineProperty(document, "fonts", {
      configurable: true,
      value: { ready },
    });
  });

  it("renvoie 0 pour un index jamais enregistré", () => {
    let handle = null as ReturnType<typeof useTokenOffsets> | null;
    render(<Probe onRender={(h) => (handle = h)} />);

    expect(handle?.offsetOf(99)).toBe(0);
  });

  it("mesure les éléments enregistrés", () => {
    let handle = null as ReturnType<typeof useTokenOffsets> | null;
    render(<Probe onRender={(h) => (handle = h)} />);

    expect(handle?.offsetOf(0)).toBe(42);
    expect(handle?.offsetOf(1)).toBe(42);
  });

  it("mesure relativement au conteneur de contenu", () => {
    // Le contrat annoncé par `TokenOffsets` : un décalage relatif au conteneur,
    // et non à ce qui se trouve être positionné au-dessus. Sans quoi un calque
    // intercalé — le surligneur au scope bloc — écrase toutes les positions.
    origine = 100;
    let handle = null as ReturnType<typeof useTokenOffsets> | null;
    render(<Probe onRender={(h) => (handle = h)} />);

    expect(handle?.offsetOf(0)).toBe(-58);
  });

  it("expose une référence sur le conteneur de contenu", () => {
    let handle = null as ReturnType<typeof useTokenOffsets> | null;
    render(<Probe onRender={(h) => (handle = h)} />);

    expect(handle?.contentRef.current).not.toBeNull();
  });

  it("remesure quand le conteneur est redimensionné", () => {
    let handle = null as ReturnType<typeof useTokenOffsets> | null;
    render(<Probe onRender={(h) => (handle = h)} />);

    expect(handle?.offsetOf(0)).toBe(42);

    // La largeur pilote le retour à la ligne, donc toutes les positions qui
    // suivent. Une mesure conservée après un redimensionnement ferait défiler
    // le prompteur sur des positions qui n'existent plus.
    hauteur = 99;
    act(() => surRedimensionnement?.());

    expect(handle?.offsetOf(0)).toBe(99);
  });

  it("remesure quand les polices web sont arrivées", async () => {
    let handle = null as ReturnType<typeof useTokenOffsets> | null;
    render(<Probe onRender={(h) => (handle = h)} />);

    expect(handle?.offsetOf(0)).toBe(42);

    hauteur = 77;
    await act(async () => {
      policesPretes?.();
      await document.fonts.ready;
    });

    expect(handle?.offsetOf(0)).toBe(77);
  });
});
