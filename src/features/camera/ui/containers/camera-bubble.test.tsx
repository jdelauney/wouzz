import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { openWebcam } from "./camera-bubble";

// Les fonctions de la WebView (caméras, flux) sont remplacées : seul l'ordre des appels compte ici.
const getUserMedia = vi.fn();
const enumerateDevices = vi.fn();

describe("openWebcam", () => {
  beforeEach(() => {
    vi.resetAllMocks();
    vi.stubGlobal("navigator", {
      mediaDevices: { getUserMedia, enumerateDevices },
    });
  });
  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it("caméra par défaut occupée : la caméra choisie par son nom prend sa place", async () => {
    const chosen = { id: "usb-stream" };
    getUserMedia
      .mockRejectedValueOnce(new DOMException("occupée", "NotReadableError"))
      .mockResolvedValueOnce(chosen);
    enumerateDevices.mockResolvedValue([
      { kind: "videoinput", label: "Caméra USB Lumo", deviceId: "usb" },
    ]);

    const opened = await openWebcam("Caméra USB Lumo");

    expect(opened).toEqual({ stream: chosen, isChosenMissing: false });
    expect(getUserMedia).toHaveBeenLastCalledWith({
      video: { deviceId: { exact: "usb" } },
      audio: false,
    });
  });

  it("caméra par défaut occupée et caméra choisie absente : l'erreur d'origine est signalée", async () => {
    getUserMedia.mockRejectedValueOnce(
      new DOMException("occupée", "NotReadableError"),
    );
    enumerateDevices.mockResolvedValue([
      { kind: "videoinput", label: "Caméra intégrée", deviceId: "int" },
    ]);

    await expect(openWebcam("Caméra USB Lumo")).rejects.toMatchObject({
      name: "NotReadableError",
    });
    expect(getUserMedia).toHaveBeenCalledTimes(1);
  });
});
