import {
  cleanup,
  fireEvent,
  render,
  screen,
  waitFor,
  within,
} from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import * as api from "@/shared/lib/captions-api";
import { CaptionsEditorWindow } from "./captions-editor";

vi.mock("@/shared/lib/captions-api", () => ({
  fetchCaptionsEditor: vi.fn(),
  saveCaptions: vi.fn(),
  replaceInCaptions: vi.fn(),
  revertCaptionsToOrigin: vi.fn(),
  closeCaptionsEditor: vi.fn(() => Promise.resolve()),
  listenCloseRequested: vi.fn(() => Promise.resolve(() => {})),
  videoUrl: vi.fn((path: string) => `http://asset.localhost/${path}`),
}));
vi.mock("@/shared/lib/recording-api", () => ({
  notifyWindowReady: vi.fn(() => Promise.resolve()),
}));

const PHRASES = [
  { startMs: 84_300, time: "01:24", text: "tableau croisé dinamique" },
  { startMs: 130_000, time: "02:10", text: "euh voilà" },
];

async function showEditor() {
  vi.mocked(api.fetchCaptionsEditor).mockResolvedValue({
    phrases: PHRASES,
    videoPath: "C:/Videos/demo.mp4",
  });
  render(<CaptionsEditorWindow />);
  await screen.findByRole("list", { name: "Phrases des sous-titres" });
}

function field(name: string) {
  return screen.getByRole("textbox", { name }) as HTMLTextAreaElement;
}

function replaceWith(search: string, replacement: string) {
  fireEvent.change(screen.getByLabelText("Chercher"), {
    target: { value: search },
  });
  fireEvent.change(screen.getByLabelText("Remplacer par"), {
    target: { value: replacement },
  });
  fireEvent.click(screen.getByRole("button", { name: "Remplacer partout" }));
}

describe("« Remplacer » et « Revenir au texte d'origine »", () => {
  beforeEach(() => vi.clearAllMocks());
  afterEach(cleanup);

  it("affiche les textes remplacés et dit combien de phrases sont corrigées, à enregistrer ensuite", async () => {
    await showEditor();
    vi.mocked(api.replaceInCaptions).mockResolvedValue({
      status: "replaced",
      texts: ["tableau croisé dynamique", "euh voilà"],
      replaced: 1,
      skipped: [],
    });

    replaceWith("dinamique", "dynamique");

    await waitFor(() =>
      expect(field("Phrase de 01:24").value).toBe("tableau croisé dynamique"),
    );
    expect(api.replaceInCaptions).toHaveBeenCalledWith(
      ["tableau croisé dinamique", "euh voilà"],
      "dinamique",
      "dynamique",
    );
    expect(screen.getByRole("status").textContent).toBe(
      "1 phrase corrigée. Corrections non enregistrées.",
    );
    expect(api.saveCaptions).not.toHaveBeenCalled();
  });

  it("dit qu'aucune phrase ne contient le texte cherché", async () => {
    await showEditor();
    vi.mocked(api.replaceInCaptions).mockResolvedValue({
      status: "nothing-found",
    });

    replaceWith("absent", "présent");

    expect((await screen.findByRole("status")).textContent).toBe(
      "Aucune phrase ne contient « absent ».",
    );
  });

  it("signale la phrase laissée telle quelle parce qu'elle dépasserait deux lignes", async () => {
    await showEditor();
    vi.mocked(api.replaceInCaptions).mockResolvedValue({
      status: "replaced",
      texts: ["tableau croisé dinamique", "euh voilà"],
      replaced: 0,
      skipped: [0],
    });

    replaceWith("croisé", "croisé croisé croisé croisé croisé");

    expect((await screen.findByRole("status")).textContent).toContain(
      "1 phrase laissée telle quelle (01:24)",
    );
  });

  it("demande confirmation avant de revenir au texte d'origine, puis reprend ses textes", async () => {
    await showEditor();
    vi.mocked(api.revertCaptionsToOrigin).mockResolvedValue({
      status: "reverted",
      videoPath: "C:/Videos/demo.mp4",
      phrases: [
        { startMs: 84_300, time: "01:24", text: "tableau croisé dinamique" },
        { startMs: 130_000, time: "02:10", text: "euh voilà" },
      ],
    });
    fireEvent.change(field("Phrase de 01:24"), {
      target: { value: "corrigé" },
    });

    fireEvent.click(
      screen.getByRole("button", { name: "Revenir au texte d'origine" }),
    );
    const dialog = screen.getByRole("alertdialog");
    expect(api.revertCaptionsToOrigin).not.toHaveBeenCalled();

    fireEvent.click(within(dialog).getByRole("button", { name: "Annuler" }));
    expect(screen.queryByRole("alertdialog")).toBeNull();
    expect(api.revertCaptionsToOrigin).not.toHaveBeenCalled();
    expect(field("Phrase de 01:24").value).toBe("corrigé");

    fireEvent.click(
      screen.getByRole("button", { name: "Revenir au texte d'origine" }),
    );
    fireEvent.click(
      within(screen.getByRole("alertdialog")).getByRole("button", {
        name: "Revenir au texte d'origine",
      }),
    );

    await waitFor(() =>
      expect(field("Phrase de 01:24").value).toBe("tableau croisé dinamique"),
    );
    expect(api.revertCaptionsToOrigin).toHaveBeenCalledOnce();
    expect(api.saveCaptions).not.toHaveBeenCalled();
  });

  it("dit que le texte cherché ou le remplacement est trop long, avec la limite", async () => {
    await showEditor();
    vi.mocked(api.replaceInCaptions).mockResolvedValue({
      status: "rejected",
      reason: "too-long",
    });

    replaceWith("dinamique", "dynamique");

    expect((await screen.findByRole("status")).textContent).toBe(
      "Le texte cherché ou le remplacement est trop long (84 caractères au plus).",
    );
    expect(api.saveCaptions).not.toHaveBeenCalled();
  });
});
