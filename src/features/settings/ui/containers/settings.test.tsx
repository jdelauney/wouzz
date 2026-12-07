import {
  act,
  cleanup,
  fireEvent,
  render,
  screen,
} from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { CATEGORIES } from "@/features/settings/ui/categories";
import * as api from "@/shared/lib/settings-api";
import { Settings } from "./settings";

vi.mock("@/shared/lib/settings-api", () => ({
  fetchSettingsState: vi.fn(),
  listenSettingsState: vi.fn(),
  closeSettings: vi.fn(() => Promise.resolve()),
}));
vi.mock("@/shared/lib/recording-api", () => ({
  notifyWindowReady: vi.fn(() => Promise.resolve()),
}));

let pushState: (state: api.SettingsState) => void;

async function showSettings(isRecording: boolean) {
  vi.mocked(api.fetchSettingsState).mockResolvedValue({ isRecording });
  vi.mocked(api.listenSettingsState).mockImplementation((onChange) => {
    pushState = onChange;
    return Promise.resolve(() => {});
  });
  render(<Settings />);
  await screen.findByRole("navigation", { name: "Rubriques des Réglages" });
}

const EXPECTED_TITLES = [
  "Anneau",
  "Effets de clic",
  "Affichage des touches",
  "Projecteur",
  "Zoom",
  "Annotations",
  "Bulle caméra",
  "Enregistrement",
];

describe("Settings", () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });
  afterEach(cleanup);

  it("la barre latérale montre les huit rubriques, « Anneau » ouverte, et la ligne d'état", async () => {
    await showSettings(false);

    const items = screen.getAllByRole("button", {
      name: new RegExp(`^(${EXPECTED_TITLES.join("|")})$`),
    });
    expect(items.map((item) => item.textContent)).toEqual(EXPECTED_TITLES);
    expect(CATEGORIES).toHaveLength(8);
    expect(
      screen
        .getByRole("button", { name: "Anneau" })
        .getAttribute("aria-current"),
    ).toBe("true");
    expect(screen.getByRole("heading", { name: "Anneau" })).toBeDefined();
    expect(screen.getByText("Wouzz est actif")).toBeDefined();
  });

  it("un clic ouvre la rubrique choisie", async () => {
    await showSettings(false);

    fireEvent.click(screen.getByRole("button", { name: "Projecteur" }));

    expect(screen.getByRole("heading", { name: "Projecteur" })).toBeDefined();
    expect(screen.queryByRole("heading", { name: "Anneau" })).toBeNull();
    expect(
      screen
        .getByRole("button", { name: "Projecteur" })
        .getAttribute("aria-current"),
    ).toBe("true");
  });

  it("les flèches, Début et Fin changent de rubrique en emportant le focus", async () => {
    await showSettings(false);
    const press = (name: string, key: string) =>
      fireEvent.keyDown(screen.getByRole("button", { name }), { key });

    press("Anneau", "ArrowDown");
    expect(
      screen.getByRole("heading", { name: "Effets de clic" }),
    ).toBeDefined();
    expect(document.activeElement).toBe(
      screen.getByRole("button", { name: "Effets de clic" }),
    );

    // Au-delà de la première rubrique, on reboucle sur la dernière.
    press("Effets de clic", "ArrowUp");
    press("Anneau", "ArrowUp");
    expect(
      screen.getByRole("heading", { name: "Enregistrement" }),
    ).toBeDefined();

    press("Enregistrement", "Home");
    expect(screen.getByRole("heading", { name: "Anneau" })).toBeDefined();
    press("Anneau", "End");
    expect(
      screen.getByRole("heading", { name: "Enregistrement" }),
    ).toBeDefined();
  });

  it("Tab atteint chaque rubrique : aucune n'est exclue de l'ordre du clavier", async () => {
    await showSettings(false);

    const items = EXPECTED_TITLES.map((name) =>
      screen.getByRole("button", { name }),
    );

    expect(items.every((item) => item.tabIndex === 0)).toBe(true);
  });

  it("pendant un enregistrement, la page dit d'arrêter avant de régler, et revient à l'arrêt", async () => {
    await showSettings(true);

    expect(
      screen.getByText("Arrêtez l'enregistrement pour régler les effets"),
    ).toBeDefined();
    expect(screen.queryByRole("heading", { name: "Anneau" })).toBeNull();

    act(() => pushState({ isRecording: false }));

    expect(screen.getByRole("heading", { name: "Anneau" })).toBeDefined();
  });

  it("Échap ferme la fenêtre", async () => {
    await showSettings(false);

    fireEvent.keyDown(window, { key: "Escape" });

    expect(api.closeSettings).toHaveBeenCalled();
  });
});
