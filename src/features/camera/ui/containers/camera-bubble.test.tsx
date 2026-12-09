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

    expect(opened).toEqual({ stream: chosen, isFallback: false });
    expect(getUserMedia).toHaveBeenLastCalledWith({
      video: { deviceId: { exact: "usb" } },
      audio: false,
    });
  });

  function stream(deviceId: string) {
    const track = { stop: vi.fn(), getSettings: () => ({ deviceId }) };
    return {
      id: `stream-${deviceId}`,
      track,
      getVideoTracks: () => [track],
      getTracks: () => [track],
    };
  }

  it("caméra choisie introuvable : la caméra par défaut reste, avec l'annonce du repli", async () => {
    const byDefault = stream("int");
    getUserMedia.mockResolvedValueOnce(byDefault);
    enumerateDevices.mockResolvedValue([
      { kind: "videoinput", label: "Caméra intégrée", deviceId: "int" },
    ]);

    const opened = await openWebcam("Caméra USB Lumo");

    expect(opened).toEqual({ stream: byDefault, isFallback: true });
  });

  it("caméra choisie qui refuse de s'ouvrir : la caméra par défaut est rouverte, avec l'annonce du repli", async () => {
    const byDefault = stream("int");
    const reopened = stream("int");
    getUserMedia
      .mockResolvedValueOnce(byDefault)
      .mockRejectedValueOnce(new DOMException("occupée", "NotReadableError"))
      .mockResolvedValueOnce(reopened);
    enumerateDevices.mockResolvedValue([
      { kind: "videoinput", label: "NVIDIA Broadcast", deviceId: "nv" },
    ]);
    vi.spyOn(console, "error").mockImplementation(() => undefined);

    const opened = await openWebcam("NVIDIA Broadcast");

    expect(opened).toEqual({ stream: reopened, isFallback: true });
    expect(byDefault.track.stop).toHaveBeenCalled();
    expect(getUserMedia).toHaveBeenLastCalledWith({
      video: true,
      audio: false,
    });
  });

  it("caméra choisie refusée et caméra par défaut refusée aussi : l'erreur remonte (la bulle se ferme)", async () => {
    getUserMedia
      .mockResolvedValueOnce(stream("int"))
      .mockRejectedValueOnce(new DOMException("occupée", "NotReadableError"))
      .mockRejectedValueOnce(new DOMException("refusée", "NotAllowedError"));
    enumerateDevices.mockResolvedValue([
      { kind: "videoinput", label: "NVIDIA Broadcast", deviceId: "nv" },
    ]);
    vi.spyOn(console, "error").mockImplementation(() => undefined);

    await expect(openWebcam("NVIDIA Broadcast")).rejects.toMatchObject({
      name: "NotAllowedError",
    });
  });

  it("libellé proche (casse, suffixe matériel) : la caméra choisie est reconnue, sans repli", async () => {
    const chosen = stream("nv");
    getUserMedia
      .mockResolvedValueOnce(stream("int"))
      .mockResolvedValueOnce(chosen);
    enumerateDevices.mockResolvedValue([
      {
        kind: "videoinput",
        label: "nvidia broadcast camera (0955:7210)",
        deviceId: "nv",
      },
    ]);

    const opened = await openWebcam("NVIDIA Broadcast");

    expect(opened).toEqual({ stream: chosen, isFallback: false });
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
