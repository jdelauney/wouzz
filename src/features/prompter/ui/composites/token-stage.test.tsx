// @vitest-environment jsdom

import { cleanup, render } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { viewportHeight } from "@/features/prompter/domain/geometry";
import { parse } from "@/features/prompter/domain/markdown-parse";
import { TokenStage } from "@/features/prompter/ui/composites/token-stage";
import { DEFAULT_PROMPTER_PREFERENCES } from "@/shared/lib/prompter-preferences-api";

// Sans `globals`, Testing Library ne nettoie pas seul le DOM entre deux tests.
afterEach(() => cleanup());

const DEFAULT_APPEARANCE = DEFAULT_PROMPTER_PREFERENCES.appearance;
const DEFAULT_PLAYBACK = DEFAULT_PROMPTER_PREFERENCES.playback;
// La place suffit : la hauteur de lecture est celle que demandent les réglages.
const HAUTEUR = viewportHeight(DEFAULT_APPEARANCE);

const DOC = parse("# Titre\n\nun **deux** trois\n\n- item de liste");

const OFFSETS = {
  register: () => () => {},
  offsetOf: () => 0,
  contentRef: { current: null },
  remeasure: () => {},
};

function renderStage(tokenIndex: number, playback = DEFAULT_PLAYBACK) {
  return render(
    <TokenStage
      doc={DOC}
      playback={playback}
      appearance={DEFAULT_APPEARANCE}
      cursor={{ tokenIndex, fraction: 0.5 }}
      offsets={OFFSETS}
      height={HAUTEUR}
    />,
  );
}

describe("TokenStage", () => {
  it("affiche tous les mots du document", () => {
    const { container } = renderStage(0);

    expect(container.textContent).toContain("Titre");
    expect(container.textContent).toContain("trois");
    expect(container.textContent).toContain("liste");
  });

  it("attribue l'état lu aux tokens derrière le curseur", () => {
    const { container } = renderStage(3);
    const premier = container.querySelector("[data-token='0']") as HTMLElement;

    expect(premier.dataset.state).toBe("spoken");
  });

  it("attribue l'état courant au token du curseur", () => {
    const { container } = renderStage(3);
    const courant = container.querySelector("[data-token='3']") as HTMLElement;

    expect(courant.dataset.state).toBe("current");
  });

  it("attribue l'état à venir aux tokens devant le curseur", () => {
    const { container } = renderStage(3);
    const suivant = container.querySelector("[data-token='4']") as HTMLElement;

    expect(suivant.dataset.state).toBe("ahead");
  });

  it("applique les couleurs des trois états", () => {
    const { container } = renderStage(3);
    const lu = container.querySelector("[data-token='0']") as HTMLElement;
    const suivant = container.querySelector("[data-token='4']") as HTMLElement;

    expect(lu.style.color).not.toBe("");
    expect(suivant.style.color).not.toBe(lu.style.color);
  });

  it("met le gras en gras", () => {
    const { container } = renderStage(0);
    const gras = Array.from(container.querySelectorAll("[data-token]")).find(
      (el) => el.textContent === "deux",
    ) as HTMLElement;

    expect(gras.style.fontWeight).toBe("700");
  });

  it("n'insère pas de surligneur quand il est désactivé", () => {
    const { container } = renderStage(3);

    expect(container.querySelector("[data-role='fill']")).toBeNull();
  });

  it("insère un surligneur sur le mot courant quand il est activé", () => {
    const playback = {
      ...DEFAULT_PLAYBACK,
      highlight: {
        ...DEFAULT_PLAYBACK.highlight,
        enabled: true,
        scope: "word" as const,
      },
    };
    const { container } = renderStage(3, playback);

    const courant = container.querySelector("[data-token='3']") as HTMLElement;
    expect(courant.querySelector("[data-role='fill']")).not.toBeNull();
  });

  it("remplit token par token à la portée bloc, sans empêcher le retour à la ligne", () => {
    const playback = {
      ...DEFAULT_PLAYBACK,
      highlight: {
        ...DEFAULT_PLAYBACK.highlight,
        enabled: true,
        scope: "line" as const,
      },
    };
    // Curseur sur « deux », deuxième mot du bloc « un deux trois ».
    const { container } = renderStage(2, playback);

    const bloc = container.querySelector("[data-block='b1']") as HTMLElement;
    const remplis = bloc.querySelectorAll("[data-role='fill']");

    // Un remplissage PAR MOT. Envelopper le bloc entier dans un seul
    // remplissage obligeait ses deux calques de texte à `whitespace-pre` pour
    // rester alignés au pixel — ce qui interdit le retour à la ligne : un bloc
    // de plus d'une ligne s'affichait tout entier sur la première, débordant
    // de la fenêtre.
    expect(remplis.length).toBeGreaterThan(1);

    // Et aucun `whitespace-pre` ne doit couvrir plus d'un mot.
    const nonSecables = Array.from(
      bloc.querySelectorAll(".whitespace-pre"),
    ) as HTMLElement[];
    expect(nonSecables.length).toBeGreaterThan(0);
    for (const el of nonSecables) {
      expect(el.textContent?.trim()).not.toContain(" ");
    }
  });

  it("ne remplit pas les mots à venir du bloc courant", () => {
    const playback = {
      ...DEFAULT_PLAYBACK,
      highlight: {
        ...DEFAULT_PLAYBACK.highlight,
        enabled: true,
        scope: "line" as const,
      },
    };
    const { container } = renderStage(2, playback);

    // « un » est franchi, « deux » est en cours, « trois » ne l'est pas encore.
    const lu = container.querySelector("[data-token='1']") as HTMLElement;
    const courant = container.querySelector("[data-token='2']") as HTMLElement;
    const aVenir = container.querySelector("[data-token='3']") as HTMLElement;

    expect(lu.querySelector("[data-role='fill']")).not.toBeNull();
    expect(courant.querySelector("[data-role='fill']")).not.toBeNull();
    expect(aVenir.querySelector("[data-role='fill']")).toBeNull();
  });

  it("ouvre et ferme le contenu par un blanc, pour que les extrêmes atteignent le repère", () => {
    const { container } = renderStage(0);

    const amorce = container.querySelector("[data-role='lead']") as HTMLElement;
    const fin = container.querySelector("[data-role='tail']") as HTMLElement;

    expect(parseFloat(amorce.style.height)).toBeGreaterThan(0);
    expect(parseFloat(fin.style.height)).toBeGreaterThan(0);
  });

  it("rend tous les blocs transparents en fondu sans bloc courant", () => {
    const { container } = render(
      <TokenStage
        doc={DOC}
        playback={DEFAULT_PLAYBACK}
        appearance={DEFAULT_APPEARANCE}
        cursor={{ tokenIndex: 0, fraction: 0 }}
        offsets={OFFSETS}
        height={HAUTEUR}
        fadeBlockId={null}
      />,
    );

    const blocs = Array.from(
      container.querySelectorAll("[data-block]"),
    ) as HTMLElement[];

    // `null` est une valeur signifiante : mode fondu, aucun bloc courant. Un
    // test de simple véracité (`fadeBlockId ? …`) la confondrait avec
    // `undefined` et laisserait tous les blocs opaques.
    expect(blocs.length).toBeGreaterThan(0);
    expect(blocs.every((b) => b.style.opacity === "0")).toBe(true);
  });

  it("grise les commentaires et ne les met jamais à l'état courant", () => {
    const doc = parse("<!-- une note -->\n\nalpha beta");
    const { container } = render(
      <TokenStage
        doc={doc}
        playback={DEFAULT_PLAYBACK}
        appearance={DEFAULT_APPEARANCE}
        cursor={{ tokenIndex: 2, fraction: 0 }}
        offsets={OFFSETS}
        height={HAUTEUR}
      />,
    );

    const note = container.querySelector("[data-token='0']") as HTMLElement;
    expect(note.dataset.state).toBe("comment");
  });
});

