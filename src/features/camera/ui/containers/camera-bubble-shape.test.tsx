// La vidéo de la bulle porte la forme de son cadre : WebView2 ne la découpe pas par le `overflow-hidden`
// du parent, et l'image restait visible dans les coins du carré. Ce test vérifie le rayon de la vidéo.

import { cleanup, render, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
  type BubbleLook,
  fetchBubbleLook,
  listenBubbleLook,
} from "@/shared/lib/camera-api";
import { CameraBubbleWindow } from "./camera-bubble";

vi.mock("@/shared/lib/camera-api", async (importOriginal) => ({
  ...(await importOriginal<typeof import("@/shared/lib/camera-api")>()),
  fetchBubbleLook: vi.fn(),
  listenBubbleLook: vi.fn(),
}));

const getUserMedia = vi.fn();

function fakeStream() {
  return { getTracks: () => [], getVideoTracks: () => [] };
}

function look(overrides: Partial<BubbleLook>): BubbleLook {
  return {
    shape: "round",
    shadowMargin: 0,
    borderWidth: 3,
    borderColor: "#111114",
    cornerPercent: 44,
    cameraName: null,
    isFullscreen: false,
    ...overrides,
  };
}

/** Affiche la bulle avec une forme donnée, et rend la vidéo et son cadre une fois la forme reçue. */
async function renderBubble(value: BubbleLook) {
  vi.mocked(fetchBubbleLook).mockResolvedValue(value);
  vi.mocked(listenBubbleLook).mockResolvedValue(() => undefined);
  const { container } = render(<CameraBubbleWindow />);
  const video = container.querySelector("video");
  if (!(video instanceof HTMLVideoElement)) {
    throw new Error("la bulle ne contient pas de vidéo");
  }
  await waitFor(() => expect(video.style.borderRadius).not.toBe(""));
  return { video, frame: video.parentElement };
}

describe("forme de la vidéo de la bulle", () => {
  beforeEach(() => {
    getUserMedia.mockResolvedValue(fakeStream());
    Object.defineProperty(navigator, "mediaDevices", {
      configurable: true,
      value: { getUserMedia },
    });
    vi.stubGlobal(
      "matchMedia",
      vi.fn(() => ({
        matches: false,
        addEventListener: vi.fn(),
        removeEventListener: vi.fn(),
      })),
    );
  });

  afterEach(() => {
    cleanup();
    vi.resetAllMocks();
    vi.unstubAllGlobals();
    Reflect.deleteProperty(navigator, "mediaDevices");
  });

  it("bulle ronde : la vidéo a le même rayon que le cadre, le disque", async () => {
    const { video, frame } = await renderBubble(look({ shape: "round" }));

    expect(video.style.borderRadius).toBe("9999px");
    expect(frame?.style.borderRadius).toBe(video.style.borderRadius);
  });

  it.each([
    ["carré arrondi", "rounded_square"],
    ["rectangle", "rectangle"],
    ["portrait", "portrait"],
  ] as const)(
    "%s sans contour : la vidéo a le rayon du cadre",
    async (_label, shape) => {
      const { video, frame } = await renderBubble(
        look({ shape, borderWidth: 0 }),
      );

      expect(video.style.borderRadius).toBe(frame?.style.borderRadius);
    },
  );

  it("avec un contour de 12 px : la vidéo a le rayon intérieur du cadre", async () => {
    const { video, frame } = await renderBubble(
      look({ shape: "portrait", borderWidth: 12 }),
    );

    expect(frame?.style.borderWidth).toBe("12px");
    expect(video.style.borderRadius).toContain("- 12px");
  });

  it("le contour prend l'épaisseur et la couleur des Réglages", async () => {
    const { frame } = await renderBubble(
      look({ borderWidth: 6, borderColor: "#f5f5f8" }),
    );

    expect(frame?.style.borderWidth).toBe("6px");
    expect(frame?.style.borderColor).toBe("rgb(245, 245, 248)");
  });

  it("plein écran : la vidéo n'a aucun arrondi, comme le cadre", async () => {
    const { video, frame } = await renderBubble(look({ isFullscreen: true }));

    expect(video.style.borderRadius).toBe("0px");
    expect(frame?.style.borderRadius).toBe("0px");
  });
});
