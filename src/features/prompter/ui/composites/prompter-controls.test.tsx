// @vitest-environment jsdom

import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { useState } from "react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { PrompterControls } from "@/features/prompter/ui/composites/prompter-controls";

afterEach(() => cleanup());

const SECTIONS = [
  { id: "s0", title: "Début", ms: 30_000 },
  { id: "s1", title: "Suite", ms: 60_000 },
];

type Overrides = Partial<React.ComponentProps<typeof PrompterControls>>;

/** Comme le conteneur : la barre s'ouvre et se ferme par l'état que `onToggleOpen` bascule. */
function Harness({
  startOpen = false,
  ...overrides
}: Overrides & { startOpen?: boolean }) {
  const [isOpen, setIsOpen] = useState(startOpen);
  return (
    <PrompterControls
      isOpen={isOpen}
      onToggleOpen={() => setIsOpen((open) => !open)}
      isPlaying={false}
      wpm={140}
      fontSize={48}
      elapsedMs={65_000}
      totalMs={125_000}
      remainingMs={60_000}
      sections={SECTIONS}
      currentSectionId="s0"
      isFullscreen={false}
      onToggle={() => {}}
      onRestart={() => {}}
      onChangeSpeed={() => {}}
      onChangeFontSize={() => {}}
      onSeekSection={() => {}}
      onToggleFullscreen={() => {}}
      onWrite={() => {}}
      onReturnFocus={() => {}}
      {...overrides}
    />
  );
}

