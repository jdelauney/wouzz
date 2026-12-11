import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { NumberCombobox } from "./number-combobox";

const OPTIONS = [24, 54, 120];

function show(onCommit = vi.fn(), value = 54) {
  const onEscape = vi.fn();
  window.addEventListener("keydown", onEscape);
  render(
    <NumberCombobox
      label="Taille"
      value={value}
      options={OPTIONS}
      min={24}
      max={120}
      unit="px"
      onCommit={onCommit}
    />,
  );
  return {
    onCommit,
    onEscape,
    input: screen.getByRole("combobox", { name: "Taille" }),
  };
}

describe("NumberCombobox", () => {
  afterEach(cleanup);

  it("montre toutes les valeurs à l'ouverture, même avec un nombre déjà saisi", () => {
    const { input } = show();

    fireEvent.click(input);

    expect(input.getAttribute("aria-expanded")).toBe("true");
    expect(screen.getAllByRole("option").map((o) => o.textContent)).toEqual([
      "24",
      "54",
      "120",
    ]);
    expect(screen.getByText("px")).toBeDefined();
  });

  it("une valeur choisie à la flèche et à Entrée est validée", () => {
    const { input, onCommit } = show();

    fireEvent.keyDown(input, { key: "ArrowDown" });
    fireEvent.keyDown(input, { key: "ArrowDown" });
    expect(input.getAttribute("aria-activedescendant")).toBe(
      screen.getAllByRole("option")[2].id,
    );
    fireEvent.keyDown(input, { key: "Enter" });

    expect(onCommit).toHaveBeenCalledWith(120);
    expect(screen.queryByRole("listbox")).toBeNull();
  });

  it("la saisie n'est validée ni à chaque chiffre, ni avant Entrée", () => {
    const { input, onCommit } = show();

    fireEvent.change(input, { target: { value: "8" } });
    fireEvent.change(input, { target: { value: "80" } });
    expect(onCommit).not.toHaveBeenCalled();
    fireEvent.keyDown(input, { key: "Enter" });

    expect(onCommit).toHaveBeenCalledOnce();
    expect(onCommit).toHaveBeenCalledWith(80);
  });

  it("une valeur tapée liste ouverte prime sur l'option active", () => {
    const { input, onCommit } = show();
    fireEvent.click(input);

    fireEvent.change(input, { target: { value: "80" } });
    fireEvent.keyDown(input, { key: "Enter" });

    expect(onCommit).toHaveBeenCalledWith(80);
  });

  it("n'affiche rien d'autre que l'unité tant qu'il n'y a pas d'erreur", () => {
    show();

    expect(document.body.textContent).toBe("px");
  });

  it("la perte du focus valide la saisie", () => {
    const { input, onCommit } = show();

    fireEvent.change(input, { target: { value: "90" } });
    fireEvent.blur(input);

    expect(onCommit).toHaveBeenCalledWith(90);
  });

  it("hors bornes : message, valeur précédente gardée", () => {
    const { input, onCommit } = show();

    fireEvent.change(input, { target: { value: "500" } });
    fireEvent.keyDown(input, { key: "Enter" });

    expect(onCommit).not.toHaveBeenCalled();
    expect(screen.getByRole("alert").textContent).toBe("Entre 24 et 120 px");
    expect((input as HTMLInputElement).value).toBe("54");
  });

  it("Échap dans la liste ouverte la ferme sans atteindre la fenêtre", () => {
    const { input, onEscape } = show();
    fireEvent.click(input);

    fireEvent.keyDown(input, { key: "Escape" });

    expect(screen.queryByRole("listbox")).toBeNull();
    expect(onEscape).not.toHaveBeenCalled();

    fireEvent.keyDown(input, { key: "Escape" });
    expect(onEscape).toHaveBeenCalledOnce();
  });

  it("un clic sur une valeur de la liste la valide", () => {
    const { input, onCommit } = show();
    fireEvent.click(input);

    fireEvent.click(screen.getByRole("option", { name: "24" }));

    expect(onCommit).toHaveBeenCalledWith(24);
  });
});
