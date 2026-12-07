import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { RecordingPill } from "./recording-pill";

function renderPill(hasVoice: boolean) {
  render(
    <RecordingPill
      elapsedSeconds={252}
      hasVoice={hasVoice}
      isStopping={false}
      onStop={() => {}}
    />,
  );
}

describe("RecordingPill : voyant du micro", () => {
  afterEach(cleanup);

  it("avec voix : l'icône dit « Micro actif »", () => {
    renderPill(true);

    expect(screen.getByRole("img", { name: "Micro actif" })).toBeDefined();
    expect(screen.queryByRole("img", { name: "Sans voix" })).toBeNull();
  });

  it("sans voix : l'icône est barrée et grisée, et dit « Sans voix »", () => {
    renderPill(false);

    const mic = screen.getByRole("img", { name: "Sans voix" });
    expect(screen.queryByRole("img", { name: "Micro actif" })).toBeNull();
    expect(mic.getAttribute("title")).toBe("Sans voix");
    // La barre oblique est un pseudo-élément (`after:`), comme dans la maquette : on vérifie
    // ses classes, que jsdom ne peut pas dessiner.
    expect(mic.className).toContain("text-(--desactive-texte)");
    expect(mic.className).toContain("after:-rotate-45");
  });
});

describe("RecordingPill : voyant du son du PC", () => {
  afterEach(cleanup);

  it("son du PC enregistré : une icône de haut-parleur le dit", () => {
    render(
      <RecordingPill
        elapsedSeconds={5}
        hasVoice
        hasSystemSound
        isStopping={false}
        onStop={() => {}}
      />,
    );

    expect(
      screen.getByRole("img", { name: "Son du PC enregistré" }),
    ).toBeDefined();
  });

  it("sans le son du PC : pas d'icône de haut-parleur", () => {
    renderPill(true);

    expect(
      screen.queryByRole("img", { name: "Son du PC enregistré" }),
    ).toBeNull();
  });
});
