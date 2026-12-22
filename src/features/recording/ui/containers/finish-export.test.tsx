import {
  act,
  cleanup,
  fireEvent,
  render,
  screen,
} from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import * as exportApi from "@/shared/lib/export-api";
import * as api from "@/shared/lib/finish-api";
import { Finish } from "./finish";

vi.mock("@/shared/lib/finish-api", () => ({
  fetchFinishedVideo: vi.fn(),
  listenVideoReady: vi.fn(() => Promise.resolve(() => {})),
  fetchCaptionStatus: vi.fn(() => Promise.resolve(null)),
  listenCaptionStatus: vi.fn(() => Promise.resolve(() => {})),
  closeFinish: vi.fn(() => Promise.resolve()),
  fitFinishWindow: vi.fn(() => Promise.resolve()),
}));
vi.mock("@/shared/lib/export-api", () => ({
  exportFinishedVideo: vi.fn(),
  listenExportProgress: vi.fn(),
  listenExportCloseRequested: vi.fn(),
  cancelExport: vi.fn(() => Promise.resolve()),
  closeFinishCancellingExport: vi.fn(() => Promise.resolve()),
  openExportedVideo: vi.fn(() => Promise.resolve()),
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

// Affiche la fenêtre, lance un export à 60 % ; il reste en cours jusqu'à ce que le test le termine.
async function startExport() {
  let askToClose: () => void = () => {};
  let finish: (outcome: exportApi.ExportOutcome) => void = () => {};
  vi.mocked(api.fetchFinishedVideo).mockResolvedValue({
    name: "Tuto",
    fileName: "Tuto.mp4",
    duration: "8 min 00 s",
    state: "ready",
  });
  vi.mocked(exportApi.listenExportCloseRequested).mockImplementation(
    (onRequest) => {
      askToClose = onRequest;
      return Promise.resolve(() => {});
    },
  );
  vi.mocked(exportApi.listenExportProgress).mockImplementation((onChange) => {
    queueMicrotask(() =>
      act(() => onChange({ profile: "YouTube", percent: 60 })),
    );
    return Promise.resolve(() => {});
  });
  vi.mocked(exportApi.exportFinishedVideo).mockReturnValue(
    new Promise((resolve) => {
      finish = resolve;
    }),
  );
  render(<Finish />);
  fireEvent.click(await screen.findByRole("button", { name: "Exporter…" }));
  await screen.findByText("Export YouTube… 60 %");
  const cancelButton = screen.getByRole("button", { name: "Annuler" });
  cancelButton.focus();
  return {
    cancelButton,
    // Ce que fait le cœur quand il retient « Fermer », la croix, Échap ou Alt + F4.
    askToClose: () => act(() => askToClose()),
    succeed: () =>
      act(async () =>
        finish({
          kind: "exported",
          fileName: "Tuto (YouTube).mp4",
          weight: {
            exportedBytes: 95_000_000,
            sourceBytes: 310_000_000,
          },
        }),
      ),
  };
}

const question = () => screen.queryByRole("alertdialog");

describe("fermer la fenêtre de fin pendant un export", () => {
  beforeEach(() => vi.clearAllMocks());
  afterEach(cleanup);

  it("Échap demande confirmation ; un second Échap laisse l'export continuer et rend le focus", async () => {
    const view = await startExport();

    fireEvent.keyDown(window, { key: "Escape" });
    expect(api.closeFinish).toHaveBeenCalledTimes(1);
    view.askToClose();

    expect(screen.getByRole("alertdialog", { name: "Annuler l'export ?" }));
    expect(document.activeElement?.textContent).toBe("Continuer l'export");
    fireEvent.keyDown(window, { key: "Escape" });
    expect(question()).toBeNull();
    expect(document.activeElement).toBe(view.cancelButton);
    expect(screen.getByText("Export YouTube… 60 %"));
    expect(api.closeFinish).toHaveBeenCalledTimes(1);
    expect(exportApi.closeFinishCancellingExport).not.toHaveBeenCalled();
  });

  it("« Annuler l'export et fermer » le dit au cœur", async () => {
    const view = await startExport();
    view.askToClose();

    fireEvent.click(
      screen.getByRole("button", { name: "Annuler l'export et fermer" }),
    );

    expect(exportApi.closeFinishCancellingExport).toHaveBeenCalledTimes(1);
  });

  it("l'export finit pendant la question : elle disparaît, le résultat et le poids s'affichent", async () => {
    const view = await startExport();
    view.askToClose();

    await view.succeed();

    expect(question()).toBeNull();
    expect(screen.getByText(/95\sMo au lieu de 310\sMo/));
    expect(document.activeElement).toBe(
      screen.getByRole("button", { name: "Ouvrir" }),
    );
  });
});

describe("après un second export", () => {
  beforeEach(() => vi.clearAllMocks());
  afterEach(cleanup);

  it.each([
    ["annulé", () => Promise.resolve({ kind: "cancelled" as const })],
    ["en échec", () => Promise.reject("Le disque est plein.")],
  ])("%s, la première vidéo exportée reste ouvrable", async (_, second) => {
    const view = await startExport();
    await view.succeed();
    vi.mocked(exportApi.exportFinishedVideo).mockImplementation(second);
    vi.mocked(exportApi.listenExportProgress).mockResolvedValue(() => {});

    await act(async () => {
      fireEvent.click(screen.getByRole("button", { name: "Exporter…" }));
    });

    expect(screen.queryByText(/Vidéo exportée :/)).toBeNull();
    fireEvent.click(
      screen.getByRole("button", { name: "Ouvrir la vidéo exportée" }),
    );
    expect(exportApi.openExportedVideo).toHaveBeenCalledOnce();
  });
});
