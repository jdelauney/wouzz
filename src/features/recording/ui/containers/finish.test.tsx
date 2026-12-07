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
import { notifyWindowReady } from "@/shared/lib/recording-api";
import { Finish } from "./finish";

vi.mock("@/shared/lib/finish-api", () => ({
  fetchFinishedVideo: vi.fn(),
  listenVideoReady: vi.fn(() => Promise.resolve(() => {})),
  fetchCaptionStatus: vi.fn(() => Promise.resolve(null)),
  listenCaptionStatus: vi.fn(() => Promise.resolve(() => {})),
  cancelCaptions: vi.fn(() => Promise.resolve()),
  openFinishedVideo: vi.fn(() => Promise.resolve()),
  revealFinishedVideo: vi.fn(() => Promise.resolve()),
  openVideosFolder: vi.fn(() => Promise.resolve()),
  renameFinishedVideo: vi.fn(),
  closeFinish: vi.fn(() => Promise.resolve()),
  fitFinishWindow: vi.fn(() => Promise.resolve()),
}));
vi.mock("@/shared/lib/recording-api", () => ({
  notifyWindowReady: vi.fn(() => Promise.resolve()),
}));

// jsdom ne mesure rien : l'observateur de taille de la carte annonce une mesure dès qu'on l'observe.
class FakeResizeObserver {
  constructor(private readonly onResize: () => void) {}
  observe() {
    this.onResize();
  }
  disconnect() {}
}
vi.stubGlobal("ResizeObserver", FakeResizeObserver);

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

    expect(screen.getByDisplayValue("2026-12-06 14-32")).toBeDefined();
    expect(screen.getByText("4 min 12 s")).toBeDefined();
    fireEvent.click(screen.getByRole("button", { name: "Ouvrir" }));
    await waitFor(() => expect(api.openFinishedVideo).toHaveBeenCalledOnce());
    // Les boutons attendent la fin de l'action en cours avant de repartir.
    const reveal = screen.getByRole("button", {
      name: "Afficher dans le dossier",
    });
    await waitFor(() =>
      expect((reveal as HTMLButtonElement).disabled).toBe(false),
    );
    fireEvent.click(reveal);
    await waitFor(() => expect(api.revealFinishedVideo).toHaveBeenCalledOnce());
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
    // La durée et le dossier restent visibles (maquette).
    expect(screen.getByText("4 min 12 s")).toBeDefined();
    expect(screen.getByText("Vidéos\\Wouzz")).toBeDefined();
    expect(screen.queryByRole("button", { name: "Ouvrir" })).toBeNull();
    fireEvent.click(screen.getByRole("button", { name: /^Ouvrir le dossier/ }));
    await waitFor(() => expect(api.openVideosFolder).toHaveBeenCalledOnce());
  });

  it("la fenêtre prend la hauteur de la carte, puis prévient le cœur qu'elle est prête", async () => {
    await showVideo(READY);

    await waitFor(() => expect(notifyWindowReady).toHaveBeenCalledOnce());
    expect(api.fitFinishWindow).toHaveBeenCalled();
    const [fitOrder] = vi.mocked(api.fitFinishWindow).mock.invocationCallOrder;
    const [readyOrder] = vi.mocked(notifyWindowReady).mock.invocationCallOrder;
    expect(fitOrder).toBeLessThan(readyOrder);
  });

  it("la mise à la hauteur échoue : la fenêtre est quand même annoncée prête", async () => {
    vi.spyOn(console, "error").mockImplementation(() => undefined);
    vi.mocked(api.fitFinishWindow).mockRejectedValueOnce("échec");
    await showVideo(READY);

    await waitFor(() => expect(notifyWindowReady).toHaveBeenCalledOnce());
  });

  it("« Ouvrir » cliqué pendant un renommage attend son résultat et ne se perd pas", async () => {
    await showVideo(READY);
    let finishRename: (video: FinishedVideo) => void = () => {};
    vi.mocked(api.renameFinishedVideo).mockReturnValue(
      new Promise((resolve) => {
        finishRename = resolve;
      }),
    );
    const field = screen.getByLabelText("Nom de la vidéo");
    fireEvent.change(field, { target: { value: "Autre" } });
    fireEvent.blur(field);

    fireEvent.click(screen.getByRole("button", { name: "Ouvrir" }));
    expect(api.openFinishedVideo).not.toHaveBeenCalled();
    finishRename({ ...READY, name: "Autre", fileName: "Autre.mp4" });

    await waitFor(() => expect(api.openFinishedVideo).toHaveBeenCalledOnce());
  });

  it("Échap ferme la fenêtre", async () => {
    await showVideo(READY);

    fireEvent.keyDown(window, { key: "Escape" });
    expect(api.closeFinish).toHaveBeenCalledOnce();
  });

  it("vidéo prête : le nom est dans un champ, sélectionné à l'ouverture", async () => {
    await showVideo(READY);

    const field = screen.getByLabelText("Nom de la vidéo") as HTMLInputElement;
    expect(field.value).toBe("2026-12-06 14-32");
    await waitFor(() => expect(document.activeElement).toBe(field));
    expect(field.selectionStart).toBe(0);
    expect(field.selectionEnd).toBe(field.value.length);
    expect(screen.getByText(".mp4")).toBeDefined();
  });

  it("Entrée renomme, le retour « Renommée » s'affiche et le focus passe sur « Ouvrir »", async () => {
    await showVideo(READY);
    vi.mocked(api.renameFinishedVideo).mockResolvedValue({
      ...READY,
      name: "TCD – épisode 1",
      fileName: "TCD – épisode 1.mp4",
    });

    const field = screen.getByLabelText("Nom de la vidéo");
    fireEvent.change(field, { target: { value: "TCD – épisode 1" } });
    fireEvent.submit(field);

    expect(api.renameFinishedVideo).toHaveBeenCalledWith("TCD – épisode 1");
    await screen.findByText("Renommée : TCD – épisode 1.mp4");
    const open = screen.getByRole("button", { name: "Ouvrir" });
    await waitFor(() => expect(document.activeElement).toBe(open));
  });

  it("nom refusé : la raison s'affiche sous le champ, le texte tapé reste, l'ancien nom est rappelé", async () => {
    await showVideo(READY);
    vi.mocked(api.renameFinishedVideo).mockRejectedValue(
      "Le caractère « : » est interdit dans un nom de vidéo.",
    );

    const field = screen.getByLabelText("Nom de la vidéo") as HTMLInputElement;
    fireEvent.change(field, { target: { value: "TCD : épisode 1" } });
    fireEvent.submit(field);

    await screen.findByText(/« : » est interdit/);
    expect(screen.getByText("2026-12-06 14-32.mp4")).toBeDefined();
    expect(field.value).toBe("TCD : épisode 1");
    expect(field.getAttribute("aria-invalid")).toBe("true");
    expect(field.getAttribute("aria-describedby")).toContain(
      "video-name-feedback",
    );
    await waitFor(() => expect(document.activeElement).toBe(field));
  });

  it("perdre le focus renomme seulement si le nom a changé", async () => {
    await showVideo(READY);
    vi.mocked(api.renameFinishedVideo).mockResolvedValue({
      ...READY,
      name: "Autre",
      fileName: "Autre.mp4",
    });
    const field = screen.getByLabelText("Nom de la vidéo");

    fireEvent.blur(field);
    expect(api.renameFinishedVideo).not.toHaveBeenCalled();

    fireEvent.change(field, { target: { value: "Autre" } });
    fireEvent.blur(field);
    expect(api.renameFinishedVideo).toHaveBeenCalledWith("Autre");
    await screen.findByText("Renommée : Autre.mp4");
  });

  it("finalisation ou introuvable : le champ et « Renommer » sont inactifs", async () => {
    await showVideo({ ...READY, state: "finalizing" });
    const field = screen.getByLabelText("Nom de la vidéo") as HTMLInputElement;
    expect(field.disabled).toBe(true);
    const rename = screen.getByRole("button", { name: "Renommer" });
    expect((rename as HTMLButtonElement).disabled).toBe(true);
  });
});
