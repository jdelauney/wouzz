import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import * as api from "@/shared/lib/export-api";
import { ExportChoiceWindow } from "./export-choice";

vi.mock("@/shared/lib/export-api", () => ({
  fetchExportChoice: vi.fn(),
  answerExportChoice: vi.fn(() => Promise.resolve()),
}));
vi.mock("@/shared/lib/recording-api", () => ({
  notifyWindowReady: vi.fn(() => Promise.resolve()),
}));

const PROFILES = ["youtube", "archive"].map((id) => ({
  id,
  label: id === "youtube" ? "YouTube" : "Archive",
  usage: `Usage ${id}`,
  effect: `Effet ${id}`,
}));

async function showChoice(hasSubtitled: boolean) {
  vi.mocked(api.fetchExportChoice).mockResolvedValue({
    profiles: PROFILES,
    selected: "archive",
    hasSubtitled,
  });
  render(<ExportChoiceWindow />);
  await screen.findByRole("dialog");
}

describe("ExportChoiceWindow", () => {
  beforeEach(() => vi.clearAllMocks());
  afterEach(cleanup);

  it("dernier profil présélectionné, sans choix de vidéo s'il n'y a pas de version sous-titrée", async () => {
    await showChoice(false);

    const archive = screen.getByRole("radio", { name: "Archive" });
    expect((archive as HTMLInputElement).checked).toBe(true);
    expect(document.activeElement).toBe(archive);
    expect(
      screen.queryByRole("radio", { name: "Version sous-titrée" }),
    ).toBeNull();
  });

  it("« Exporter » envoie seulement l'identifiant du profil et la vidéo choisie", async () => {
    await showChoice(true);

    fireEvent.click(screen.getByRole("radio", { name: "YouTube" }));
    fireEvent.click(screen.getByRole("radio", { name: "Version sous-titrée" }));
    fireEvent.click(screen.getByRole("button", { name: "Exporter" }));

    expect(api.answerExportChoice).toHaveBeenCalledExactlyOnceWith({
      profile: "youtube",
      source: "subtitled",
    });
  });

  it("Échap referme le choix sans rien exporter", async () => {
    await showChoice(true);

    fireEvent.keyDown(window, { key: "Escape" });

    expect(api.answerExportChoice).toHaveBeenCalledExactlyOnceWith(null);
  });
});
