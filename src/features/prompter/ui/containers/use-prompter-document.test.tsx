// @vitest-environment jsdom

import { act, cleanup, renderHook } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { usePrompterDocument } from "@/features/prompter/ui/containers/use-prompter-document";
import type {
  PrompterDocument,
  PrompterProgress,
} from "@/shared/lib/prompter-api";

const api = vi.hoisted(() => ({ fetch: vi.fn(), save: vi.fn() }));
vi.mock("@/shared/lib/prompter-api", async (importOriginal) => ({
  ...(await importOriginal<typeof import("@/shared/lib/prompter-api")>()),
  fetchPrompterDocument: api.fetch,
  savePrompterDocument: api.save,
}));

const progressAt = (wordIndex: number): PrompterProgress => ({
  wordIndex,
  contextSnippet: ["un", "deux", "trois"],
  contextOffset: 1,
  sectionTitle: "Début",
});
const DOCUMENT: PrompterDocument = {
  text: "un deux trois",
  progress: progressAt(0),
};

afterEach(() => {
  cleanup();
  vi.useRealTimers();
});

beforeEach(() => {
  vi.useFakeTimers();
  api.fetch.mockReset().mockResolvedValue(DOCUMENT);
  api.save.mockReset().mockResolvedValue(undefined);
});

async function open() {
  const hook = renderHook(() => usePrompterDocument());
  await act(async () => {});
  return hook;
}

describe("usePrompterDocument", () => {
  it("garde la position de lecture après la pause d'écriture, avec le texte", async () => {
    const { result } = await open();

    act(() => result.current.changeProgress(progressAt(2)));
    await act(async () => {
      await vi.advanceTimersByTimeAsync(500);
    });

    expect(api.save).toHaveBeenCalledExactlyOnceWith({
      text: DOCUMENT.text,
      progress: progressAt(2),
    });
  });

  it("n'écrit pas une position qui n'a pas bougé", async () => {
    const { result } = await open();

    act(() => result.current.changeProgress(progressAt(0)));
    await act(async () => {
      await vi.advanceTimersByTimeAsync(1000);
    });

    expect(api.save).not.toHaveBeenCalled();
  });

  it("relit la position du moment à la fermeture, sans attendre la pause", async () => {
    const { result } = await open();
    act(() => result.current.registerProgressSource(() => progressAt(5)));

    let isSaved = false;
    await act(async () => {
      isSaved = await result.current.flush();
    });

    expect(isSaved).toBe(true);
    expect(api.save).toHaveBeenCalledExactlyOnceWith({
      text: DOCUMENT.text,
      progress: progressAt(5),
    });
  });

  it("n'écrit rien à la fermeture quand rien n'a changé", async () => {
    const { result } = await open();
    act(() => result.current.registerProgressSource(() => progressAt(0)));

    await act(async () => {
      await result.current.flush();
    });

    expect(api.save).not.toHaveBeenCalled();
  });

  it("dit l'échec de l'écriture et garde de quoi réessayer", async () => {
    vi.spyOn(console, "error").mockImplementation(() => {});
    api.save.mockRejectedValueOnce(new Error("disque plein"));
    const { result } = await open();
    act(() => result.current.registerProgressSource(() => progressAt(3)));

    let isSaved = true;
    await act(async () => {
      isSaved = await result.current.flush();
    });
    expect(isSaved).toBe(false);
    expect(result.current.problem).toContain("pas pu être enregistré");

    await act(async () => {
      isSaved = await result.current.flush();
    });
    expect(isSaved).toBe(true);
    expect(api.save).toHaveBeenCalledTimes(2);
    expect(result.current.problem).toBeNull();
  });

  it("coupe un collage trop long à la limite sans toucher à la fin du texte", async () => {
    const { result } = await open();
    const typed = `${"a".repeat(20_005)} fin`;

    let kept = "";
    act(() => {
      kept = result.current.changeText(typed, 20_005).text;
    });

    expect(Array.from(kept)).toHaveLength(20_000);
    expect(kept.endsWith(" fin")).toBe(true);
  });
});
