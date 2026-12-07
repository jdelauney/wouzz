import {
  act,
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
  fetchCaptionStatus: vi.fn(() => Promise.resolve(null)),
  listenCaptionStatus: vi.fn(() => Promise.resolve(() => {})),
  cancelCaptions: vi.fn(() => Promise.resolve()),
  createSubtitledVideo: vi.fn(),
  listenSubtitledProgress: vi.fn(),
  cancelSubtitledVideo: vi.fn(() => Promise.resolve()),
  openSubtitledVideo: vi.fn(() => Promise.resolve()),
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

class FakeResizeObserver {
  constructor(private readonly onResize: () => void) {}
  observe() {
    this.onResize();
  }
  disconnect() {}
}
vi.stubGlobal("ResizeObserver", FakeResizeObserver);

const READY: FinishedVideo = {
  name: "Tuto",
  fileName: "Tuto.mp4",
  duration: "8 min 00 s",
  state: "ready",
};

interface Creation {
  announce: (percent: number) => void;
  succeed: () => void;
  /** Rien n'est créé, sans erreur : proposition refusée, aucune parole. */
  createNothing: () => void;
  refuse: (reason: unknown) => void;
}

// Montre la fenêtre, clique « Créer une version sous-titrée » ; la création reste en cours jusqu'à ce
// que le test la termine.
async function startCreation(): Promise<Creation> {
  let announce: (percent: number) => void = () => {};
  let finish: (isCreated: boolean) => void = () => {};
  let refuse: (reason: unknown) => void = () => {};
  vi.mocked(api.fetchFinishedVideo).mockResolvedValue(READY);
  vi.mocked(api.listenSubtitledProgress).mockImplementation((onChange) => {
    announce = onChange;
    return Promise.resolve(() => {});
  });
  vi.mocked(api.createSubtitledVideo).mockReturnValue(
    new Promise<boolean>((resolve, reject) => {
      finish = resolve;
      refuse = reject;
    }),
  );
  render(<Finish />);
  fireEvent.click(
    await screen.findByRole("button", {
      name: "Créer une version sous-titrée",
    }),
  );
  await screen.findByText("Version sous-titrée… 0 %");
  return {
    announce: (percent) => act(() => announce(percent)),
    succeed: () => act(async () => finish(true)),
    createNothing: () => act(async () => finish(false)),
    refuse: (reason) => act(async () => refuse(reason)),
  };
}

describe("Finish – version sous-titrée", () => {
  beforeEach(() => vi.clearAllMocks());
  afterEach(cleanup);

  it("l'avancement suit les annonces du cœur, avec « Annuler », puis « Version sous-titrée créée »", async () => {
    const creation = await startCreation();
    const bar = screen.getByRole("progressbar", {
      name: "Version sous-titrée",
    });
    expect(screen.getByRole("button", { name: "Annuler" })).toBeDefined();

    creation.announce(45);
    await screen.findByText("Version sous-titrée… 45 %");
    expect(bar.getAttribute("aria-valuenow")).toBe("45");

    await creation.succeed();
    await screen.findByText("Version sous-titrée créée");
    expect(screen.queryByRole("progressbar")).toBeNull();
    expect(screen.queryByRole("button", { name: "Annuler" })).toBeNull();
  });

  it("« Annuler » demande l'arrêt au cœur ; annulée, le dit sans alerte rouge", async () => {
    const creation = await startCreation();

    fireEvent.click(screen.getByRole("button", { name: "Annuler" }));
    expect(api.cancelSubtitledVideo).toHaveBeenCalledOnce();
    await creation.refuse("Création de la version sous-titrée annulée.");

    await screen.findByText(
      "Création de la version sous-titrée annulée. La vidéo est intacte.",
    );
    expect(screen.queryByRole("alert")).toBeNull();
    expect(screen.queryByRole("progressbar")).toBeNull();
  });

  it("proposition refusée ou aucune parole : rien n'est créé, ni alerte ni résultat, le bouton revient", async () => {
    const creation = await startCreation();

    await creation.createNothing();

    await waitFor(() =>
      expect(
        screen.getByRole("button", { name: "Créer une version sous-titrée" }),
      ).toBeDefined(),
    );
    expect(screen.queryByRole("alert")).toBeNull();
    expect(screen.queryByRole("progressbar")).toBeNull();
    expect(screen.queryByText("Version sous-titrée créée")).toBeNull();
  });

  it("échec (disque plein, .srt illisible) : le message du cœur, sans code ni chemin, en alerte", async () => {
    const creation = await startCreation();

    await creation.refuse(
      "Le fichier de sous-titres est introuvable ou vide. Vérifiez le fichier .srt à côté de la vidéo.",
    );

    const alert = await screen.findByRole("alert");
    expect(alert.textContent).toContain("introuvable ou vide");
    expect(alert.textContent).not.toMatch(/[A-Z]:\|0x/);
    await waitFor(() =>
      expect(
        screen.getByRole("button", { name: "Créer une version sous-titrée" }),
      ).toBeDefined(),
    );
  });
});
