import {
  act,
  cleanup,
  fireEvent,
  render,
  screen,
  waitFor,
} from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import * as captionsApi from "@/shared/lib/captions-api";
import type { CaptionStatus, FinishedVideo } from "@/shared/lib/finish-api";
import * as api from "@/shared/lib/finish-api";
import { Finish } from "./finish";

vi.mock("@/shared/lib/finish-api", () => ({
  fetchFinishedVideo: vi.fn(),
  listenVideoReady: vi.fn(() => Promise.resolve(() => {})),
  fetchCaptionStatus: vi.fn(),
  listenCaptionStatus: vi.fn(() => Promise.resolve(() => {})),
  cancelCaptions: vi.fn(() => Promise.resolve()),
  openFinishedVideo: vi.fn(() => Promise.resolve()),
  revealFinishedVideo: vi.fn(() => Promise.resolve()),
  openVideosFolder: vi.fn(() => Promise.resolve()),
  renameFinishedVideo: vi.fn(),
  closeFinish: vi.fn(() => Promise.resolve()),
  fitFinishWindow: vi.fn(() => Promise.resolve()),
}));
vi.mock("@/shared/lib/captions-api", () => ({
  openCaptionsEditor: vi.fn(() => Promise.resolve()),
}));
vi.mock("@/shared/lib/recording-api", () => ({
  notifyWindowReady: vi.fn(() => Promise.resolve()),
}));

class FakeResizeObserver {
  constructor(private readonly onResize: () => void) {}
  observe() {
    this.onResize();
  }
  disconnect() {}
}
vi.stubGlobal("ResizeObserver", FakeResizeObserver);

const READY: FinishedVideo = {
  name: "TCD – épisode 1",
  fileName: "TCD – épisode 1.mp4",
  duration: "8 min 00 s",
  state: "ready",
};

type Announce = (status: CaptionStatus) => void;

// Montre la fenêtre de fin avec l'état des sous-titres lu au chargement ; rend de quoi simuler une
// annonce du cœur.
async function showWith(read: CaptionStatus | null): Promise<Announce> {
  let announce: Announce = () => {};
  vi.mocked(api.fetchFinishedVideo).mockResolvedValue(READY);
  vi.mocked(api.fetchCaptionStatus).mockResolvedValue(read);
  vi.mocked(api.listenCaptionStatus).mockImplementation((onChange) => {
    announce = onChange;
    return Promise.resolve(() => {});
  });
  render(<Finish />);
  await screen.findByText("Nom de la vidéo");
  await waitFor(() => expect(api.fetchCaptionStatus).toHaveBeenCalled());
  return (status) => act(() => announce(status));
}

