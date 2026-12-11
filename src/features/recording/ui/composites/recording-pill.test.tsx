import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { RecordingPill } from "./recording-pill";

const noop = () => {};

function renderPill(hasVoice: boolean, isPaused = false) {
  render(
    <RecordingPill
      elapsedSeconds={252}
      hasVoice={hasVoice}
      isPaused={isPaused}
      isStopping={false}
      stopShortcut="Ctrl + Maj + R"
      onPause={noop}
      onResume={noop}
      onStop={noop}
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
        isPaused={false}
        isStopping={false}
        stopShortcut="Ctrl + Maj + R"
        onPause={noop}
        onResume={noop}
        onStop={noop}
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

describe("RecordingPill : pause", () => {
  afterEach(cleanup);

  it("en cours : « REC », voyant qui pulse, bouton « Mettre en pause »", () => {
    renderPill(true);

    expect(screen.getByText("REC")).toBeDefined();
    // « PAUSE » reste dans la case, caché : les lecteurs d'écran n'annoncent que « REC ».
    expect(screen.getByText("PAUSE").getAttribute("aria-hidden")).toBe("true");
    expect(screen.getByText("PAUSE").className).toContain("invisible");
    expect(screen.getByText("REC").className).not.toContain("invisible");
    expect(
      screen.getByRole("button", { name: "Mettre en pause" }),
    ).toBeDefined();
  });

  it("en pause : « PAUSE », voyant ambre fixe, bouton « Reprendre », chrono gardé", () => {
    renderPill(true, true);

    expect(screen.getByText("PAUSE")).toBeDefined();
    // « REC » reste dans la case, caché : les lecteurs d'écran n'annoncent que « PAUSE ».
    expect(screen.getByText("REC").getAttribute("aria-hidden")).toBe("true");
    expect(screen.getByText("REC").className).toContain("invisible");
    expect(screen.getByText("PAUSE").className).not.toContain("invisible");
    expect(
      screen.getByRole("button", { name: "Reprendre l'enregistrement" }),
    ).toBeDefined();
    expect(screen.getByRole("timer").textContent).toContain("04:12");
    // Le voyant est frère de la case « REC » / « PAUSE », qui enveloppe les deux mots.
    const light =
      screen.getByText("PAUSE").parentElement?.previousElementSibling;
    expect(light?.className).toContain("bg-(--alerte)");
    // Fixe : aucune animation, avec ou sans « Réduire les animations ».
    expect(light?.className).not.toContain("animation");
  });

  it("les boutons demandent la pause, la reprise et l'arrêt", () => {
    const onPause = vi.fn();
    const onResume = vi.fn();
    const onStop = vi.fn();
    const props = {
      elapsedSeconds: 1,
      hasVoice: true,
      isStopping: false,
      stopShortcut: "Ctrl + Maj + R",
    };
    const { rerender } = render(
      <RecordingPill
        {...props}
        isPaused={false}
        onPause={onPause}
        onResume={onResume}
        onStop={onStop}
      />,
    );
    fireEvent.click(screen.getByRole("button", { name: "Mettre en pause" }));
    rerender(
      <RecordingPill
        {...props}
        isPaused
        onPause={onPause}
        onResume={onResume}
        onStop={onStop}
      />,
    );
    fireEvent.click(
      screen.getByRole("button", { name: "Reprendre l'enregistrement" }),
    );
    fireEvent.click(screen.getByRole("button", { name: /Arrêter/ }));

    expect([onPause, onResume, onStop].map((f) => f.mock.calls.length)).toEqual(
      [1, 1, 1],
    );
  });
});

describe("RecordingPill : couleur des annotations", () => {
  afterEach(cleanup);

  const red = { id: "rouge", label: "Rouge", hex: "#e9504d" };
  const blue = { id: "bleu", label: "Bleu", hex: "#4d8fe9" };

  function renderWithColor(onChoose: (id: string) => Promise<void>) {
    render(
      <RecordingPill
        elapsedSeconds={5}
        hasVoice
        isPaused={false}
        isStopping={false}
        stopShortcut="Ctrl + Maj + R"
        annotationColor={{ current: red, palette: [red, blue] }}
        onChooseAnnotationColor={onChoose}
        onPause={noop}
        onResume={noop}
        onStop={noop}
      />,
    );
  }

  it("un clic ouvre la liste : la couleur courante est cochée, un choix part au cœur", async () => {
    const onChoose = vi.fn(() => Promise.resolve());
    renderWithColor(onChoose);

    fireEvent.click(
      screen.getByRole("button", { name: "Couleur des annotations : Rouge" }),
    );
    expect(
      screen.getByRole("radio", { name: "Rouge" }).getAttribute("aria-checked"),
    ).toBe("true");
    fireEvent.click(screen.getByRole("radio", { name: "Bleu" }));

    expect(onChoose).toHaveBeenCalledWith("bleu");
    await vi.waitFor(() => expect(screen.queryByRole("radio")).toBeNull());
  });

  it("Échap ferme la liste sans rien choisir", () => {
    const onChoose = vi.fn(() => Promise.resolve());
    renderWithColor(onChoose);

    fireEvent.click(
      screen.getByRole("button", { name: "Couleur des annotations : Rouge" }),
    );
    fireEvent.keyDown(screen.getByRole("radio", { name: "Rouge" }), {
      key: "Escape",
    });

    expect(screen.queryByRole("radio")).toBeNull();
    expect(onChoose).not.toHaveBeenCalled();
  });
});
