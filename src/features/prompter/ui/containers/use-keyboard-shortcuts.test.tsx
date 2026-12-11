// @vitest-environment jsdom

import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { useKeyboardShortcuts } from "@/features/prompter/ui/containers/use-keyboard-shortcuts";

afterEach(() => cleanup());

function Probe({ onAction }: { onAction: (kind: string) => void }) {
  useKeyboardShortcuts(140, (action) => onAction(action.kind));
  return (
    <div>
      <button type="button">Un bouton</button>
      <input aria-label="Champ" />
    </div>
  );
}

describe("useKeyboardShortcuts", () => {
  it("Espace lance ou arrête la lecture", () => {
    const onAction = vi.fn();
    render(<Probe onAction={onAction} />);

    fireEvent.keyDown(window, { key: " " });

    expect(onAction).toHaveBeenCalledExactlyOnceWith("toggle");
  });

  it("laisse Espace au bouton qui a le focus : un seul geste, pas deux", () => {
    const onAction = vi.fn();
    render(<Probe onAction={onAction} />);

    fireEvent.keyDown(screen.getByRole("button", { name: "Un bouton" }), {
      key: " ",
    });

    expect(onAction).not.toHaveBeenCalled();
  });

  it("laisse la saisie dans un champ tranquille", () => {
    const onAction = vi.fn();
    render(<Probe onAction={onAction} />);

    fireEvent.keyDown(screen.getByLabelText("Champ"), { key: "m" });

    expect(onAction).not.toHaveBeenCalled();
  });

  it("garde les autres touches sur un bouton (flèches, Début, M)", () => {
    const onAction = vi.fn();
    render(<Probe onAction={onAction} />);
    const bouton = screen.getByRole("button", { name: "Un bouton" });

    fireEvent.keyDown(bouton, { key: "ArrowRight" });
    fireEvent.keyDown(bouton, { key: "Home" });
    fireEvent.keyDown(bouton, { key: "m" });

    expect(onAction.mock.calls).toEqual([
      ["seekLine"],
      ["reset"],
      ["toggleMirror"],
    ]);
  });
});
