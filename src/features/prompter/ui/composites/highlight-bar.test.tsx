// @vitest-environment jsdom

import { cleanup, render } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { HighlightBar } from "@/features/prompter/ui/composites/highlight-bar";

// Sans `globals`, Testing Library ne nettoie pas seul le DOM entre deux tests.
afterEach(() => cleanup());

describe("HighlightBar", () => {
  it("découpe le remplissage selon la fraction parcourue", () => {
    const { container } = render(
      <HighlightBar
        fill="#2563eb"
        textOnFill="auto"
        fraction={0.25}
        textColor="#ffffff"
      >
        expliquer
      </HighlightBar>,
    );

    const fill = container.querySelector("[data-role='fill']") as HTMLElement;
    const over = container.querySelector(
      "[data-role='text-on-fill']",
    ) as HTMLElement;

    expect(fill.style.clipPath).toBe("inset(0px 75% 0px 0px)");
    // Le texte contrasté doit être découpé par le MÊME inset : sans cette
    // assertion, il pourrait rester affiché sur tout le mot sans qu'aucun test
    // ne le voie, et l'effet karaoké serait cassé à l'écran.
    expect(over.style.clipPath).toBe("inset(0px 75% 0px 0px)");
  });

  it("garde un découpage valide si la fraction n'est pas un nombre", () => {
    const { container } = render(
      <HighlightBar
        fill="#2563eb"
        textOnFill="auto"
        fraction={Number.NaN}
        textColor="#ffffff"
      >
        expliquer
      </HighlightBar>,
    );

    const fill = container.querySelector("[data-role='fill']") as HTMLElement;

    // `inset(0 NaN% 0 0)` serait ignoré par le navigateur, et le remplissage
    // couvrirait le mot entier au lieu de rien.
    expect(fill.style.clipPath).toBe("inset(0px 100% 0px 0px)");
  });

  it("traite les espaces de la même façon sur les deux calques de texte", () => {
    const { container } = render(
      <HighlightBar
        fill="#2563eb"
        textOnFill="auto"
        fraction={0.5}
        textColor="#ffffff"
      >
        et je vais vous expliquer
      </HighlightBar>,
    );

    const relativeSpans = container.querySelectorAll("span.relative");
    const normal = relativeSpans[1] as HTMLElement;
    const over = container.querySelector(
      "[data-role='text-on-fill']",
    ) as HTMLElement;

    // Sur un contenu à plusieurs mots — le surlignage de bloc — deux calques qui
    // replient les espaces différemment ne se superposent plus.
    expect(normal.className).toContain("whitespace-pre");
    expect(over.className).toContain("whitespace-pre");
  });

  it("remplit entièrement à fraction 1", () => {
    const { container } = render(
      <HighlightBar
        fill="#2563eb"
        textOnFill="auto"
        fraction={1}
        textColor="#ffffff"
      >
        expliquer
      </HighlightBar>,
    );

    const fill = container.querySelector("[data-role='fill']") as HTMLElement;
    expect(fill.style.clipPath).toBe("inset(0px 0% 0px 0px)");
  });

  it("choisit automatiquement un texte sombre sur un remplissage clair", () => {
    const { container } = render(
      <HighlightBar
        fill="#ffe680"
        textOnFill="auto"
        fraction={0.5}
        textColor="#ffffff"
      >
        expliquer
      </HighlightBar>,
    );

    const over = container.querySelector(
      "[data-role='text-on-fill']",
    ) as HTMLElement;
    expect(over.style.color).toBe("rgb(17, 17, 17)");
  });

  it("respecte une couleur de texte imposée", () => {
    const { container } = render(
      <HighlightBar
        fill="#ffe680"
        textOnFill="#ff0000"
        fraction={0.5}
        textColor="#ffffff"
      >
        expliquer
      </HighlightBar>,
    );

    const over = container.querySelector(
      "[data-role='text-on-fill']",
    ) as HTMLElement;
    expect(over.style.color).toBe("rgb(255, 0, 0)");
  });

  it("affiche le texte trois fois — fond, normal, contrasté", () => {
    const { container } = render(
      <HighlightBar
        fill="#2563eb"
        textOnFill="auto"
        fraction={0.5}
        textColor="#ffffff"
      >
        expliquer
      </HighlightBar>,
    );

    expect(container.textContent).toBe("expliquerexpliquer");
    expect(container.querySelector("[data-role='fill']")).not.toBeNull();
  });
});