describe("Finish – sous-titres", () => {
  beforeEach(() => vi.clearAllMocks());
  afterEach(cleanup);

  it("transcription en cours : « Transcription… 45 % » et « Annuler »", async () => {
    await showWith({ kind: "transcribing", percent: 45 });

    await screen.findByText("Transcription… 45 %");
    const bar = screen.getByRole("progressbar");
    expect(bar.getAttribute("aria-valuenow")).toBe("45");
    expect(screen.getByRole("button", { name: "Annuler" })).toBeDefined();
  });

  it("l'avancement suit les annonces du cœur, puis « Sous-titres créés » remplace « Annuler »", async () => {
    const announce = await showWith({ kind: "transcribing", percent: 0 });
    await screen.findByText("Transcription… 0 %");

    announce({ kind: "transcribing", percent: 60 });
    await screen.findByText("Transcription… 60 %");

    announce({ kind: "created" });
    await screen.findByText("Sous-titres créés");
    expect(screen.queryByRole("button", { name: "Annuler" })).toBeNull();
    expect(screen.queryByRole("progressbar")).toBeNull();
  });

  it("« Annuler » demande l'arrêt au cœur", async () => {
    await showWith({ kind: "transcribing", percent: 30 });

    fireEvent.click(await screen.findByRole("button", { name: "Annuler" }));

    expect(api.cancelCaptions).toHaveBeenCalledOnce();
  });

  it("transcription annulée : le dit, sans « Annuler » ni « Sous-titres créés »", async () => {
    const announce = await showWith({ kind: "transcribing", percent: 30 });
    await screen.findByText("Transcription… 30 %");

    announce({ kind: "cancelled" });

    await screen.findByText("Transcription annulée");
    expect(screen.queryByRole("button", { name: "Annuler" })).toBeNull();
    expect(screen.queryByText("Sous-titres créés")).toBeNull();
  });

  it("aucune parole : « Aucune parole détectée », sans « Sous-titres créés »", async () => {
    const announce = await showWith({ kind: "transcribing", percent: 90 });
    await screen.findByText("Transcription… 90 %");

    announce({ kind: "no-speech" });

    await screen.findByText("Aucune parole détectée");
    expect(screen.queryByText("Sous-titres créés")).toBeNull();
    expect(screen.queryByRole("button", { name: "Annuler" })).toBeNull();
  });

  it("transcription ou écriture impossible : message clair, vidéo dite intacte", async () => {
    const announce = await showWith({ kind: "transcribing", percent: 10 });
    await screen.findByText("Transcription… 10 %");

    announce({ kind: "write-failed" });

    const alert = await screen.findByRole("alert");
    expect(alert.textContent).toContain("disque plein");
    expect(alert.textContent).toContain("La vidéo est intacte");

    announce({ kind: "failed" });

    await waitFor(() =>
      expect(screen.getByRole("alert").textContent).toContain(
        "n'ont pas pu être créés",
      ),
    );
  });

  it("case « Sous-titres » décochée : aucune ligne de sous-titres", async () => {
    await showWith(null);

    expect(screen.queryByRole("progressbar")).toBeNull();
    expect(screen.queryByRole("button", { name: "Annuler" })).toBeNull();
    expect(screen.queryByRole("status")).toBeNull();
  });

  it("une annonce arrivée pendant la lecture n'est pas écrasée par la lecture", async () => {
    let announce: Announce = () => {};
    let finishRead: (status: CaptionStatus) => void = () => {};
    vi.mocked(api.fetchFinishedVideo).mockResolvedValue(READY);
    vi.mocked(api.fetchCaptionStatus).mockReturnValue(
      new Promise((resolve) => {
        finishRead = resolve;
      }),
    );
    vi.mocked(api.listenCaptionStatus).mockImplementation((onChange) => {
      announce = onChange;
      return Promise.resolve(() => {});
    });
    render(<Finish />);
    await waitFor(() => expect(api.fetchCaptionStatus).toHaveBeenCalled());

    act(() => announce({ kind: "created" }));
    await act(async () => finishRead({ kind: "transcribing", percent: 10 }));

    await screen.findByText("Sous-titres créés");
    expect(screen.queryByRole("progressbar")).toBeNull();
  });

  it("« Corriger les sous-titres » n'apparaît qu'avec un .srt, et ouvre l'éditeur", async () => {
    await showWith({ kind: "created" });

    fireEvent.click(
      await screen.findByRole("button", { name: "Corriger les sous-titres" }),
    );

    await waitFor(() =>
      expect(captionsApi.openCaptionsEditor).toHaveBeenCalledOnce(),
    );
  });

  it("sans .srt, pas de « Corriger les sous-titres »", async () => {
    await showWith({ kind: "no-speech" });

    expect(
      screen.queryByRole("button", { name: "Corriger les sous-titres" }),
    ).toBeNull();
  });

  it("un .srt illisible : le message du cœur s'affiche, l'éditeur n'est pas ouvert", async () => {
    vi.mocked(captionsApi.openCaptionsEditor).mockRejectedValueOnce(
      "Les sous-titres de cette vidéo n'ont pas pu être lus.",
    );
    await showWith({ kind: "created" });

    fireEvent.click(
      await screen.findByRole("button", { name: "Corriger les sous-titres" }),
    );

    await screen.findByText(/n'ont pas pu être lus/);
  });
});
