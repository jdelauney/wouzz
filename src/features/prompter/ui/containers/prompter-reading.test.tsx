// @vitest-environment jsdom

import {
  act,
  cleanup,
  fireEvent,
  render,
  screen,
} from "@testing-library/react";
import { useState } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { parse } from "@/features/prompter/domain/markdown-parse";
import { buildProgress } from "@/features/prompter/domain/resume-point";
import { PrompterReading } from "@/features/prompter/ui/containers/prompter-reading";
import type { ProgressSource } from "@/features/prompter/ui/containers/use-prompter-document";
import {
  DEFAULT_PROMPTER_PREFERENCES,
  type PrompterPreferences,
} from "@/shared/lib/prompter-preferences-api";

// Les écoutes d'événements du cœur n'existent pas hors de Tauri.
vi.mock("@/shared/lib/prompter-api", () => ({
  listenToggleRequested: () => Promise.resolve(() => {}),
  listenRestartRequested: () => Promise.resolve(() => {}),
}));

const TEXT = "un deux trois quatre cinq six sept huit neuf dix onze douze";
const DOC = parse(TEXT);
const NO_COUNTDOWN: PrompterPreferences = {
  ...DEFAULT_PROMPTER_PREFERENCES,
  playback: { ...DEFAULT_PROMPTER_PREFERENCES.playback, countdownSec: 0 },
};

beforeEach(() => {
  vi.stubGlobal(
    "ResizeObserver",
    class {
      observe() {}
      unobserve() {}
      disconnect() {}
    },
  );
});

afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
});

type Overrides = {
  preferences?: PrompterPreferences;
  problem?: string | null;
  progress?: ReturnType<typeof buildProgress>;
  onChangePreferences?: (
    change: (current: PrompterPreferences) => PrompterPreferences,
  ) => void;
  onChangeProgress?: (progress: ReturnType<typeof buildProgress>) => void;
  registerProgressSource?: (source: ProgressSource | null) => void;
  onToggleFullscreen?: () => void;
  onWrite?: () => void;
};

function Harness(overrides: Overrides) {
  const [isControlsOpen, setIsControlsOpen] = useState(false);
  return (
    <PrompterReading
      text={TEXT}
      progress={overrides.progress ?? buildProgress(DOC, 0)}
      preferences={overrides.preferences ?? NO_COUNTDOWN}
      onChangePreferences={overrides.onChangePreferences ?? (() => {})}
      onChangeProgress={overrides.onChangeProgress ?? (() => {})}
      registerProgressSource={overrides.registerProgressSource ?? (() => {})}
      problem={overrides.problem ?? null}
      isControlsOpen={isControlsOpen}
      onChangeControlsOpen={setIsControlsOpen}
      isFullscreen={false}
      onToggleFullscreen={overrides.onToggleFullscreen ?? (() => {})}
      onClose={() => {}}
      onWrite={overrides.onWrite ?? (() => {})}
    />
  );
}

/** Applique à la main le changement que le conteneur ferait aux préférences. */
function applied(spy: ReturnType<typeof vi.fn>): PrompterPreferences {
  return spy.mock.calls[spy.mock.calls.length - 1]?.[0](NO_COUNTDOWN);
}

