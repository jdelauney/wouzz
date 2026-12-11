// @vitest-environment jsdom

import { act, cleanup, render } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { Countdown } from "@/features/prompter/ui/composites/countdown";

// Sans `globals`, Testing Library ne nettoie pas seul le DOM entre deux tests.
afterEach(() => cleanup());

afterEach(() => {
  vi.useRealTimers();
});

describe("Countdown", () => {
  it("affiche la seconde de départ", () => {
    vi.useFakeTimers();
    const { container } = render(<Countdown seconds={3} onDone={() => {}} />);

    expect(container.textContent).toBe("3");
  });

  it("décrémente chaque seconde", () => {
    vi.useFakeTimers();
    const { container } = render(<Countdown seconds={3} onDone={() => {}} />);

    act(() => void vi.advanceTimersByTime(1000));
    expect(container.textContent).toBe("2");

    act(() => void vi.advanceTimersByTime(1000));
    expect(container.textContent).toBe("1");
  });

  it("appelle onDone à la fin", () => {
    vi.useFakeTimers();
    const onDone = vi.fn();
    render(<Countdown seconds={2} onDone={onDone} />);

    act(() => void vi.advanceTimersByTime(2000));

    expect(onDone).toHaveBeenCalledTimes(1);
  });

  it("appelle onDone immédiatement si la durée est nulle", () => {
    vi.useFakeTimers();
    const onDone = vi.fn();
    render(<Countdown seconds={0} onDone={onDone} />);

    act(() => void vi.advanceTimersByTime(0));

    expect(onDone).toHaveBeenCalledTimes(1);
  });
});
