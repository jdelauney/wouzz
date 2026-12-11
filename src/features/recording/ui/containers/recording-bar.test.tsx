import {
  act,
  cleanup,
  fireEvent,
  render,
  screen,
} from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import * as api from "@/shared/lib/recording-api";
import { RecordingBar } from "./recording-bar";

vi.mock("@/shared/lib/recording-api", () => ({
  fetchAnnotationColor: vi.fn(() => {
    const red = { id: "rouge", label: "Rouge", hex: "#e9504d" };
    return Promise.resolve({ current: red, palette: [red] });
  }),
  chooseAnnotationColor: vi.fn(() => Promise.resolve()),
  listenRecordingStarted: vi.fn(),
  listenVoiceState: vi.fn(),
  listenSystemSoundState: vi.fn(() => Promise.resolve(() => {})),
  listenPauseState: vi.fn(),
  requestPauseRecording: vi.fn(() => Promise.resolve()),
  requestResumeRecording: vi.fn(() => Promise.resolve()),
  notifyWindowReady: vi.fn(() => Promise.resolve()),
  requestStopRecording: vi.fn(() => Promise.resolve()),
}));

type Listener<T> = (value: T) => void;

/** Branche les écouteurs du cœur : le test envoie lui-même « départ » et « état de la voix ». */
function connectCore() {
  const core: {
    start?: Listener<number>;
    voice?: Listener<boolean>;
    pause?: Listener<api.PauseState>;
  } = {};
  vi.mocked(api.listenRecordingStarted).mockImplementation((listener) => {
    core.start = listener;
    return Promise.resolve(() => {});
  });
  vi.mocked(api.listenVoiceState).mockImplementation((listener) => {
    core.voice = listener;
    return Promise.resolve(() => {});
  });
  vi.mocked(api.listenPauseState).mockImplementation((listener) => {
    core.pause = listener;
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

describe("RecordingBar : pause", () => {
  beforeEach(() => vi.clearAllMocks());
  afterEach(cleanup);

  it("pause à 03:40 : « PAUSE », chrono figé ; reprise : il repart de 03:40", async () => {
    vi.useFakeTimers({ toFake: ["Date", "setInterval", "clearInterval"] });
    const core = connectCore();
    render(<RecordingBar />);
    await vi.waitFor(() => expect(api.notifyWindowReady).toHaveBeenCalled());

    act(() => core.start?.(Date.now() - 220_000));
    act(() => core.pause?.({ isPaused: true, recordedMilliseconds: 220_000 }));
    expect(screen.getByText("PAUSE")).toBeDefined();
    expect(screen.getByRole("timer").textContent).toContain("03:40");

    // 30 secondes passent en pause : le chrono ne bouge pas.
    act(() => vi.advanceTimersByTime(30_000));
    expect(screen.getByRole("timer").textContent).toContain("03:40");

    act(() => core.pause?.({ isPaused: false, recordedMilliseconds: 220_000 }));
    expect(screen.getByText("REC")).toBeDefined();
    act(() => vi.advanceTimersByTime(5_000));
    expect(screen.getByRole("timer").textContent).toContain("03:45");
    vi.useRealTimers();
  });

  it("« Mettre en pause » puis « Reprendre » appellent le cœur", async () => {
    const core = connectCore();
    render(<RecordingBar />);
    await vi.waitFor(() => expect(api.notifyWindowReady).toHaveBeenCalled());
    act(() => core.start?.(Date.now()));

    fireEvent.click(screen.getByRole("button", { name: "Mettre en pause" }));
    expect(api.requestPauseRecording).toHaveBeenCalledTimes(1);

    act(() => core.pause?.({ isPaused: true, recordedMilliseconds: 1000 }));
    fireEvent.click(
      screen.getByRole("button", { name: "Reprendre l'enregistrement" }),
    );
    expect(api.requestResumeRecording).toHaveBeenCalledTimes(1);
  });
});
