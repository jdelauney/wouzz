// @vitest-environment jsdom

import { act, cleanup, renderHook } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { usePrompterPreferences } from "@/features/prompter/ui/containers/use-prompter-preferences";
import {
  DEFAULT_PROMPTER_PREFERENCES,
  type PrompterPreferences,
} from "@/shared/lib/prompter-preferences-api";

const api = vi.hoisted(() => ({
  fetch: vi.fn(),
  save: vi.fn(),
  listen: vi.fn(),
}));
vi.mock("@/shared/lib/prompter-preferences-api", async (importOriginal) => ({
  ...(await importOriginal<
    typeof import("@/shared/lib/prompter-preferences-api")
  >()),
  fetchPrompterPreferences: api.fetch,
  savePrompterPreferences: api.save,
  listenPrompterPreferences: api.listen,
}));

afterEach(() => {
  cleanup();
  vi.useRealTimers();
});

/** Les Réglages (ou l'écho du cœur) préviennent le prompteur d'un changement. */
let announce: (preferences: PrompterPreferences) => void;

const withSpeed = (wpm: number): PrompterPreferences => ({
  ...DEFAULT_PROMPTER_PREFERENCES,
  playback: { ...DEFAULT_PROMPTER_PREFERENCES.playback, wpm },
});

beforeEach(() => {
  vi.useFakeTimers();
  api.fetch.mockReset().mockResolvedValue(DEFAULT_PROMPTER_PREFERENCES);
  api.save.mockReset().mockResolvedValue(undefined);
  api.listen.mockReset().mockImplementation((onChanged) => {
    announce = onChanged;
    return Promise.resolve(() => {});
  });
});

async function open() {
  const hook = renderHook(() => usePrompterPreferences());
  await act(async () => {});
  return hook;
}

describe("usePrompterPreferences", () => {
  it("lit les préférences à l'ouverture", async () => {
    const { result } = await open();

    expect(result.current.preferences?.playback.wpm).toBe(140);
  });

  it("s'ouvre avec les valeurs d'origine si la lecture échoue", async () => {
    vi.spyOn(console, "error").mockImplementation(() => {});
    api.fetch.mockRejectedValue(new Error("illisible"));

    const { result } = await open();

    expect(result.current.preferences).toEqual(DEFAULT_PROMPTER_PREFERENCES);
  });

  it("montre un changement local aussitôt et l'écrit une seule fois après la pause", async () => {
    const { result } = await open();

    act(() => result.current.update(() => withSpeed(150)));
    act(() => result.current.update(() => withSpeed(160)));
    act(() => result.current.update(() => withSpeed(170)));

    expect(result.current.preferences?.playback.wpm).toBe(170);
    expect(api.save).not.toHaveBeenCalled();

    await act(async () => {
      await vi.advanceTimersByTimeAsync(300);
    });

    expect(api.save).toHaveBeenCalledExactlyOnceWith(withSpeed(170));
  });

  it("écrit tout de suite à la fermeture (flush)", async () => {
    const { result } = await open();

    act(() => result.current.update(() => withSpeed(200)));
    await act(async () => {
      await result.current.flush();
    });

    expect(api.save).toHaveBeenCalledExactlyOnceWith(withSpeed(200));
  });

  it("suit un changement venu des Réglages", async () => {
    const { result } = await open();

    act(() => announce(withSpeed(90)));

    expect(result.current.preferences?.playback.wpm).toBe(90);
  });

  it("ignore l'écho d'une valeur plus ancienne pendant un réglage local", async () => {
    const { result } = await open();

    act(() => result.current.update(() => withSpeed(180)));
    // Écho d'une écriture précédente : il ne doit pas faire reculer le curseur.
    act(() => announce(withSpeed(150)));

    expect(result.current.preferences?.playback.wpm).toBe(180);
  });

  it("ne reboucle pas : l'écho de sa propre écriture n'en déclenche pas une autre", async () => {
    const { result } = await open();

    act(() => result.current.update(() => withSpeed(180)));
    await act(async () => {
      await vi.advanceTimersByTimeAsync(300);
    });
    act(() => announce(withSpeed(180)));
    await act(async () => {
      await vi.advanceTimersByTimeAsync(1000);
    });

    expect(api.save).toHaveBeenCalledTimes(1);
    expect(result.current.preferences?.playback.wpm).toBe(180);
  });

  it("garde le changement affiché et le signale si l'écriture échoue", async () => {
    vi.spyOn(console, "error").mockImplementation(() => {});
    api.save.mockRejectedValue(new Error("refusé"));
    const { result } = await open();

    act(() => result.current.update(() => withSpeed(210)));
    await act(async () => {
      await result.current.flush();
    });

    expect(result.current.saveFailed).toBe(true);
    expect(result.current.preferences?.playback.wpm).toBe(210);
  });
});
