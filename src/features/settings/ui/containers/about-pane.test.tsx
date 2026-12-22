// US-041 – La rubrique « À propos » : chaque réponse de la vérification, et l'interrupteur du lancement.

import {
  act,
  cleanup,
  fireEvent,
  render,
  screen,
} from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import * as updates from "@/shared/lib/updates-api";
import { AboutPane } from "./about-pane";

vi.mock("@/shared/lib/updates-api", () => ({
  fetchUpdateState: vi.fn(),
  listenUpdateState: vi.fn(),
  checkForUpdates: vi.fn(),
  fetchStartupCheck: vi.fn(),
  chooseStartupCheck: vi.fn(),
  openUpdatePage: vi.fn(() => Promise.resolve()),
}));

const INSTALLED = "0.2.0";
const NOT_SAVED = "Ce réglage n'a pas pu être enregistré.";

let publish: (state: updates.UpdateState) => void;

async function showAbout() {
  render(<AboutPane />);
  await screen.findByText(INSTALLED);
  await screen.findByRole("switch");
}

function clickCheck() {
  fireEvent.click(
    screen.getByRole("button", { name: "Vérifier les mises à jour" }),
  );
}

describe("AboutPane", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    vi.mocked(updates.fetchUpdateState).mockResolvedValue({
      installed: INSTALLED,
      status: "idle",
    });
    vi.mocked(updates.listenUpdateState).mockImplementation((onChange) => {
      publish = onChange;
      return Promise.resolve(() => {});
    });
    vi.mocked(updates.fetchStartupCheck).mockResolvedValue(true);
  });
  afterEach(cleanup);

  it("dit que Wouzz est à jour après une demande", async () => {
    vi.mocked(updates.checkForUpdates).mockResolvedValue({
      installed: INSTALLED,
      status: "upToDate",
    });
    await showAbout();

    clickCheck();

    expect(await screen.findByText("Wouzz est à jour")).toBeDefined();
  });

  it("annonce la nouvelle version, et son lien ouvre la page de téléchargement", async () => {
    vi.mocked(updates.checkForUpdates).mockResolvedValue({
      installed: INSTALLED,
      status: "available",
      version: "0.3.0",
    });
    await showAbout();

    clickCheck();
    fireEvent.click(
      await screen.findByRole("button", { name: "Version 0.3.0 disponible" }),
    );

    expect(updates.openUpdatePage).toHaveBeenCalledOnce();
  });

  it("explique l'échec d'une demande", async () => {
    vi.mocked(updates.checkForUpdates).mockResolvedValue({
      installed: INSTALLED,
      status: "failed",
    });
    await showAbout();

    clickCheck();

    expect((await screen.findByRole("alert")).textContent).toBe(
      "Impossible de vérifier les mises à jour. Vérifiez votre connexion, puis réessayez.",
    );
  });

  it("garde le résultat du lancement arrivé avant la réponse « en cours »", async () => {
    let answer: (state: updates.UpdateState) => void = () => {};
    vi.mocked(updates.checkForUpdates).mockReturnValue(
      new Promise((resolve) => {
        answer = resolve;
      }),
    );
    await showAbout();

    clickCheck();
    const button = screen.getByRole("button", { name: "Vérification…" });
    expect(button.hasAttribute("disabled")).toBe(true);
    await act(async () => {
      publish({ installed: INSTALLED, status: "upToDate" });
      answer({ installed: INSTALLED, status: "checking" });
    });

    expect(screen.getByText("Wouzz est à jour")).toBeDefined();
  });

  it("remet l'interrupteur à sa vraie valeur si le choix n'est pas enregistré", async () => {
    vi.mocked(updates.chooseStartupCheck).mockRejectedValue(NOT_SAVED);
    await showAbout();

    fireEvent.click(screen.getByRole("switch"));

    expect(updates.chooseStartupCheck).toHaveBeenCalledWith(false);
    expect((await screen.findByRole("alert")).textContent).toBe(NOT_SAVED);
    expect(screen.getByRole("switch").getAttribute("aria-checked")).toBe(
      "true",
    );
  });
});
