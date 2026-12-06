import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import * as api from "@/shared/lib/onboarding-api";
import { Onboarding } from "./onboarding";

vi.mock("@/shared/lib/onboarding-api", () => ({
  notifyOnboardingReady: vi.fn(() => Promise.resolve()),
  finishOnboarding: vi.fn(() => Promise.resolve()),
  quitOnboarding: vi.fn(() => Promise.resolve()),
}));

describe("Onboarding", () => {
  beforeEach(() => vi.clearAllMocks());
  afterEach(cleanup);

  it("étape 1 : le préréglage « Tutoriel » est choisi, sans « Précédent »", () => {
    render(<Onboarding />);

    expect(screen.getByText("Bienvenue dans Wouzz")).toBeDefined();
    expect(screen.getByText("1 / 2")).toBeDefined();
    const choice = screen.getByRole("radio") as HTMLInputElement;
    expect(choice.checked).toBe(true);
    expect(screen.getAllByRole("listitem")).toHaveLength(5);
    expect(screen.queryByRole("button", { name: "Précédent" })).toBeNull();
    expect(document.activeElement).toBe(
      screen.getByRole("button", { name: "Suivant" }),
    );
  });

  it("« Suivant » mène au rappel de démarrage, « Précédent » revient", () => {
    render(<Onboarding />);

    fireEvent.click(screen.getByRole("button", { name: "Suivant" }));
    expect(screen.getByText("2 / 2")).toBeDefined();
    expect(
      screen.getByText(
        (_, node) =>
          node?.tagName === "P" &&
          node.textContent ===
            "Démarrez un enregistrement depuis l'icône près de l'horloge, ou avec Ctrl + Maj + R",
      ),
    ).toBeDefined();
    expect(api.finishOnboarding).not.toHaveBeenCalled();

    fireEvent.click(screen.getByRole("button", { name: "Précédent" }));
    expect(screen.getByText("Bienvenue dans Wouzz")).toBeDefined();
  });

  it("« Terminer » prévient le cœur une seule fois", () => {
    render(<Onboarding />);
    fireEvent.click(screen.getByRole("button", { name: "Suivant" }));

    const finish = screen.getByRole("button", { name: "Terminer" });
    fireEvent.click(finish);
    fireEvent.click(finish);
    expect(api.finishOnboarding).toHaveBeenCalledOnce();
  });

  it("la croix dit qu'elle ferme Wouzz et prévient le cœur", () => {
    render(<Onboarding />);

    const close = screen.getByRole("button", {
      name: /Wouzz se ferme.*l'accueil reviendra/,
    });
    fireEvent.click(close);
    expect(api.quitOnboarding).toHaveBeenCalledOnce();
    expect(api.finishOnboarding).not.toHaveBeenCalled();
  });

  it("prévient le cœur que l'accueil est affiché", () => {
    render(<Onboarding />);
    expect(api.notifyOnboardingReady).toHaveBeenCalledOnce();
  });
});
