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

vi.mock(import("@/shared/lib/export-api"), async (importOriginal) => ({
  // Les constantes restent ; les appels au cœur sont remplacés.
  ...(await importOriginal()),
  fetchExportChoice: vi.fn(),
  answerExportChoice: vi.fn(() => Promise.resolve()),
  listenExportToolState: vi.fn(() => Promise.resolve(() => {})),
  listenExportLimitCheck: vi.fn(() => Promise.resolve(() => {})),
  startExportToolDownload: vi.fn(() => Promise.resolve()),
  openExportToolSources: vi.fn(() => Promise.resolve()),
  saveExportProfile: vi.fn(),
  updateExportProfile: vi.fn(),
  renameExportProfile: vi.fn(),
  deleteExportProfile: vi.fn(),
}));
vi.mock("@/shared/lib/recording-api", () => ({
  notifyWindowReady: vi.fn(() => Promise.resolve()),
}));

const PROFILES = ["youtube", "archive"].map((id) => ({
  id,
  label: id === "youtube" ? "YouTube" : "Archive",
  usage: `Usage ${id}`,
  effect: `Effet ${id}`,
  isPersonal: false,
  settings: {
    definition: "original" as const,
    quality: 6,
    sound: "high" as const,
  },
}));

const personal = (label: string, max_megabytes?: number) => ({
  id: `personal:${label}`,
  label,
  usage: "Personnel",
  effect: "Effet",
  isPersonal: true,
  settings: { ...PROFILES[0].settings, max_megabytes },
});

const MAXIMUM = { ...PROFILES[1], id: "max-size", label: "Taille maximale" };
const TOO_LOW = "La limite est trop basse pour cette vidéo.";

async function showProfiles(
  profiles: api.ExportProfile[],
  selected: string,
  lastLimit?: number,
) {
  vi.mocked(api.fetchExportChoice).mockResolvedValue({
    profiles,
    selected,
    lastLimit,
    hasSubtitled: false,
    tool: null,
  });
  render(<ExportChoiceWindow />);
  await screen.findByRole("dialog");
}

/** Ce que le cœur annonce après « Exporter ». */
function announce(check: api.ExportLimitCheck) {
  const onChange = vi.mocked(api.listenExportLimitCheck).mock.calls[0]?.[0];
  act(() => onChange?.(check));
}

