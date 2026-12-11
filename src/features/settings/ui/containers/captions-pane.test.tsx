import {
  cleanup,
  fireEvent,
  render,
  screen,
  waitFor,
} from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import * as api from "@/shared/lib/settings-api";
import { CaptionsPane } from "./captions-pane";

vi.mock("@/shared/lib/settings-api", async (importOriginal) => ({
  ...(await importOriginal<typeof api>()),
  fetchCaptionStyle: vi.fn(),
  saveCaptionStyle: vi.fn(),
}));

// Radix mesure la poignée du curseur avec ResizeObserver, absent de jsdom.
class ResizeObserverStub {
  observe() {}
  unobserve() {}
  disconnect() {}
}
vi.stubGlobal("ResizeObserver", ResizeObserverStub);

const STYLE: api.CaptionStyle = {
  font: "Segoe UI",
  size: 54,
  text_color: "blanc",
  background: "noir",
  background_opacity: 70,
};
const PALETTE = [{ id: "blanc", label: "Blanc", hex: "#ffffff" }];

async function showPane() {
  vi.mocked(api.fetchCaptionStyle).mockResolvedValue(STYLE);
  vi.mocked(api.saveCaptionStyle).mockImplementation((style) =>
    Promise.resolve(style),
  );
  render(<CaptionsPane palette={PALETTE} />);
  return screen.findByRole("combobox", { name: "Taille" });
}

describe("rubrique Sous-titres : taille en pixels", () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });
  afterEach(cleanup);

  it("n'a plus de bouton de taille : un champ combiné en px, avec toute la liste", async () => {
    const size = await showPane();

    expect(screen.queryByRole("radio", { name: "Grande" })).toBeNull();
    expect((size as HTMLInputElement).value).toBe("54");
    fireEvent.click(size);
    expect(screen.getAllByRole("option")).toHaveLength(11);
  });

  it("une taille tapée est gardée à Entrée", async () => {
    const size = await showPane();

    fireEvent.change(size, { target: { value: "90" } });
    expect(api.saveCaptionStyle).not.toHaveBeenCalled();
    fireEvent.keyDown(size, { key: "Enter" });

    await waitFor(() =>
      expect(api.saveCaptionStyle).toHaveBeenCalledWith({ ...STYLE, size: 90 }),
    );
  });

  it("une taille hors bornes dit « Entre 24 et 120 px » et garde l'ancienne", async () => {
    const size = await showPane();

    fireEvent.change(size, { target: { value: "130" } });
    fireEvent.blur(size);

    expect((await screen.findByRole("alert")).textContent).toBe(
      "Entre 24 et 120 px",
    );
    expect(api.saveCaptionStyle).not.toHaveBeenCalled();
    expect((size as HTMLInputElement).value).toBe("54");
  });
});