describe("PrompterControls", () => {
  it("n'montre que l'icône « Commandes » à l'ouverture", () => {
    render(<Harness />);
    const icon = screen.getByRole("button", { name: "Commandes" });

    expect(icon.getAttribute("aria-expanded")).toBe("false");
    expect(icon.getAttribute("aria-controls")).not.toBeNull();
    expect(screen.queryByRole("toolbar")).toBeNull();
    expect(screen.queryByRole("button", { name: /Lecture/ })).toBeNull();
    expect(screen.queryByRole("button", { name: "Écrire" })).toBeNull();
  });

  it("ouvre la barre au clic (l'icône cède sa place) et la referme par la croix", () => {
    render(<Harness />);
    const icon = screen.getByRole("button", { name: "Commandes" });
    const barId = icon.getAttribute("aria-controls");

    fireEvent.click(icon);
    const bar = screen.getByRole("toolbar");
    expect(bar.id).toBe(barId);
    // Collée au bas de la fenêtre, pleine largeur ; l'icône a disparu.
    expect(bar.className).toContain("inset-x-0");
    expect(bar.className).toContain("bottom-0");
    expect(screen.queryByRole("button", { name: "Commandes" })).toBeNull();
    expect(screen.getByRole("button", { name: /Lecture/ })).not.toBeNull();

    const close = screen.getByRole("button", { name: "Fermer les commandes" });
    expect(close.getAttribute("aria-expanded")).toBe("true");
    expect(close.getAttribute("aria-controls")).toBe(barId);
    fireEvent.click(close);

    expect(screen.queryByRole("toolbar")).toBeNull();
    expect(
      screen
        .getByRole("button", { name: "Commandes" })
        .getAttribute("aria-expanded"),
    ).toBe("false");
  });

  it("garde la croix au bout à droite, hors du contenu qui passe à la ligne", () => {
    render(<Harness startOpen />);
    const close = screen.getByRole("button", { name: "Fermer les commandes" });
    const content = screen
      .getByRole("button", { name: /Lecture/ })
      .closest(".flex-wrap") as HTMLElement;

    expect(content.className).toContain("min-w-0");
    expect(content.className).toContain("flex-1");
    expect(content.contains(close)).toBe(false);
    expect(close.className).toContain("shrink-0");
    expect(close.parentElement?.lastElementChild).toBe(close);
  });

  it("ouverte au clavier : le focus va au premier bouton ; fermée au clavier : à l'icône", () => {
    render(<Harness />);

    fireEvent.click(screen.getByRole("button", { name: "Commandes" }), {
      detail: 0,
    });
    expect(document.activeElement).toBe(
      screen.getByRole("button", { name: /Lecture/ }),
    );

    fireEvent.click(
      screen.getByRole("button", { name: "Fermer les commandes" }),
      { detail: 0 },
    );
    expect(document.activeElement).toBe(
      screen.getByRole("button", { name: "Commandes" }),
    );
  });

  it("fermée à la souris : le focus retourne à la zone de lecture", () => {
    const onReturnFocus = vi.fn();
    render(<Harness startOpen onReturnFocus={onReturnFocus} />);

    fireEvent.click(
      screen.getByRole("button", { name: "Fermer les commandes" }),
      { detail: 1 },
    );

    expect(onReturnFocus).toHaveBeenCalled();
    expect(document.activeElement).not.toBe(
      screen.getByRole("button", { name: "Commandes" }),
    );
  });

  it("ne s'ouvre pas au simple survol", () => {
    render(<Harness />);
    const icon = screen.getByRole("button", { name: "Commandes" });

    fireEvent.mouseEnter(icon);
    fireEvent.mouseOver(icon);
    fireEvent.mouseMove(icon);

    expect(screen.queryByRole("toolbar")).toBeNull();
  });

  it("annonce si le clic vient de la souris (le focus retourne alors à la lecture)", () => {
    const onToggleOpen = vi.fn();
    render(<Harness onToggleOpen={onToggleOpen} />);
    const icon = screen.getByRole("button", { name: "Commandes" });

    fireEvent.click(icon, { detail: 1 });
    fireEvent.click(icon, { detail: 0 });

    expect(onToggleOpen.mock.calls).toEqual([[true], [false]]);
  });

  it("montre la lecture, la vitesse en mots par minute et les temps", () => {
    render(<Harness startOpen />);

    expect(screen.getByText("140 mots/min")).not.toBeNull();
    expect(screen.getByTitle("Temps de lecture écoulé").textContent).toBe(
      "1:05",
    );
    expect(screen.getByTitle("Durée totale estimée").textContent).toBe("2:05");
    expect(screen.getByTitle("Temps restant estimé").textContent).toBe(
      "reste 1:00",
    );
  });

  it("propose « Pause » pendant la lecture", () => {
    render(<Harness startOpen isPlaying />);

    expect(screen.getByRole("button", { name: /Pause/ })).not.toBeNull();
    expect(screen.queryByRole("button", { name: /^Lecture/ })).toBeNull();
  });

  it("remonte chaque geste", () => {
    const onToggle = vi.fn();
    const onRestart = vi.fn();
    const onToggleFullscreen = vi.fn();
    const onWrite = vi.fn();
    const onChangeSpeed = vi.fn();
    const onSeekSection = vi.fn();
    render(
      <Harness
        startOpen
        onToggle={onToggle}
        onRestart={onRestart}
        onToggleFullscreen={onToggleFullscreen}
        onWrite={onWrite}
        onChangeSpeed={onChangeSpeed}
        onSeekSection={onSeekSection}
      />,
    );

    fireEvent.click(screen.getByRole("button", { name: /Lecture/ }));
    fireEvent.click(screen.getByRole("button", { name: "Début" }));
    fireEvent.click(screen.getByRole("button", { name: "Plein écran" }));
    fireEvent.click(screen.getByRole("button", { name: "Écrire" }));
    fireEvent.change(screen.getByLabelText(/Vitesse/), {
      target: { value: "200" },
    });
    fireEvent.change(screen.getByLabelText("Section"), {
      target: { value: "s1" },
    });

    expect(onToggle).toHaveBeenCalledTimes(1);
    expect(onRestart).toHaveBeenCalledTimes(1);
    expect(onToggleFullscreen).toHaveBeenCalledTimes(1);
    expect(onWrite).toHaveBeenCalledTimes(1);
    expect(onChangeSpeed).toHaveBeenCalledWith(200);
    expect(onSeekSection).toHaveBeenCalledWith("s1");
  });

  it("n'offre le choix de section que s'il y en a plusieurs", () => {
    render(<Harness startOpen sections={[SECTIONS[0]]} />);

    expect(screen.queryByLabelText("Section")).toBeNull();
  });

  it("garde la taille saisie jusqu'à Entrée, bornée aux réglages", () => {
    const onChangeFontSize = vi.fn();
    render(<Harness startOpen onChangeFontSize={onChangeFontSize} />);
    const field = screen.getByLabelText(/Taille/);

    fireEvent.change(field, { target: { value: "5" } });
    expect(onChangeFontSize).not.toHaveBeenCalled();

    fireEvent.change(field, { target: { value: "9999" } });
    fireEvent.keyDown(field, { key: "Enter" });
    expect(onChangeFontSize).toHaveBeenCalledWith(400);
  });

  it("ne change rien si la taille saisie est celle d'avant", () => {
    const onChangeFontSize = vi.fn();
    render(<Harness startOpen onChangeFontSize={onChangeFontSize} />);
    const field = screen.getByLabelText(/Taille/);

    fireEvent.change(field, { target: { value: "48" } });
    fireEvent.blur(field);

    expect(onChangeFontSize).not.toHaveBeenCalled();
  });

  it("rend le focus à la lecture après un geste à la souris, pas au clavier", () => {
    const onReturnFocus = vi.fn();
    render(<Harness startOpen onReturnFocus={onReturnFocus} />);
    const bar = screen.getByRole("toolbar");
    const restart = screen.getByRole("button", { name: "Début" });

    fireEvent.keyDown(bar, { key: "Enter" });
    fireEvent.click(restart);
    expect(onReturnFocus).not.toHaveBeenCalled();

    fireEvent.pointerDown(bar);
    fireEvent.click(restart);
    expect(onReturnFocus).toHaveBeenCalledTimes(1);
  });

  it("rend le focus à la fin d'un réglage de vitesse ou de section à la souris", () => {
    const onReturnFocus = vi.fn();
    render(<Harness startOpen onReturnFocus={onReturnFocus} />);
    const bar = screen.getByRole("toolbar");

    fireEvent.pointerDown(bar);
    fireEvent.pointerUp(screen.getByLabelText(/Vitesse/));
    fireEvent.change(screen.getByLabelText("Section"), {
      target: { value: "s1" },
    });

    expect(onReturnFocus).toHaveBeenCalledTimes(2);
  });

  it("garde le focus dans la saisie de la taille jusqu'à Entrée, puis le rend", () => {
    const onReturnFocus = vi.fn();
    render(<Harness startOpen onReturnFocus={onReturnFocus} />);
    const field = screen.getByLabelText(/Taille/);

    fireEvent.change(field, { target: { value: "60" } });
    expect(onReturnFocus).not.toHaveBeenCalled();
    fireEvent.keyDown(field, { key: "Enter" });

    expect(onReturnFocus).toHaveBeenCalledTimes(1);
  });

  it("règle la vitesse de 1 en 1", () => {
    render(<Harness startOpen />);

    expect(screen.getByLabelText(/Vitesse/).getAttribute("step")).toBe("1");
  });
});
