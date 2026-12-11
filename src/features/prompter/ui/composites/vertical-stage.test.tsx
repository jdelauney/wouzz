// @vitest-environment jsdom

import { cleanup, render } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import {
  neutralPlayback,
  VerticalLayers,
} from "@/features/prompter/ui/composites/vertical-stage";
import { DEFAULT_PROMPTER_PREFERENCES } from "@/shared/lib/prompter-preferences-api";

// Sans `globals`, Testing Library ne nettoie pas seul le DOM entre deux tests.
afterEach(() => cleanup());

const DEFAULT_APPEARANCE = DEFAULT_PROMPTER_PREFERENCES.appearance;
const DEFAULT_PLAYBACK = DEFAULT_PROMPTER_PREFERENCES.playback;

/** jsdom normalise toute couleur de fond en `rgb(r, g, b)`. */
function hexEnRgb(hex: string): string {
  const n = hex.replace("#", "");
  const [r, g, b] = [0, 2, 4].map((i) => parseInt(n.slice(i, i + 2), 16));
  return `rgb(${r}, ${g}, ${b})`;
}

function renderStage(playback = DEFAULT_PLAYBACK) {
  return render(
    <VerticalLayers playback={playback} appearance={DEFAULT_APPEARANCE} />,
  );
}

describe("VerticalLayers", () => {
  it("pose les trois calques", () => {
    const { container } = renderStage();

    expect(container.querySelector("[data-layer='read']")).not.toBeNull();
    expect(container.querySelector("[data-layer='band']")).not.toBeNull();
    expect(container.querySelector("[data-layer='ahead']")).not.toBeNull();
  });

  it("applique couleur, opacité et mode de fusion de chaque calque", () => {
    const { container } = renderStage();
    const calques = DEFAULT_PLAYBACK.verticalLayers;

    // Les trois calques, pas seulement le bandeau : intervertir `read` et
    // `ahead` dans les appels passerait autrement inaperçu.
    for (const nom of ["read", "band", "ahead"] as const) {
      const el = container.querySelector(
        `[data-layer='${nom}']`,
      ) as HTMLElement;
      const attendu = calques[nom];

      expect(el.style.mixBlendMode).toBe(attendu.blendMode);
      expect(el.style.opacity).toBe(String(attendu.opacity));
      // Couleur exacte, pas seulement « non vide » : une couleur fausse
      // satisferait un `not.toBe("")`.
      expect(el.style.backgroundColor).toBe(hexEnRgb(attendu.color));
    }
  });

  it("termine le bandeau SUR la ligne de repère, jamais à cheval dessus", () => {
    // 70 et non 50 : la valeur par défaut est 50, donc une position codée en
    // dur passerait ce test sans jamais lire la prop.
    const appearance = {
      ...DEFAULT_APPEARANCE,
      cueLine: { visible: true, position: 70 },
    };
    const { container } = render(
      <VerticalLayers playback={DEFAULT_PLAYBACK} appearance={appearance} />,
    );

    const band = container.querySelector("[data-layer='band']") as HTMLElement;
    const read = container.querySelector("[data-layer='read']") as HTMLElement;
    const ahead = container.querySelector(
      "[data-layer='ahead']",
    ) as HTMLElement;
    const hauteur = DEFAULT_PLAYBACK.verticalLayers.band.height;

    // Le bandeau couvre la ligne EN COURS, qui est posée juste au-dessus du
    // repère. Centré sur le repère, il mordait sur les lignes à venir.
    expect(band.style.top).toBe(`${70 - hauteur}%`);
    expect(band.style.height).toBe(`${hauteur}%`);
    // Le calque lu descend exactement jusqu'au haut du bandeau : ils partagent
    // la frontière, c'est ce qui produit la coupure nette dans les lettres.
    expect(read.style.height).toBe(`${70 - hauteur}%`);
    // Et le à-venir commence pile au repère : les trois pincent 100 %.
    expect(ahead.style.height).toBe(`${100 - 70}%`);
  });

  it("garde la zone à venir visible par défaut", () => {
    // Laissée transparente, elle rendait le bandeau indiscernable du reste :
    // la zone de lecture semblait descendre jusqu'en bas de la fenêtre, et
    // « zone à venir » n'existait tout simplement pas à l'écran.
    const { container } = renderStage();
    const ahead = container.querySelector(
      "[data-layer='ahead']",
    ) as HTMLElement;
    const read = container.querySelector("[data-layer='read']") as HTMLElement;

    expect(Number(ahead.style.opacity)).toBeGreaterThan(0);
    // Et le lu reste plus assombri que le à-venir, sinon les deux zones
    // s'échangent leur sens.
    expect(Number(read.style.opacity)).toBeGreaterThan(
      Number(ahead.style.opacity),
    );
  });

  it("garde des hauteurs valides sur un repère extrême", () => {
    const appearance = {
      ...DEFAULT_APPEARANCE,
      cueLine: { visible: true, position: 0 },
    };
    const playback = {
      ...DEFAULT_PLAYBACK,
      verticalLayers: {
        ...DEFAULT_PLAYBACK.verticalLayers,
        band: { ...DEFAULT_PLAYBACK.verticalLayers.band, height: 100 },
      },
    };
    const { container } = render(
      <VerticalLayers playback={playback} appearance={appearance} />,
    );

    // Sans bornage, le calque lu obtiendrait « -50% » : une hauteur négative
    // est invalide et le navigateur jette la déclaration en silence.
    const read = container.querySelector("[data-layer='read']") as HTMLElement;
    expect(read.style.height).toBe("0%");
  });

  it("laisse passer les clics à travers les calques", () => {
    const { container } = renderStage();
    const band = container.querySelector("[data-layer='band']") as HTMLElement;

    expect(band.style.pointerEvents).toBe("none");
  });

  it("laisse le texte dans sa couleur : les trois états de mot sont neutralisés", () => {
    const neutre = neutralPlayback(DEFAULT_PLAYBACK, DEFAULT_APPEARANCE);

    expect(neutre.tokenColors).toEqual({
      spoken: DEFAULT_APPEARANCE.textColor,
      current: DEFAULT_APPEARANCE.textColor,
      ahead: DEFAULT_APPEARANCE.textColor,
    });
    expect(neutre.highlight.enabled).toBe(false);
  });
});
