// @vitest-environment jsdom

import { act, cleanup, fireEvent, render } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { EngineHandle } from "@/features/prompter/ui/containers/use-engine";
import { useWheelOverride } from "@/features/prompter/ui/containers/use-wheel-override";

// Sans `globals`, Testing Library ne nettoie pas seul le DOM entre deux tests.
afterEach(() => cleanup());

afterEach(() => {
  cleanup();
  vi.useRealTimers();
});

function fakeEngine(state: "playing" | "paused" = "playing") {
  return {
    snapshot: { wordProgress: 100, elapsedMs: 0, remainingMs: 0, state },
    cursor: { tokenIndex: 0, fraction: 0 },
    play: vi.fn(),
    pause: vi.fn(),
    toggle: vi.fn(),
    setSpeed: vi.fn(),
    seekWord: vi.fn(),
    seekToken: vi.fn(),
    seekSection: vi.fn(),
  } as unknown as EngineHandle & { play: ReturnType<typeof vi.fn> };
}

function Probe({ engine }: { engine: EngineHandle }) {
  const { onWheel, isOverriding } = useWheelOverride({
    engine,
    pixelsPerWord: 20,
  });
  return (
    <div data-testid="zone" data-overriding={isOverriding} onWheel={onWheel} />
  );
}

describe("useWheelOverride", () => {
  it("met la lecture en pause au premier cran de molette", () => {
    vi.useFakeTimers();
    const engine = fakeEngine("playing");
    const { getByTestId } = render(<Probe engine={engine} />);

    fireEvent.wheel(getByTestId("zone"), { deltaY: 40 });

    expect(engine.pause).toHaveBeenCalled();
  });

  it("décale la progression proportionnellement au déplacement", () => {
    vi.useFakeTimers();
    const engine = fakeEngine("playing");
    const { getByTestId } = render(<Probe engine={engine} />);

    fireEvent.wheel(getByTestId("zone"), { deltaY: 40 });

    expect(engine.seekWord).toHaveBeenCalledWith(102);
  });

  it("reprend la lecture après le délai d'inactivité", () => {
    vi.useFakeTimers();
    const engine = fakeEngine("playing");
    const { getByTestId } = render(<Probe engine={engine} />);

    fireEvent.wheel(getByTestId("zone"), { deltaY: 40 });
    act(() => void vi.advanceTimersByTime(2000));

    expect(engine.play).toHaveBeenCalled();
  });

  it("ne relance pas une lecture qui était déjà en pause", () => {
    vi.useFakeTimers();
    const engine = fakeEngine("paused");
    const { getByTestId } = render(<Probe engine={engine} />);

    fireEvent.wheel(getByTestId("zone"), { deltaY: 40 });
    act(() => void vi.advanceTimersByTime(2000));

    expect(engine.play).not.toHaveBeenCalled();
  });

  it("accumule les crans d'une même rafale", () => {
    vi.useFakeTimers();
    const engine = fakeEngine("playing");
    const { getByTestId } = render(<Probe engine={engine} />);
    const zone = getByTestId("zone");

    // Deux crans sans rendu entre les deux : c'est ce que produit un pavé
    // tactile. En relisant `snapshot` à chaque fois, les deux repartiraient de
    // 100 et le texte n'avancerait que d'un cran.
    fireEvent.wheel(zone, { deltaY: 40 });
    fireEvent.wheel(zone, { deltaY: 40 });

    expect(engine.seekWord).toHaveBeenNthCalledWith(1, 102);
    expect(engine.seekWord).toHaveBeenNthCalledWith(2, 104);
    // Et la pause n'est demandée qu'une fois pour tout le geste.
    expect(engine.pause).toHaveBeenCalledTimes(1);
  });

  it("expose l'état de reprise manuelle pendant le geste", () => {
    vi.useFakeTimers();
    const engine = fakeEngine("playing");
    const { getByTestId } = render(<Probe engine={engine} />);
    const zone = getByTestId("zone");

    expect(zone.dataset.overriding).toBe("false");

    fireEvent.wheel(zone, { deltaY: 40 });
    expect(zone.dataset.overriding).toBe("true");

    act(() => void vi.advanceTimersByTime(2000));
    expect(zone.dataset.overriding).toBe("false");
  });

  it("repousse la reprise à chaque nouveau cran", () => {
    vi.useFakeTimers();
    const engine = fakeEngine("playing");
    const { getByTestId } = render(<Probe engine={engine} />);

    fireEvent.wheel(getByTestId("zone"), { deltaY: 40 });
    act(() => void vi.advanceTimersByTime(1500));
    fireEvent.wheel(getByTestId("zone"), { deltaY: 40 });
    act(() => void vi.advanceTimersByTime(1500));

    expect(engine.play).not.toHaveBeenCalled();

    act(() => void vi.advanceTimersByTime(500));
    expect(engine.play).toHaveBeenCalled();
  });
});
