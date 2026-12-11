// @vitest-environment jsdom

import { cleanup, render } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { Prompter } from "@/features/prompter/ui/containers/prompter";
import { DEFAULT_PROMPTER_PREFERENCES } from "@/shared/lib/prompter-preferences-api";

const hooks = vi.hoisted(() => ({
  flushDocument: vi.fn(),
  flushPreferences: vi.fn(),
  windowFlush: undefined as undefined | (() => Promise<boolean>),
}));

vi.mock("@/features/prompter/ui/containers/use-prompter-document", () => ({
  usePrompterDocument: () => ({
    document: {
      text: "un deux",
      progress: {
        wordIndex: 0,
        contextSnippet: [],
        contextOffset: 0,
        sectionTitle: "",
      },
    },
    problem: null,
    changeText: vi.fn(),
    changeProgress: vi.fn(),
    registerProgressSource: vi.fn(),
    flush: hooks.flushDocument,
  }),
}));
vi.mock("@/features/prompter/ui/containers/use-prompter-preferences", () => ({
  usePrompterPreferences: () => ({
    preferences: DEFAULT_PROMPTER_PREFERENCES,
    saveFailed: false,
    update: vi.fn(),
    flush: hooks.flushPreferences,
  }),
}));
vi.mock("@/features/prompter/ui/containers/use-prompter-window", () => ({
  usePrompterWindow: (_ready: boolean, flush: () => Promise<boolean>) => {
    hooks.windowFlush = flush;
    return () => {};
  },
  usePrompterFullscreen: () => ({
    isFullscreen: false,
    toggleFullscreen: () => {},
    fullscreenProblem: null,
  }),
  useGlobalToggle: () => {},
  useGlobalRestart: () => {},
}));

afterEach(() => cleanup());

describe("Prompter : fermeture", () => {
  it("lance l'écriture du texte sans attendre celle des réglages, et suit celle du texte", async () => {
    // Les réglages ne répondent jamais tant qu'on ne les libère pas.
    let releasePreferences: () => void = () => {};
    hooks.flushPreferences.mockReturnValue(
      new Promise<void>((resolve) => {
        releasePreferences = resolve;
      }),
    );
    hooks.flushDocument.mockResolvedValue(false);

    render(<Prompter />);
    const closing = hooks.windowFlush?.();

    // Le texte est déjà parti, avant la fin des réglages.
    expect(hooks.flushDocument).toHaveBeenCalledTimes(1);
    expect(hooks.flushPreferences).toHaveBeenCalledTimes(1);

    releasePreferences();
    // C'est le résultat du texte qui autorise (ou non) la fermeture.
    await expect(closing).resolves.toBe(false);
  });
});
