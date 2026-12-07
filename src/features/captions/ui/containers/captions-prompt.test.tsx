import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import * as api from "@/shared/lib/captions-prompt-api";
import { CaptionsPromptWindow } from "./captions-prompt";

vi.mock("@/shared/lib/captions-prompt-api", () => ({
  fetchCaptionsPromptState: vi.fn(),
  answerCaptionsPrompt: vi.fn(() => Promise.resolve()),
}));
vi.mock("@/shared/lib/recording-api", () => ({
  notifyWindowReady: vi.fn(() => Promise.resolve()),
}));

async function showPrompt(hasPcSound: boolean) {
  vi.mocked(api.fetchCaptionsPromptState).mockResolvedValue({ hasPcSound });
  render(<CaptionsPromptWindow />);
  await screen.findByRole("alertdialog");
}

describe("CaptionsPromptWindow", () => {
  beforeEach(() => vi.clearAllMocks());
  afterEach(cleanup);

  it("propose de générer d'abord, « Générer les sous-titres » prend le focus", async () => {
    await showPrompt(false);

    expect(
      screen.getByText(/Cette vidéo n'a pas encore de sous-titres/),
    ).toBeDefined();
    expect(screen.queryByRole("note")).toBeNull();
    const generate = screen.getByRole("button", {
      name: "Générer les sous-titres",
    });
    expect(document.activeElement).toBe(generate);

    fireEvent.click(generate);
    expect(api.answerCaptionsPrompt).toHaveBeenCalledWith(true);
  });

  it("prévient quand le son du PC a été enregistré", async () => {
    await showPrompt(true);

    expect(screen.getByRole("note").textContent).toContain("son du PC");
  });

  it("« Annuler » et Échap répondent non, une seule fois", async () => {
    await showPrompt(false);

    fireEvent.click(screen.getByRole("button", { name: "Annuler" }));
    fireEvent.keyDown(window, { key: "Escape" });

    expect(api.answerCaptionsPrompt).toHaveBeenCalledOnce();
    expect(api.answerCaptionsPrompt).toHaveBeenCalledWith(false);
  });
});
