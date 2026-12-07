import { act, cleanup, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { PanelSnapshot } from "@/shared/lib/panel-api";
import * as api from "@/shared/lib/panel-api";
import { Panel } from "./panel";

vi.mock("@/shared/lib/panel-api", () => ({
  fetchPanelPreset: vi.fn(() => Promise.resolve("Tutoriel")),
  fetchPanelSnapshot: vi.fn(),
  listenPanelState: vi.fn(),
  sendPanelAction: vi.fn(() => Promise.resolve()),
  closePanel: vi.fn(() => Promise.resolve()),
  quitFromPanel: vi.fn(() => Promise.resolve()),
}));
vi.mock("@/shared/lib/recording-api", () => ({
  notifyWindowReady: vi.fn(() => Promise.resolve()),
}));

const IDLE: PanelSnapshot = {
  effectsActive: true,
  isRecording: false,
  isPaused: false,
  typingEnabled: false,
  systemSoundEnabled: false,
  captionsEnabled: false,
  cameraChecked: false,
};

let pushState: (snapshot: PanelSnapshot) => void;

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
  beforeEach(() => vi.clearAllMocks());
  afterEach(cleanup);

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

  it("l'avertissement de la frappe est dit avec son interrupteur", async () => {
    await showPanel(IDLE);
    expect(screen.getByText(/mot de passe hors navigateur/)).toBeDefined();
  });

  it("les cases du son du PC, des sous-titres et de la bulle montrent l'instantané et le demandent au cœur", async () => {
    await showPanel({
      ...IDLE,
      systemSoundEnabled: true,
      captionsEnabled: false,
      cameraChecked: true,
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

  it("pendant un enregistrement, le son du PC dit que le changement vaut pour le suivant", async () => {
    await showPanel({ ...IDLE, isRecording: true });
    expect(
      screen.getByRole("switch", {
        name: "Son du PC (au prochain enregistrement)",
      }),
    ).toBeDefined();
  });

  it("l'ordre du focus au clavier suit l'ordre de lecture, jusqu'à « Quitter Wouzz »", async () => {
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
      "Effets",
      "Afficher la frappe",
      "Son du PC (au prochain enregistrement)",
      "Sous-titres",
      "Bulle caméra",
      "Arrêter",
      "Pause",
      "Quitter Wouzz",
    ]);
    expect(focusables.every((element) => element.tabIndex >= 0)).toBe(true);
  });
});