const click = (name: string) =>
  fireEvent.click(screen.getByRole("button", { name }));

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
  beforeEach(() => {
    vi.clearAllMocks();
    // jsdom n'a pas de ResizeObserver, que la jauge de qualité demande.
    vi.stubGlobal(
      "ResizeObserver",
      class {
        observe() {}
        unobserve() {}
        disconnect() {}
      },
    );
  });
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

  it("Entrée dans le nom enregistre sans exporter ; refusé, le message s'affiche et la saisie reste", async () => {
    await showChoice(false);
    vi.mocked(api.saveExportProfile).mockRejectedValue("Ce nom est déjà pris.");

    fireEvent.click(screen.getByRole("button", { name: "Personnaliser" }));
    fireEvent.click(screen.getByRole("radio", { name: "720p" }));
    const name = screen.getByRole("textbox", { name: "Nom du profil" });
    fireEvent.change(name, { target: { value: "Archive" } });
    const isNotCancelled = fireEvent.keyDown(name, { key: "Enter" });

    expect(isNotCancelled).toBe(false);
    expect((await screen.findByRole("alert")).textContent).toBe(
      "Ce nom est déjà pris.",
    );
    expect((name as HTMLInputElement).value).toBe("Archive");
    expect(api.saveExportProfile).toHaveBeenCalledExactlyOnceWith({
      profile: "archive",
      name: "Archive",
      settings: { definition: "720p", quality: 6, sound: "high" },
    });
    expect(api.answerExportChoice).not.toHaveBeenCalled();

    // Sans enregistrer, les réglages ajustés servent à cet export.
    fireEvent.click(screen.getByRole("button", { name: "Exporter" }));
    expect(api.answerExportChoice).toHaveBeenCalledExactlyOnceWith({
      profile: "archive",
      source: "original",
      settings: { definition: "720p", quality: 6, sound: "high" },
    });
  });

  it("renommer le profil choisi : Échap annule sans fermer, puis la sélection suit le nouveau nom", async () => {
    vi.mocked(api.fetchExportChoice).mockResolvedValue({
      profiles: [...PROFILES, personal("Formation")],
      selected: "personal:Formation",
      hasSubtitled: false,
      tool: null,
    });
    vi.mocked(api.renameExportProfile).mockResolvedValue({
      profiles: [...PROFILES, personal("Intranet")],
      selected: "personal:Intranet",
    });
    render(<ExportChoiceWindow />);
    await screen.findByRole("dialog");
    // Un profil fourni ne propose ni renommage ni suppression.
    expect(
      screen.queryByRole("button", { name: /le profil (YouTube|Archive)/ }),
    ).toBeNull();
    const rename = () =>
      screen.getByRole("button", { name: "Renommer le profil Formation" });

    fireEvent.click(rename());
    fireEvent.keyDown(document.activeElement as Element, { key: "Escape" });
    expect(api.answerExportChoice).not.toHaveBeenCalled();
    expect(document.activeElement).toBe(rename());

    fireEvent.click(rename());
    const field = screen.getByRole("textbox", {
      name: "Nouveau nom du profil Formation",
    });
    fireEvent.change(field, { target: { value: "Intranet" } });
    fireEvent.keyDown(field, { key: "Enter" });

    const renamed = await screen.findByRole("radio", { name: "Intranet" });
    expect((renamed as HTMLInputElement).checked).toBe(true);
    expect(document.activeElement).toBe(renamed);
    fireEvent.click(screen.getByRole("button", { name: "Exporter" }));
    expect(api.answerExportChoice).toHaveBeenCalledExactlyOnceWith({
      profile: "personal:Intranet",
      source: "original",
    });
  });

  it("« Taille maximale » : limite préremplie ; mal saisie, un message et l'export ne part pas", async () => {
    vi.mocked(api.fetchExportChoice).mockResolvedValue({
      profiles: [
        ...PROFILES,
        { ...PROFILES[1], id: "max-size", label: "Taille maximale" },
      ],
      selected: "archive",
      lastLimit: 25,
      hasSubtitled: false,
      tool: null,
    });
    render(<ExportChoiceWindow />);
    await screen.findByRole("dialog");
    const field = screen.getByRole("textbox", {
      name: "Limite de poids de « Taille maximale », en Mo",
    }) as HTMLInputElement;
    expect(field.value).toBe("25");
    const submit = () =>
      fireEvent.click(screen.getByRole("button", { name: "Exporter" }));

    for (const limit of ["", "0", "-5", "abc", "1.5"]) {
      fireEvent.change(field, { target: { value: limit } });
      // Effacer puis retaper : la saisie reste, le profil devient celui choisi.
      fireEvent.click(field);
      submit();
      expect(screen.getByRole("alert").textContent).toBe(
        "Saisissez un nombre entier de Mo, 1 au moins.",
      );
      expect(field.value).toBe(limit);
    }
    expect(document.activeElement).toBe(field);
    expect(api.answerExportChoice).not.toHaveBeenCalled();

    fireEvent.change(field, { target: { value: "40" } });
    expect(screen.queryByRole("alert")).toBeNull();
    submit();
    expect(api.answerExportChoice).toHaveBeenCalledExactlyOnceWith({
      profile: "max-size",
      source: "original",
      settings: { ...PROFILES[1].settings, max_megabytes: 40 },
    });
  });

  it("limite refusée : message sous le champ, saisie gardée, effacé à la frappe, nouvel envoi accepté", async () => {
    await showProfiles([...PROFILES, MAXIMUM], "max-size", 1);
    const field = screen.getByRole("textbox", {
      name: "Limite de poids de « Taille maximale », en Mo",
    }) as HTMLInputElement;
    const exporter = screen.getByRole("button", {
      name: "Exporter",
    }) as HTMLButtonElement;
    vi.useFakeTimers();

    click("Exporter");
    announce({ kind: "checking" });
    act(() => vi.advanceTimersByTime(300));
    expect(screen.getByRole("status").textContent).toBe(
      "Vérification de la limite…",
    );
    announce({ kind: "refused", message: TOO_LOW });
    vi.useRealTimers();

    const alert = screen.getByRole("alert");
    expect(alert.textContent).toBe(TOO_LOW);
    expect(field.getAttribute("aria-describedby")).toBe(alert.id);
    expect(field.value).toBe("1");
    expect(document.activeElement).toBe(field);
    expect(exporter.disabled).toBe(false);
    expect(screen.getByRole("status").textContent).toBe("");

    fireEvent.change(field, { target: { value: "40" } });
    expect(screen.queryByRole("alert")).toBeNull();
    click("Exporter");
    expect(api.answerExportChoice).toHaveBeenCalledTimes(2);
    expect(api.answerExportChoice).toHaveBeenLastCalledWith({
      profile: "max-size",
      source: "original",
      settings: { ...MAXIMUM.settings, max_megabytes: 40 },
    });
  });

  it("limite d'un profil personnel refusée après le téléchargement : retour au choix, réglages ouverts", async () => {
    await showProfiles(
      [...PROFILES, personal("Messagerie", 1)],
      "personal:Messagerie",
    );
    const onTool = vi.mocked(api.listenExportToolState).mock.calls[0]?.[0];
    click("Exporter");
    act(() =>
      onTool?.({
        phase: "installing",
        percent: 0,
        problem: null,
        sizeMegabytes: 120,
      }),
    );
    expect(screen.queryByRole("dialog")).toBeNull();

    announce({ kind: "checking" });
    expect(screen.queryByRole("alertdialog")).toBeNull();
    announce({ kind: "refused", message: TOO_LOW });

    const field = screen.getByRole("textbox", {
      name: "Limite de poids, en Mo",
    }) as HTMLInputElement;
    expect(field.value).toBe("1");
    expect(screen.getByRole("alert").textContent).toBe(TOO_LOW);
    await waitFor(() => expect(document.activeElement).toBe(field));
  });

  // US-040-1 – « Mettre à jour » : le profil garde les nouveaux réglages
  it("« Mettre à jour » : le profil reste choisi avec ses nouveaux réglages", async () => {
    await showProfiles(
      [...PROFILES, personal("Formation")],
      "personal:Formation",
    );
    const updated = personal("Formation");
    vi.mocked(api.updateExportProfile).mockResolvedValue({
      profiles: [
        ...PROFILES,
        {
          ...updated,
          settings: { ...updated.settings, definition: "1080p" },
        },
      ],
      selected: "personal:Formation",
    });

    click("Personnaliser");
    fireEvent.click(screen.getByRole("radio", { name: "1080p" }));
    click("Mettre à jour le profil Formation");

    await waitFor(() =>
      expect(screen.getByRole("status").textContent).toBe(
        "Profil « Formation » mis à jour.",
      ),
    );
    expect(api.updateExportProfile).toHaveBeenCalledExactlyOnceWith({
      profile: "personal:Formation",
      settings: {
        definition: "1080p",
        quality: 6,
        sound: "high",
        max_megabytes: undefined,
      },
    });
    const radio = screen.getByRole("radio", { name: "Formation" });
    expect((radio as HTMLInputElement).checked).toBe(true);
  });

  // US-040-3 – Suppression confirmée : le profil disparaît, les vidéos restent
  it("suppression : la question nomme le profil et se lit avec le bouton, puis « YouTube » est choisi", async () => {
    await showProfiles(
      [...PROFILES, personal("Intranet")],
      "personal:Intranet",
    );
    vi.mocked(api.deleteExportProfile).mockResolvedValue({
      profiles: PROFILES,
      selected: "youtube",
    });

    click("Supprimer le profil Intranet");
    const cancel = screen.getByRole("button", {
      name: "Annuler la suppression",
    });
    const described = cancel.getAttribute("aria-describedby") ?? "";
    expect(document.getElementById(described)?.textContent).toBe(
      "Supprimer le profil Intranet ?",
    );
    expect(api.deleteExportProfile).not.toHaveBeenCalled();
    click("Supprimer");

    const youtube = await screen.findByRole("radio", {
      name: "YouTube",
      checked: true,
    });
    expect(screen.queryByRole("radio", { name: "Intranet" })).toBeNull();
    expect(document.activeElement).toBe(youtube);
    expect(api.deleteExportProfile).toHaveBeenCalledExactlyOnceWith(
      "personal:Intranet",
    );
  });

  it("Échap referme le choix sans rien exporter", async () => {
    await showChoice(true);

    fireEvent.keyDown(window, { key: "Escape" });

    expect(api.answerExportChoice).toHaveBeenCalledExactlyOnceWith(null);
  });
});