describe("TokenStage : rendu des blocs", () => {
  const LONG = parse("un deux trois\n\nquatre cinq six\n\nsept huit neuf");

  it("ne rend à nouveau que le bloc dont l'état change", () => {
    // `register` est appelé au rendu de chaque mot : il compte les mots rendus.
    const rendered: number[] = [];
    const offsets = {
      ...OFFSETS,
      register: (index: number) => {
        rendered.push(index);
        return () => {};
      },
    };
    const stage = (tokenIndex: number) => (
      <TokenStage
        doc={LONG}
        playback={DEFAULT_PLAYBACK}
        appearance={DEFAULT_APPEARANCE}
        cursor={{ tokenIndex, fraction: 0.5 }}
        offsets={offsets}
        height={HAUTEUR}
      />
    );

    const { rerender } = render(stage(3));
    expect(rendered).toHaveLength(9);

    // Le curseur avance dans le bloc du milieu : seul ce bloc est rendu à nouveau.
    rendered.length = 0;
    rerender(stage(4));
    expect(rendered.sort()).toEqual([3, 4, 5]);

    // Le curseur passe au bloc suivant : le bloc quitté (lu) et le bloc atteint (courant) bougent,
    // le premier bloc, lu depuis longtemps, ne bouge pas.
    rendered.length = 0;
    rerender(stage(6));
    expect(rendered.sort()).toEqual([3, 4, 5, 6, 7, 8]);
  });

  it("garde l'état de chaque mot malgré le rendu partiel", () => {
    const { container, rerender } = render(
      <TokenStage
        doc={LONG}
        playback={DEFAULT_PLAYBACK}
        appearance={DEFAULT_APPEARANCE}
        cursor={{ tokenIndex: 4, fraction: 0.5 }}
        offsets={OFFSETS}
        height={HAUTEUR}
      />,
    );
    rerender(
      <TokenStage
        doc={LONG}
        playback={DEFAULT_PLAYBACK}
        appearance={DEFAULT_APPEARANCE}
        cursor={{ tokenIndex: 7, fraction: 0 }}
        offsets={OFFSETS}
        height={HAUTEUR}
      />,
    );
    const state = (i: number) =>
      container
        .querySelector(`[data-token='${i}']`)
        ?.getAttribute("data-state");

    expect(state(0)).toBe("spoken");
    expect(state(5)).toBe("spoken");
    expect(state(7)).toBe("current");
    expect(state(8)).toBe("ahead");
  });
});
