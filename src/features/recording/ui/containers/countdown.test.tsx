import { act, cleanup, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { Countdown } from "./countdown";

vi.mock("@/shared/lib/recording-api", () => ({
  notifyWindowReady: vi.fn(() => Promise.resolve()),
}));

function mockReducedMotion(isReduced: boolean) {
  vi.stubGlobal(
    "matchMedia",
    vi.fn(() => ({
      matches: isReduced,
      addEventListener: vi.fn(),
      removeEventListener: vi.fn(),
    })),
  );
}

describe("Countdown", () => {
  beforeEach(() => vi.useFakeTimers());
  afterEach(() => {
    cleanup();
    vi.useRealTimers();
    vi.unstubAllGlobals();
  });

  it("affiche 3, 2, 1 l'un après l'autre avec « Réduire les animations »", () => {
    mockReducedMotion(true);
    render(<Countdown />);
    expect(screen.getByText("3")).toBeDefined();

    act(() => vi.advanceTimersByTime(1000));
    expect(screen.getByText("2")).toBeDefined();
    expect(screen.queryByText("3")).toBeNull();

    act(() => vi.advanceTimersByTime(1000));
    expect(screen.getByText("1")).toBeDefined();
    expect(screen.queryByText("2")).toBeNull();
  });

  it("garde les trois chiffres animés sans réduction", () => {
    mockReducedMotion(false);
    render(<Countdown />);
    expect(screen.getAllByText(/^[123]$/)).toHaveLength(3);
  });
});
