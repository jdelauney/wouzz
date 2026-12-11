// @vitest-environment jsdom

import { cleanup, render } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
  readingAnchor,
  viewportHeight,
} from "@/features/prompter/domain/geometry";
import { parse } from "@/features/prompter/domain/markdown-parse";
import { Teleprompter } from "@/features/prompter/ui/composites/teleprompter";
import { DEFAULT_PROMPTER_PREFERENCES } from "@/shared/lib/prompter-preferences-api";

// Sans `globals`, Testing Library ne nettoie pas seul le DOM entre deux tests.
afterEach(() => cleanup());

const DEFAULT_APPEARANCE = DEFAULT_PROMPTER_PREFERENCES.appearance;
const DEFAULT_PLAYBACK = DEFAULT_PROMPTER_PREFERENCES.playback;

/** Trois blocs de deux mots : les tokens 0-1, 2-3 et 4-5. */
const DOC = parse("un deux\n\ntrois quatre\n\ncinq six");

/** La hauteur de lecture demandée par les réglages d'origine : la place suffit. */
const HAUTEUR = viewportHeight(DEFAULT_APPEARANCE);

/** Hauteur simulée d'une ligne de texte. */
const PAS = 40;

/**
 * Le contenu s'ouvre sur un blanc de la hauteur de l'ancre, pour que le premier
 * mot puisse se poser sur la ligne de lecture. La simulation doit le refléter,
 * sinon elle décrit une page que le rendu ne produit pas.
 */
const AMORCE = readingAnchor(DEFAULT_APPEARANCE, HAUTEUR);

/**
 * jsdom ne fait aucune mise en page. Plutôt que de laisser toutes les mesures à
 * zéro — ce qui rendrait n'importe quelle implémentation « verte » — on simule
 * une page où chaque token occupe sa propre ligne, et on reproduit les DEUX
 * sémantiques du navigateur :
 *
 * - `getBoundingClientRect().top` est absolu dans la page ;
 * - `offsetTop` est relatif à l'ancêtre POSITIONNÉ le plus proche.
 *
 * C'est cet écart qui fait le défaut : au surlignage de bloc, le conteneur du
 * surligneur est positionné et devient l'`offsetParent` des tokens qu'il
 * enveloppe.
 */
function topSimule(el: Element): number {
  const propre = el.getAttribute?.("data-token");
  if (propre !== null && propre !== undefined)
    return AMORCE + Number(propre) * PAS;

  // Le conteneur de contenu commence à l'amorce, donc AU-DESSUS du premier mot.
  if (el.querySelector?.("[data-role='lead']")) return 0;

  const premier = el.querySelector?.("[data-token]");
  if (premier) return AMORCE + Number(premier.getAttribute("data-token")) * PAS;
  return 0;
}

function ancetrePositionne(el: HTMLElement): HTMLElement | null {
  let parent = el.parentElement;
  while (parent) {
    const classes = parent.className ?? "";
    if (/\b(relative|absolute|fixed)\b/.test(classes)) return parent;
    parent = parent.parentElement;
  }
  return null;
}

function installFakeLayout() {
  vi.spyOn(HTMLElement.prototype, "offsetTop", "get").mockImplementation(
    function (this: HTMLElement) {
      const parent = ancetrePositionne(this);
      return topSimule(this) - (parent ? topSimule(parent) : 0);
    },
  );

  vi.spyOn(HTMLElement.prototype, "getBoundingClientRect").mockImplementation(
    function (this: HTMLElement) {
      const top = topSimule(this);
      return {
        top,
        y: top,
        bottom: top + PAS,
        height: PAS,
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
      observe() {}
      unobserve() {}
      disconnect() {}
    },
  );
}

function rendre(
  highlight: (typeof DEFAULT_PLAYBACK)["highlight"],
  tokenIndex = 4,
) {
  return render(
    <Teleprompter
      doc={DOC}
      appearance={DEFAULT_APPEARANCE}
      // Le rendu par calques neutralise le surligneur : c'est le rendu par
      // tokens qui expose le défaut.
      playback={{ ...DEFAULT_PLAYBACK, granularity: "word", highlight }}
      cursor={{ tokenIndex, fraction: 0 }}
    />,
  );
}

const translation = (c: HTMLElement) =>
  (c.querySelector("[data-role='scroller']") as HTMLElement).style.transform;

describe("mesure des décalages de tokens", () => {
  beforeEach(() => {
    installFakeLayout();
  });

  afterEach(() => {
    vi.restoreAllMocks();
    vi.unstubAllGlobals();
  });

  // Le token 4 est à 4 pas sous l'amorce, et l'amorce est justement l'ancre :
  // le contenu doit donc remonter exactement de ces 4 pas.
  const ATTENDU = `translate3d(0px, -${4 * PAS}px, 0px)`;

  it("laisse le premier mot posé sur la ligne de lecture, sans rien translater", () => {
    // C'est l'amorce qui rend cela possible. Sans elle, le document commence
    // collé en haut du cadre et la ligne de lecture ne rencontre le texte
    // qu'après plusieurs lignes — les calques du mode ligne ne correspondaient
    // alors à rien au démarrage.
    const { container } = rendre(DEFAULT_PLAYBACK.highlight, 0);

    expect(translation(container)).toBe("translate3d(0px, 0px, 0px)");
  });

  it("amène le mot courant sur le repère, portée « mot »", () => {
    const { container } = rendre({
      ...DEFAULT_PLAYBACK.highlight,
      enabled: true,
      scope: "word",
    });

    expect(translation(container)).toBe(ATTENDU);
  });

  it("amène le mot courant sur le repère, portée « bloc »", () => {
    // Au surlignage de bloc, le surligneur enveloppe les spans porteurs de la
    // ref de mesure. Mesurés par `offsetTop`, leurs décalages s'effondrent vers
    // zéro et le prompteur remonte au début du script à chaque bloc.
    const { container } = rendre({
      ...DEFAULT_PLAYBACK.highlight,
      enabled: true,
      scope: "line",
    });

    expect(translation(container)).toBe(ATTENDU);
  });

  // Un troisième cas « sans surligneur » a été retiré plutôt que gardé.
  //
  // Il passait aussi bien avec `offsetTop` qu'avec les rectangles : sans calque
  // positionné intercalé, l'ancêtre positionné le plus proche est le cadre du
  // prompteur, dont le haut coïncide avec celui du contenu. Le rendre
  // discriminant aurait demandé de simuler une mise en page où les deux
  // divergent, c'est-à-dire une page qui n'existe pas.
  //
  // Le contrat « relatif au conteneur de contenu » est tenu, mais ailleurs et
  // honnêtement : `useTokenOffsets.test.tsx` donne au conteneur et aux spans des
  // positions distinctes, et ce test-là tombe bien quand on revient à
  // `offsetTop`.
});
