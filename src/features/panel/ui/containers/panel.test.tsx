import { act, cleanup, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { PanelSnapshot } from "@/shared/lib/panel-api";
import * as api from "@/shared/lib/panel-api";
import { Panel } from "./panel";

vi.mock("@/shared/lib/panel-api", () => ({
  fetchPanelSnapshot: vi.fn(),
  listenPanelState: vi.fn(),
  listenMicLevel: vi.fn(() => Promise.resolve(() => {})),
  sendPanelAction: vi.fn(() => Promise.resolve()),
  closePanel: vi.fn(() => Promise.resolve()),
  quitFromPanel: vi.fn(() => Promise.resolve()),
  resizePanel: vi.fn(() => Promise.resolve()),
  choosePreset: vi.fn(() => Promise.resolve()),
  openPrompter: vi.fn(() => Promise.resolve()),
}));
vi.mock("@/shared/lib/updates-api", () => ({
  fetchAvailableUpdate: vi.fn(() => Promise.resolve(null)),
  listenAvailableUpdate: vi.fn(() => Promise.resolve(() => {})),
  openUpdatePage: vi.fn(() => Promise.resolve()),
}));
vi.mock("@/shared/lib/recording-api", () => ({
  notifyWindowReady: vi.fn(() => Promise.resolve()),
}));

const IDLE: PanelSnapshot = {
  effectsActive: true,
  ringEnabled: true,
  clickEffectsEnabled: true,
  keyDisplayEnabled: true,
  spotlightEnabled: false,
  isRecording: false,
  isPaused: false,
  typingEnabled: false,
  systemSoundEnabled: false,
  captionsEnabled: false,
  cameraEnabled: false,
  cameraBusy: false,
  microphones: [
    { id: "usb-1", name: "Rode NT-USB" },
    { id: "cam-1", name: "Micro de la webcam" },
  ],
  microphonesLoaded: true,
  microphoneId: null,
  microphoneName: null,
  microphoneMissing: false,
  presets: ["Tutoriel", "Formation en salle"],
  activePreset: "Tutoriel",
  presetModified: false,
};

let pushState: (snapshot: PanelSnapshot) => void;
// jsdom n'a pas de ResizeObserver : on garde son rappel pour le déclencher à la main.
let onResize: (() => void) | undefined;

class FakeResizeObserver {
  constructor(callback: () => void) {
    onResize = callback;
  }
  observe() {}
  disconnect() {}
}

async function showPanel(first: PanelSnapshot) {
  vi.mocked(api.fetchPanelSnapshot).mockResolvedValue(first);
  vi.mocked(api.listenPanelState).mockImplementation((onChange) => {
    pushState = onChange;
    return Promise.resolve(() => {});
  });
  render(<Panel />);
  await screen.findByText("Tutoriel");
  await screen.findByRole("button", { name: /Enregistrer|Arrêter/ });
}

describe("Panel", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    vi.stubGlobal("ResizeObserver", FakeResizeObserver);
  });
  afterEach(() => {
    cleanup();
    vi.unstubAllGlobals();
  });

  it("la liste des préréglages est en tête et montre le préréglage actif", async () => {
    await showPanel(IDLE);

    const list = screen.getByRole("combobox", { name: "Préréglage" });

    expect(list.textContent).toBe("Tutoriel");
  });

  it("un réglage changé depuis le choix du préréglage ajoute « (modifié) » à son nom", async () => {
    await showPanel(IDLE);

    act(() =>
      pushState({
        ...IDLE,
        activePreset: "Formation en salle",
        presetModified: true,
      }),
    );

    expect(
      screen.getByRole("combobox", { name: "Préréglage" }).textContent,
    ).toBe("Formation en salle (modifié)");
  });

  it("la hauteur du contenu est demandée au cœur à chaque changement de taille", async () => {
    await showPanel(IDLE);
    act(() => onResize?.());
    expect(api.resizePanel).toHaveBeenCalledWith(expect.any(Number));
  });

  it("sur un écran trop petit, le panneau défile jusqu'à « Quitter »", async () => {
    await showPanel(IDLE);

    const scrollArea = screen.getByRole("main").parentElement;

    // jsdom ne calcule pas la mise en page : on vérifie la zone qui défile, « Quitter » compris.
    expect(scrollArea?.className).toContain("h-screen");
    expect(scrollArea?.className).toContain("overflow-y-auto");
    expect(
      scrollArea?.contains(screen.getByRole("button", { name: "Quitter" })),
    ).toBe(true);
  });

  it("« Enregistrer » devient « Arrêter » quand le cœur annonce l'enregistrement", async () => {
    await showPanel(IDLE);
    expect(screen.getByRole("button", { name: "Enregistrer" })).toBeDefined();

    act(() => pushState({ ...IDLE, isRecording: true }));

    expect(screen.getByRole("button", { name: "Arrêter" })).toBeDefined();
    expect(screen.queryByRole("button", { name: "Enregistrer" })).toBeNull();
  });

  it("« Pause » n'apparaît que pendant un enregistrement, « Reprendre » pendant la pause", async () => {
    await showPanel(IDLE);
    expect(screen.queryByRole("button", { name: "Pause" })).toBeNull();

    act(() => pushState({ ...IDLE, isRecording: true }));
    expect(screen.getByRole("button", { name: "Pause" })).toBeDefined();

    act(() => pushState({ ...IDLE, isRecording: true, isPaused: true }));
    expect(screen.getByRole("button", { name: "Reprendre" })).toBeDefined();
  });

  it("les interrupteurs montrent l'instantané et demandent l'action au cœur", async () => {
    await showPanel({ ...IDLE, effectsActive: false, typingEnabled: true });

    const effects = screen.getByRole("switch", { name: "Effets" });
    const typing = screen.getByRole("switch", { name: "Afficher la frappe" });
    expect(effects.getAttribute("aria-checked")).toBe("false");
    expect(typing.getAttribute("aria-checked")).toBe("true");

    act(() => effects.click());
    expect(api.sendPanelAction).toHaveBeenCalledWith("toggle_effects");
    act(() => screen.getByRole("button", { name: "Enregistrer" }).click());
    expect(api.sendPanelAction).toHaveBeenCalledWith("toggle_recording");
  });

  it("« Projecteur » et « Bulle caméra » sont des interrupteurs d'effet, sans case en double", async () => {
    await showPanel({ ...IDLE, spotlightEnabled: true });

    const spotlight = screen.getByRole("switch", { name: "Projecteur" });
    expect(
      screen.getAllByRole("switch", { name: "Bulle caméra" }),
    ).toHaveLength(1);
    const camera = screen.getByRole("switch", { name: "Bulle caméra" });
    expect(spotlight.getAttribute("aria-checked")).toBe("true");
    expect(camera.getAttribute("aria-checked")).toBe("false");

    act(() => spotlight.click());
    expect(api.sendPanelAction).toHaveBeenCalledWith("toggle_spotlight");

    act(() => pushState({ ...IDLE, effectsActive: false }));
    // La ligne de la bulle est dans un second fieldset (occupée) : on cherche un ancêtre désactivé.
    expect(spotlight.closest("fieldset[disabled]")).not.toBeNull();
    expect(camera.closest("fieldset[disabled]")).not.toBeNull();
  });

  it("les trois effets montrent leur interrupteur et le demandent au cœur", async () => {
    await showPanel({ ...IDLE, clickEffectsEnabled: false });

    const ring = screen.getByRole("switch", { name: "Anneau" });
    const clicks = screen.getByRole("switch", { name: "Effets de clic" });
    const keys = screen.getByRole("switch", { name: "Affichage des touches" });
    expect(ring.getAttribute("aria-checked")).toBe("true");
    expect(clicks.getAttribute("aria-checked")).toBe("false");
    expect(keys.getAttribute("aria-checked")).toBe("true");

    act(() => ring.click());
    act(() => clicks.click());
    act(() => keys.click());
    expect(api.sendPanelAction).toHaveBeenCalledWith("toggle_ring");
    expect(api.sendPanelAction).toHaveBeenCalledWith("toggle_click_effects");
    expect(api.sendPanelAction).toHaveBeenCalledWith("toggle_key_display");
  });

  it("général coupé : les lignes d'effet sont grisées mais gardent leur position", async () => {
    await showPanel({ ...IDLE, clickEffectsEnabled: false });
    const clicks = screen.getByRole("switch", { name: "Effets de clic" });
    expect(clicks.closest("fieldset")?.disabled).toBe(false);

    act(() =>
      pushState({ ...IDLE, effectsActive: false, clickEffectsEnabled: false }),
    );

    expect(clicks.closest("fieldset")?.disabled).toBe(true);
    expect(clicks.getAttribute("aria-checked")).toBe("false");
    expect(
      screen
        .getByRole("switch", { name: "Anneau" })
        .getAttribute("aria-checked"),
    ).toBe("true");
  });

  it("« Afficher la frappe » reste cliquable sans le général ni « Affichage des touches », et envoie son action", async () => {
    await showPanel({ ...IDLE, typingEnabled: true });
    const typing = screen.getByRole("switch", { name: "Afficher la frappe" });
    expect(typing.closest("fieldset[disabled]")).toBeNull();

    act(() =>
      pushState({ ...IDLE, keyDisplayEnabled: false, typingEnabled: true }),
    );
    expect(typing.closest("fieldset[disabled]")).toBeNull();
    expect(typing.getAttribute("aria-checked")).toBe("true");

    act(() =>
      pushState({
        ...IDLE,
        effectsActive: false,
        keyDisplayEnabled: false,
        typingEnabled: true,
      }),
    );
    expect(typing.closest("fieldset[disabled]")).toBeNull();
    expect((typing as HTMLButtonElement).disabled).toBe(false);
    expect(typing.getAttribute("aria-checked")).toBe("true");

    act(() => typing.click());
    expect(api.sendPanelAction).toHaveBeenCalledWith("toggle_typing");
  });

  it("l'avertissement de la frappe est dit avec son interrupteur", async () => {
    await showPanel(IDLE);
    expect(screen.getByText(/mot de passe hors navigateur/)).toBeDefined();
  });

  it("les cases du son du PC, des sous-titres et de la bulle montrent l'instantané et le demandent au cœur", async () => {
    await showPanel({
      ...IDLE,
      systemSoundEnabled: true,
      captionsEnabled: false,
      cameraEnabled: true,
    });

    const sound = screen.getByRole("switch", { name: "Son du PC" });
    const captions = screen.getByRole("switch", { name: "Sous-titres" });
    const camera = screen.getByRole("switch", { name: "Bulle caméra" });
    expect(sound.getAttribute("aria-checked")).toBe("true");
    expect(captions.getAttribute("aria-checked")).toBe("false");
    expect(camera.getAttribute("aria-checked")).toBe("true");

    act(() => sound.click());
    act(() => captions.click());
    act(() => camera.click());
    expect(api.sendPanelAction).toHaveBeenCalledWith("toggle_system_sound");
    expect(api.sendPanelAction).toHaveBeenCalledWith("toggle_captions");
    expect(api.sendPanelAction).toHaveBeenCalledWith("toggle_camera_bubble");
  });

  it("la bulle caméra est désactivée tant que `cameraBusy` est vrai", async () => {
    await showPanel({ ...IDLE, cameraBusy: true });
    const camera = screen.getByRole("switch", { name: "Bulle caméra" });
    expect(camera.closest("fieldset")?.disabled).toBe(true);

    act(() => pushState({ ...IDLE, cameraBusy: false }));
    expect(camera.closest("fieldset")?.disabled).toBe(false);
  });

  it("pendant un enregistrement, le son du PC dit que le changement vaut pour le suivant", async () => {
    await showPanel({ ...IDLE, isRecording: true });
    expect(
      screen.getByRole("switch", {
        name: "Son du PC (au prochain enregistrement)",
      }),
    ).toBeDefined();
  });

  it("l'ordre du focus au clavier suit l'ordre de lecture, jusqu'à « Quitter »", async () => {
    await showPanel({ ...IDLE, isRecording: true });

    const focusables = Array.from(
      document.querySelectorAll<HTMLElement>("button, [role='switch']"),
    ).filter((element) => !element.hasAttribute("disabled"));
    const names = focusables.map(
      (element) =>
        element.textContent?.trim() ||
        document.getElementById(element.getAttribute("aria-labelledby") ?? "")
          ?.textContent,
    );

    expect(names).toEqual([
      "Tutoriel",
      "Effets",
      "Anneau",
      "Effets de clic",
      "Affichage des touches",
      "Afficher la frappe",
      "Projecteur",
      "Bulle caméra",
      "Arrêter",
      "Son du PC (au prochain enregistrement)",
      "Sous-titres",
      "Micro par défaut de Windows",
      "Pause",
      "Prompteur",
      "Réglages",
      "Quitter",
    ]);
    expect(focusables.every((element) => element.tabIndex >= 0)).toBe(true);
  });

  it("« Réglages » demande l'ouverture des Réglages au cœur", async () => {
    await showPanel(IDLE);

    act(() => screen.getByRole("button", { name: "Réglages" }).click());

    expect(api.sendPanelAction).toHaveBeenCalledWith("open_settings");
  });

  it("« Prompteur » demande l'ouverture du prompteur au cœur", async () => {
    await showPanel(IDLE);

    act(() => screen.getByRole("button", { name: "Prompteur" }).click());

    expect(api.openPrompter).toHaveBeenCalledTimes(1);
  });

  it("la ligne « Micro » montre le micro par défaut, puis le micro choisi par le cœur", async () => {
    await showPanel(IDLE);
    expect(
      screen.getByRole("combobox", { name: "Micro" }).textContent,
    ).toContain("Micro par défaut de Windows");

    act(() => pushState({ ...IDLE, microphoneId: "usb-1" }));

    expect(
      screen.getByRole("combobox", { name: "Micro" }).textContent,
    ).toContain("Rode NT-USB");
  });

  it("sans aucun micro branché, la ligne « Micro » dit « Aucun micro trouvé »", async () => {
    await showPanel(IDLE);
    act(() => pushState({ ...IDLE, microphones: [] }));

    expect(screen.getByText("Aucun micro trouvé")).toBeDefined();
    expect(screen.queryByRole("combobox", { name: "Micro" })).toBeNull();
  });

  it("la liste vide pas encore lue n'annonce pas « Aucun micro trouvé »", async () => {
    await showPanel(IDLE);
    act(() =>
      pushState({ ...IDLE, microphones: [], microphonesLoaded: false }),
    );

    expect(screen.queryByText("Aucun micro trouvé")).toBeNull();
  });

  it("un micro choisi puis débranché garde son nom, marqué « absent »", async () => {
    await showPanel(IDLE);
    act(() =>
      pushState({
        ...IDLE,
        microphones: [{ id: "cam-1", name: "Micro de la webcam" }],
        microphoneId: "usb-1",
        microphoneName: "Rode NT-USB",
        microphoneMissing: true,
      }),
    );

    expect(
      screen.getByRole("combobox", { name: "Micro" }).textContent,
    ).toContain("Rode NT-USB (absent)");
    expect(
      screen.getByText(/micro par défaut de Windows sera utilisé/),
    ).toBeDefined();
  });

  it("« au prochain enregistrement » n'apparaît que pendant un enregistrement", async () => {
    await showPanel(IDLE);
    expect(screen.queryByText("au prochain enregistrement")).toBeNull();

    act(() => pushState({ ...IDLE, isRecording: true, microphoneId: "cam-1" }));

    expect(screen.getByText("au prochain enregistrement")).toBeDefined();
  });
});
