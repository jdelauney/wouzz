import {
  cleanup,
  fireEvent,
  render,
  screen,
  waitFor,
} from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { FinishedVideo } from "@/shared/lib/finish-api";
import * as api from "@/shared/lib/finish-api";
import { Finish } from "./finish";

vi.mock("@/shared/lib/finish-api", () => ({
  fetchFinishedVideo: vi.fn(),
  listenVideoReady: vi.fn(() => Promise.resolve(() => {})),
  openFinishedVideo: vi.fn(() => Promise.resolve()),
  revealFinishedVideo: vi.fn(() => Promise.resolve()),
  openVideosFolder: vi.fn(() => Promise.resolve()),
  closeFinish: vi.fn(() => Promise.resolve()),
}));
vi.mock("@/shared/lib/recording-api", () => ({
  notifyWindowReady: vi.fn(() => Promise.resolve()),
}));

const READY: FinishedVideo = {
  name: "2026-12-06 14-32",
  fileName: "2026-12-06 14-32.mp4",
  duration: "4 min 12 s",
  state: "ready",
};

async function showVideo(video: FinishedVideo) {
  vi.mocked(api.fetchFinishedVideo).mockResolvedValue(video);
  render(<Finish />);
  await screen.findByText("Nom de la vidéo");
}

describe("Finish", () => {
  beforeEach(() => vi.clearAllMocks());
  afterEach(cleanup);

  it("vidéo prête : nom, durée, « Ouvrir » et « Afficher dans le dossier » agissent", async () => {
    await showVideo(READY);

    expect(screen.getByText("2026-12-06 14-32")).toBeDefined();
    expect(screen.getByText("4 min 12 s")).toBeDefined();
    fireEvent.click(screen.getByRole("button", { name: "Ouvrir" }));
    expect(api.openFinishedVideo).toHaveBeenCalledOnce();
    // Les boutons attendent la fin de l'action en cours avant de repartir.
    const reveal = screen.getByRole("button", {
      name: "Afficher dans le dossier",
    });
    await waitFor(() =>
      expect((reveal as HTMLButtonElement).disabled).toBe(false),
    );
    fireEvent.click(reveal);
    expect(api.revealFinishedVideo).toHaveBeenCalledOnce();
  });

  it("finalisation : le message est là, les boutons d'action sont inactifs", async () => {
    await showVideo({ ...READY, state: "finalizing" });

    expect(screen.getByText(/Finalisation de la vidéo/)).toBeDefined();
    const open = screen.getByRole("button", { name: "Ouvrir" });
    expect((open as HTMLButtonElement).disabled).toBe(true);
    const fermer = screen.getByRole("button", { name: /^Fermer\s*Échap$/ });
    expect((fermer as HTMLButtonElement).disabled).toBe(false);
  });

  it("vidéo introuvable : le dit, ne propose que le dossier", async () => {
    await showVideo({ ...READY, state: "missing" });

    expect(screen.getByText("Vidéo introuvable")).toBeDefined();
    expect(screen.queryByRole("button", { name: "Ouvrir" })).toBeNull();
    fireEvent.click(screen.getByRole("button", { name: /^Ouvrir le dossier/ }));
    expect(api.openVideosFolder).toHaveBeenCalledOnce();
  });

  it("Échap ferme la fenêtre", async () => {
    await showVideo(READY);

    fireEvent.keyDown(window, { key: "Escape" });
    expect(api.closeFinish).toHaveBeenCalledOnce();
  });
});
