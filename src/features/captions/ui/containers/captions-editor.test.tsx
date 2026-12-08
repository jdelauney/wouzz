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

function typeInto(name: string, text: string) {
  fireEvent.change(screen.getByRole("textbox", { name }), {
    target: { value: text },
  });
}

function dialogButton(name: string) {
  return within(screen.getByRole("alertdialog")).getByRole("button", { name });
}

function closeButton() {
  return screen.getByRole("button", { name: "Fermer" });
}

function videoElement() {
  return screen.getByLabelText("Vidéo à relire") as HTMLVideoElement;
}

describe("CaptionsEditorWindow", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    // jsdom ne lit pas de vidéo : la lecture est simulée.
    vi.spyOn(HTMLMediaElement.prototype, "play").mockResolvedValue(undefined);
  });
  afterEach(cleanup);

  it("affiche une ligne par phrase : son heure et son texte", async () => {
    await showEditor();

    expect(
      screen.getByRole("textbox", { name: "Phrase de 01:24" }),
    ).toBeDefined();
    expect(
      (
        screen.getByRole("textbox", {
          name: "Phrase de 02:10",
        }) as HTMLTextAreaElement
      ).value,
    ).toBe("euh voilà");
  });

  it("ferme tout de suite quand rien n'a changé", async () => {
    await showEditor();

    fireEvent.click(closeButton());

    expect(api.closeCaptionsEditor).toHaveBeenCalledOnce();
    expect(screen.queryByRole("alertdialog")).toBeNull();
  });

  it("avertit à la fermeture avec une correction non enregistrée, et propose trois choix", async () => {
    await showEditor();
    typeInto("Phrase de 01:24", "tableau croisé dynamique");

    fireEvent.click(closeButton());

    const dialog = screen.getByRole("alertdialog");
    expect(dialog.textContent).toContain(
      "Vos corrections ne sont pas enregistrées.",
    );
    for (const name of ["Enregistrer", "Ne pas enregistrer", "Annuler"]) {
      expect(dialogButton(name)).toBeDefined();
    }
    expect(api.closeCaptionsEditor).not.toHaveBeenCalled();
  });

  it("« Annuler » garde l'éditeur ouvert avec les corrections", async () => {
    await showEditor();
    typeInto("Phrase de 01:24", "tableau croisé dynamique");
    fireEvent.click(closeButton());

    fireEvent.click(dialogButton("Annuler"));

    expect(screen.queryByRole("alertdialog")).toBeNull();
    expect(api.closeCaptionsEditor).not.toHaveBeenCalled();
    expect(
      (
        screen.getByRole("textbox", {
          name: "Phrase de 01:24",
        }) as HTMLTextAreaElement
      ).value,
    ).toBe("tableau croisé dynamique");
  });

  it("« Ne pas enregistrer » ferme sans écrire", async () => {
    await showEditor();
    typeInto("Phrase de 01:24", "tableau croisé dynamique");
    fireEvent.click(closeButton());

    fireEvent.click(dialogButton("Ne pas enregistrer"));

    expect(api.closeCaptionsEditor).toHaveBeenCalledOnce();
    expect(api.saveCaptions).not.toHaveBeenCalled();
  });

  it("« Enregistrer » dans la boîte écrit les textes, puis ferme", async () => {
    await showEditor();
    typeInto("Phrase de 01:24", "tableau croisé dynamique");
    vi.mocked(api.saveCaptions).mockResolvedValue({
      status: "saved",
      videoPath: "C:/Videos/demo.mp4",
      phrases: [
        { ...PHRASES[0], text: "tableau croisé dynamique" },
        PHRASES[1],
      ],
    });
    fireEvent.click(closeButton());

    fireEvent.click(dialogButton("Enregistrer"));

    await waitFor(() => expect(api.closeCaptionsEditor).toHaveBeenCalledOnce());
    expect(api.saveCaptions).toHaveBeenCalledWith([
      "tableau croisé dynamique",
      "euh voilà",
    ]);
  });

  it("un enregistrement impossible ne ferme pas et garde les corrections", async () => {
    await showEditor();
    typeInto("Phrase de 01:24", "tableau croisé dynamique");
    vi.mocked(api.saveCaptions).mockResolvedValue({ status: "write-failed" });
    fireEvent.click(closeButton());

    fireEvent.click(dialogButton("Enregistrer"));

    await screen.findByText(/n'a pas pu être enregistré/);
    expect(api.closeCaptionsEditor).not.toHaveBeenCalled();
    expect(screen.queryByRole("alertdialog")).toBeNull();
    expect(
      (
        screen.getByRole("textbox", {
          name: "Phrase de 01:24",
        }) as HTMLTextAreaElement
      ).value,
    ).toBe("tableau croisé dynamique");
  });

  it("refuse trois lignes sans appeler le cœur, le texte reste à raccourcir", async () => {
    await showEditor();
    typeInto("Phrase de 02:10", "un\ndeux\ntrois");

    expect(screen.getByRole("alert").textContent).toContain(
      "Deux lignes au plus",
    );
    fireEvent.click(screen.getAllByRole("button", { name: "Enregistrer" })[0]);

    expect(api.saveCaptions).not.toHaveBeenCalled();
    expect(
      (
        screen.getByRole("textbox", {
          name: "Phrase de 02:10",
        }) as HTMLTextAreaElement
      ).value,
    ).toBe("un\ndeux\ntrois");
  });

  it("un clic sur « Écouter » règle l'instant du lecteur au début de la phrase et lance la lecture", async () => {
    await showEditor();

    fireEvent.click(
      screen.getByRole("button", { name: "Écouter la phrase de 01:24" }),
    );

    expect(videoElement().currentTime).toBe(84.3);
    expect(HTMLMediaElement.prototype.play).toHaveBeenCalledOnce();
  });

  it("le lecteur lit la vidéo donnée par le cœur", async () => {
    await showEditor();

    expect(videoElement().src).toBe(
      "http://asset.localhost/C:/Videos/demo.mp4",
    );
  });

  it("une vidéo qui ne s'ouvre pas affiche un message et laisse corriger le texte", async () => {
    await showEditor();

    fireEvent.error(videoElement());

    expect((await screen.findByRole("alert")).textContent).toContain(
      "La vidéo ne peut pas être lue",
    );
    typeInto("Phrase de 01:24", "tableau croisé dynamique");
    expect(
      (
        screen.getByRole("textbox", {
          name: "Phrase de 01:24",
        }) as HTMLTextAreaElement
      ).value,
    ).toBe("tableau croisé dynamique");
  });

  it("pendant un enregistrement, la saisie et les boutons de correction sont inactifs", async () => {
    await showEditor();
    typeInto("Phrase de 01:24", "tableau croisé dynamique");
    // L'enregistrement ne répond pas encore : la page reste dans l'état « en cours ».
    vi.mocked(api.saveCaptions).mockReturnValue(new Promise<never>(() => {}));

    fireEvent.click(screen.getByRole("button", { name: "Enregistrer" }));

    const field = screen.getByRole("textbox", {
      name: "Phrase de 01:24",
    }) as HTMLTextAreaElement;
    expect(field.disabled).toBe(true);
    const replace = screen.getByRole("button", {
      name: "Remplacer partout",
    }) as HTMLButtonElement;
    expect(replace.disabled).toBe(true);
    const revert = screen.getByRole("button", {
      name: "Revenir au texte d'origine",
    }) as HTMLButtonElement;
    expect(revert.disabled).toBe(true);
  });

  it("une vidéo renommée pendant la correction : le lecteur charge la nouvelle adresse et l'erreur de l'ancienne disparaît", async () => {
    await showEditor();
    fireEvent.error(videoElement());
    await screen.findByRole("alert");
    typeInto("Phrase de 01:24", "tableau croisé dynamique");
    vi.mocked(api.saveCaptions).mockResolvedValue({
      status: "saved",
      videoPath: "C:/Videos/renamed.mp4",
      phrases: [
        { ...PHRASES[0], text: "tableau croisé dynamique" },
        PHRASES[1],
      ],
    });

    fireEvent.click(screen.getByRole("button", { name: "Enregistrer" }));

    await waitFor(() => expect(screen.queryByRole("alert")).toBeNull());
    expect(videoElement().src).toBe(
      "http://asset.localhost/C:/Videos/renamed.mp4",
    );
  });
});
