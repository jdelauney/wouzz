import {
  act,
  cleanup,
  fireEvent,
  render,
  screen,
  waitFor,
} from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import * as api from "@/shared/lib/export-api";
import { ExportChoiceWindow } from "./export-choice";

vi.mock("@/shared/lib/export-api", () => ({
  fetchExportChoice: vi.fn(),
  answerExportChoice: vi.fn(() => Promise.resolve()),
  listenExportToolState: vi.fn(() => Promise.resolve(() => {})),
  startExportToolDownload: vi.fn(() => Promise.resolve()),
  openExportToolSources: vi.fn(() => Promise.resolve()),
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
    tool: null,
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
    // Le focus se pose juste après l'affichage : on l'attend.
    await waitFor(() => expect(document.activeElement).toBe(archive));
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

  it("sans outil : l'annonce cite FFmpeg, sa licence et sa taille, rien ne part avant « Télécharger »", async () => {
    await showChoice(false);
    const onChange = vi.mocked(api.listenExportToolState).mock.calls[0]?.[0];

    fireEvent.click(screen.getByRole("button", { name: "Exporter" }));
    act(() =>
      onChange?.({
        phase: "announce",
        percent: 0,
        problem: null,
        sizeMegabytes: 120,
      }),
    );

    const dialog = screen.getByRole("alertdialog");
    for (const word of ["FFmpeg 9.1", "GPL v3", "gyan.dev", "120 Mo"]) {
      expect(dialog.textContent).toContain(word);
    }
    expect(api.startExportToolDownload).not.toHaveBeenCalled();

    fireEvent.click(
      screen.getByRole("button", { name: "Voir le code source de FFmpeg" }),
    );
    expect(api.openExportToolSources).toHaveBeenCalledOnce();
    fireEvent.click(screen.getByRole("button", { name: "Télécharger" }));
    expect(api.startExportToolDownload).toHaveBeenCalledOnce();

    // Annuler reste possible après la réponse « Exporter ».
    fireEvent.keyDown(window, { key: "Escape" });
    expect(api.answerExportChoice).toHaveBeenLastCalledWith(null);
  });

  it("pendant la recherche de l'outil, un message annoncé après un court instant", async () => {
    await showChoice(false);
    vi.useFakeTimers();

    fireEvent.click(screen.getByRole("button", { name: "Exporter" }));
    expect(screen.getByRole("status").textContent).toBe("");
    act(() => vi.advanceTimersByTime(300));

    expect(screen.getByRole("status").textContent).toBe(
      "Recherche de l'outil d'export…",
    );
    vi.useRealTimers();
  });

  it("Échap referme le choix sans rien exporter", async () => {
    await showChoice(true);

    fireEvent.keyDown(window, { key: "Escape" });

    expect(api.answerExportChoice).toHaveBeenCalledExactlyOnceWith(null);
  });
});
