// @vitest-environment jsdom

import { act, cleanup, renderHook } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { usePrompterFullscreen } from "@/features/prompter/ui/containers/use-prompter-window";

const api = vi.hoisted(() => ({ toggle: vi.fn() }));
vi.mock("@/shared/lib/prompter-api", async (importOriginal) => ({
  ...(await importOriginal<typeof import("@/shared/lib/prompter-api")>()),
  togglePrompterFullscreen: api.toggle,
}));

afterEach(() => cleanup());

describe("usePrompterFullscreen", () => {
  it("suit l'état rendu par le cœur", async () => {
    api.toggle.mockResolvedValue(true);
    const { result } = renderHook(() => usePrompterFullscreen());

    await act(async () => result.current.toggleFullscreen());

    expect(result.current.isFullscreen).toBe(true);
    expect(result.current.fullscreenProblem).toBeNull();
  });

  it("dit l'échec du cœur par un message, puis l'efface au geste réussi", async () => {
    vi.spyOn(console, "error").mockImplementation(() => {});
    api.toggle.mockRejectedValueOnce(new Error("refusé"));
    const { result } = renderHook(() => usePrompterFullscreen());

    await act(async () => result.current.toggleFullscreen());
    expect(result.current.fullscreenProblem).toContain("plein écran");
    expect(result.current.isFullscreen).toBe(false);

    api.toggle.mockResolvedValueOnce(true);
    await act(async () => result.current.toggleFullscreen());
    expect(result.current.fullscreenProblem).toBeNull();
  });
});
