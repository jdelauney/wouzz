import {
  act,
  cleanup,
  fireEvent,
  render,
  screen,
} from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { MicWarningKind } from "@/shared/lib/recording-api";
import * as api from "@/shared/lib/recording-api";
import { MicWarning } from "./mic-warning";

vi.mock("@/shared/lib/recording-api", () => ({
  fetchMicWarningKind: vi.fn(),
  notifyWindowReady: vi.fn(() => Promise.resolve()),
  answerMicWarning: vi.fn(() => Promise.resolve()),
  openMicrophoneSettings: vi.fn(() => Promise.resolve()),
}));

async function showWarning(kind: MicWarningKind) {
  vi.mocked(api.fetchMicWarningKind).mockResolvedValue(kind);
  // `act` attend aussi ce qui suit l'affichage (cœur prévenu, écoute du clavier).
  await act(async () => {
    render(<MicWarning />);
  });
  expect(screen.getByRole("alertdialog")).toBeDefined();
}

describe("MicWarning", () => {
  beforeEach(() => vi.clearAllMocks());
  afterEach(cleanup);

  it("aucun micro : deux choix, « Enregistrer sans voix » prend le focus", async () => {
    await showWarning("no-microphone");

    expect(screen.getByText("Aucun micro trouvé")).toBeDefined();
    expect(screen.queryByText("Ouvrir les paramètres du micro")).toBeNull();
    const primary = screen.getByRole("button", {
      name: "Enregistrer sans voix",
    });
    expect(document.activeElement).toBe(primary);

    fireEvent.click(primary);
    expect(api.answerMicWarning).toHaveBeenCalledWith("record-without-voice");
  });

  it("accès refusé : l'explication propose d'ouvrir les paramètres du micro", async () => {
    await showWarning("access-denied");

    expect(screen.getByText("Windows bloque le micro")).toBeDefined();
    const settings = screen.getByRole("button", {
      name: "Ouvrir les paramètres du micro",
    });
    expect(document.activeElement).toBe(settings);
    expect(screen.getByRole("button", { name: "Annuler" })).toBeDefined();

    fireEvent.click(settings);
    expect(api.openMicrophoneSettings).toHaveBeenCalledOnce();
  });

  it("Échap vaut « Annuler »", async () => {
    await showWarning("no-microphone");

    fireEvent.keyDown(window, { key: "Escape" });
    expect(api.answerMicWarning).toHaveBeenCalledWith("cancel");
  });

  it("prévient le cœur seulement une fois le texte affiché", async () => {
    await showWarning("no-microphone");
    expect(api.notifyWindowReady).toHaveBeenCalled();
  });
});
