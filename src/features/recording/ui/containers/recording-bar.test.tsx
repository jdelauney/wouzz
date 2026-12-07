import { act, cleanup, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import * as api from "@/shared/lib/recording-api";
import { RecordingBar } from "./recording-bar";

vi.mock("@/shared/lib/recording-api", () => ({
  listenRecordingStarted: vi.fn(),
  listenVoiceState: vi.fn(),
  listenSystemSoundState: vi.fn(() => Promise.resolve(() => {})),
  notifyWindowReady: vi.fn(() => Promise.resolve()),
  requestStopRecording: vi.fn(() => Promise.resolve()),
}));

type Listener<T> = (value: T) => void;

/** Branche les écouteurs du cœur : le test envoie lui-même « départ » et « état de la voix ». */
function connectCore() {
  const core: {
    start?: Listener<number>;
    voice?: Listener<boolean>;
  } = {};
  vi.mocked(api.listenRecordingStarted).mockImplementation((listener) => {
    core.start = listener;
    return Promise.resolve(() => {});
  });
  vi.mocked(api.listenVoiceState).mockImplementation((listener) => {
    core.voice = listener;
    return Promise.resolve(() => {});
  });
  return core;
}

describe("RecordingBar : voyant du micro", () => {
  beforeEach(() => vi.clearAllMocks());
  afterEach(cleanup);

  it("le micro se débranche : l'icône passe de « Micro actif » à « Sans voix »", async () => {
    const core = connectCore();
    render(<RecordingBar />);
    await vi.waitFor(() => expect(api.notifyWindowReady).toHaveBeenCalled());

    act(() => core.start?.(Date.now()));
    expect(screen.getByRole("img", { name: "Micro actif" })).toBeDefined();

    act(() => core.voice?.(false));
    expect(screen.getByRole("img", { name: "Sans voix" })).toBeDefined();
  });

  it("vidéo démarrée sans voix : l'icône est barrée dès l'apparition de la barre", async () => {
    const core = connectCore();
    render(<RecordingBar />);
    await vi.waitFor(() => expect(api.notifyWindowReady).toHaveBeenCalled());

    act(() => {
      core.start?.(Date.now());
      core.voice?.(false);
    });

    expect(screen.getByRole("img", { name: "Sans voix" })).toBeDefined();
  });
});