describe("PrompterReading", () => {
  it("n'affiche que l'icône « Commandes » et donne le focus à la zone de lecture", () => {
    render(<Harness />);

    expect(screen.getByRole("button", { name: "Commandes" })).not.toBeNull();
    expect(screen.queryByRole("toolbar")).toBeNull();
    expect(document.activeElement).toBe(screen.getByLabelText("Texte à lire"));
  });

  it("garde le message d'échec visible, barre fermée", () => {
    render(<Harness problem="Le texte n'a pas pu être enregistré." />);

    expect(screen.getByRole("alert").textContent).toContain("pas pu");
    expect(screen.queryByRole("toolbar")).toBeNull();
  });

  it("place le message d'échec en haut, sous la barre de titre, jamais sous la barre de commandes", () => {
    render(<Harness problem="échec" />);
    fireEvent.click(screen.getByRole("button", { name: "Commandes" }));

    const alert = screen.getByRole("alert");
    expect(alert.className).toContain("top-12");
    expect(alert.className).not.toContain("bottom-");
  });

  it("applique l'opacité de la fenêtre au titre et au texte, pas aux commandes ni aux messages", () => {
    const preferences = {
      ...NO_COUNTDOWN,
      appearance: { ...NO_COUNTDOWN.appearance, windowOpacity: 0.5 },
    };
    const { container } = render(
      <Harness preferences={preferences} problem="échec" />,
    );
    const dimmed = container.querySelector(
      "[data-role='dimmed']",
    ) as HTMLElement;

    expect(dimmed.style.opacity).toBe("0.5");
    expect(dimmed.contains(screen.getByLabelText("Texte à lire"))).toBe(true);
    expect(
      dimmed.contains(screen.getByRole("button", { name: "Commandes" })),
    ).toBe(false);
    expect(dimmed.contains(screen.getByRole("alert"))).toBe(false);
  });

  it("ne rend jamais la fenêtre invisible, même avec une opacité trop basse", () => {
    const preferences = {
      ...NO_COUNTDOWN,
      appearance: { ...NO_COUNTDOWN.appearance, windowOpacity: 0 },
    };
    const { container } = render(<Harness preferences={preferences} />);
    const dimmed = container.querySelector(
      "[data-role='dimmed']",
    ) as HTMLElement;

    expect(dimmed.style.opacity).toBe("0.2");
  });

  it("M inverse le miroir, flèche haut accélère de 5 mots par minute", () => {
    const onChangePreferences = vi.fn();
    render(<Harness onChangePreferences={onChangePreferences} />);

    fireEvent.keyDown(window, { key: "m" });
    expect(applied(onChangePreferences).appearance.mirror).toBe(true);

    fireEvent.keyDown(window, { key: "ArrowUp" });
    expect(applied(onChangePreferences).playback.wpm).toBe(145);
  });

  it("F11 demande le plein écran", () => {
    const onToggleFullscreen = vi.fn();
    render(<Harness onToggleFullscreen={onToggleFullscreen} />);

    fireEvent.keyDown(window, { key: "F11" });

    expect(onToggleFullscreen).toHaveBeenCalledTimes(1);
  });

  it("Espace lance la lecture sans bouton visible (la barre dit « Pause »)", () => {
    render(<Harness />);

    fireEvent.keyDown(window, { key: " " });
    fireEvent.click(screen.getByRole("button", { name: "Commandes" }));

    expect(screen.getByRole("button", { name: /Pause/ })).not.toBeNull();
  });

  it("garde la position à la sortie de la vue et la rend à la fermeture de la fenêtre", () => {
    const onChangeProgress = vi.fn();
    let source: ProgressSource | null = null;
    const { unmount } = render(
      <Harness
        progress={buildProgress(DOC, 4)}
        onChangeProgress={onChangeProgress}
        registerProgressSource={(next) => {
          source = next;
        }}
      />,
    );

    // US-036-6 – La lecture reprend où elle s'était arrêtée : à la position gardée, pas au début.
    expect((source as ProgressSource | null)?.()?.wordIndex).toBe(4);

    unmount();

    expect(onChangeProgress).toHaveBeenCalledWith(
      expect.objectContaining({ wordIndex: 4 }),
    );
    expect(source).toBeNull();
  });

  it("repart du début quand le texte avait été lu jusqu'au bout", () => {
    let source: ProgressSource | null = null;
    render(
      <Harness
        progress={buildProgress(DOC, DOC.tokens.length - 1)}
        registerProgressSource={(next) => {
          source = next;
        }}
      />,
    );

    expect((source as ProgressSource | null)?.()?.wordIndex).toBe(0);
  });

  it("garde la position toutes les 5 s pendant la lecture, et à la pause", () => {
    vi.useFakeTimers();
    try {
      const onChangeProgress = vi.fn();
      // 20 mots par minute : le texte ne finit pas pendant le test.
      const slow = {
        ...NO_COUNTDOWN,
        playback: { ...NO_COUNTDOWN.playback, wpm: 20 },
      };
      render(
        <Harness preferences={slow} onChangeProgress={onChangeProgress} />,
      );

      fireEvent.keyDown(window, { key: " " });
      onChangeProgress.mockClear();
      act(() => vi.advanceTimersByTime(5000));
      expect(onChangeProgress).toHaveBeenCalledTimes(1);

      fireEvent.keyDown(window, { key: " " });
      expect(onChangeProgress).toHaveBeenCalledTimes(2);
    } finally {
      vi.useRealTimers();
    }
  });

  it("fait du compte à rebours le départ de la lecture", () => {
    vi.useFakeTimers();
    try {
      const preferences = {
        ...NO_COUNTDOWN,
        playback: { ...NO_COUNTDOWN.playback, countdownSec: 2 },
      };
      const { container } = render(<Harness preferences={preferences} />);

      fireEvent.keyDown(window, { key: " " });
      expect(container.querySelector("[data-role='countdown']")).not.toBeNull();

      act(() => vi.advanceTimersByTime(2100));
      expect(container.querySelector("[data-role='countdown']")).toBeNull();
    } finally {
      vi.useRealTimers();
    }
  });
});
