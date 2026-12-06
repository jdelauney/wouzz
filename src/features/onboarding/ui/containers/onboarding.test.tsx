import {
  act,
  cleanup,
  fireEvent,
  render,
  screen,
} from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import * as api from "@/shared/lib/onboarding-api";
import { Onboarding } from "./onboarding";

vi.mock("@/shared/lib/onboarding-api", () => ({
  notifyOnboardingReady: vi.fn(() => Promise.resolve()),
  finishOnboarding: vi.fn(() => Promise.resolve()),
  quitOnboarding: vi.fn(() => Promise.resolve()),
  startMicCheck: vi.fn(() => Promise.resolve()),
  stopMicCheck: vi.fn(() => Promise.resolve()),
  openMicSettings: vi.fn(() => Promise.resolve()),
  listenMicCheck: vi.fn(),
}));

// Le cœur simulé : le test envoie lui-même les événements de la vérification du micro.
const core: { send: (event: api.MicCheckEvent) => void } = { send: () => {} };

async function goToMicStep() {
  render(<Onboarding />);
  fireEvent.click(screen.getByRole("button", { name: "Suivant" }));
  await screen.findByText("Vérification du micro…");
}

function micSays(event: api.MicCheckEvent) {
  act(() => core.send(event));
}

describe("Onboarding", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    vi.mocked(api.listenMicCheck).mockImplementation((listener) => {
      core.send = listener;
      return Promise.resolve(() => {});
    });
  });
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
    expect(api.startMicCheck).not.toHaveBeenCalled();
  });

  it("« Suivant » mène au rappel de démarrage, « Précédent » revient", async () => {
    await goToMicStep();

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

  it("« Terminer » prévient le cœur une seule fois", async () => {
    await goToMicStep();
    micSays({ kind: "ready", name: "Micro-casque USB" });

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

  it("vérification en cours : une roue et « Terminer » inactif, le micro s'ouvre à l'étape 2", async () => {
    await goToMicStep();

    expect(api.startMicCheck).toHaveBeenCalledOnce();
    const finish = screen.getByRole("button", {
      name: "Terminer",
    }) as HTMLButtonElement;
    expect(finish.disabled).toBe(true);
  });

  it("micro trouvé : son nom, la jauge qui suit la voix, « Terminer » actif", async () => {
    await goToMicStep();
    micSays({ kind: "ready", name: "Micro-casque USB" });
    micSays({ kind: "level", level: 0.62 });

    expect(screen.getByText("Micro-casque USB")).toBeDefined();
    const gauge = screen.getByRole("meter", {
      name: /Dites « Bonjour »/,
    });
    expect(gauge.getAttribute("aria-valuenow")).toBe("62");
    const finish = screen.getByRole("button", {
      name: "Terminer",
    }) as HTMLButtonElement;
    expect(finish.disabled).toBe(false);
  });

  it("aucun micro : le message, « Terminer » actif", async () => {
    await goToMicStep();
    micSays({ kind: "no-microphone" });

    expect(screen.getByText("Aucun micro trouvé")).toBeDefined();
    const finish = screen.getByRole("button", {
      name: "Terminer",
    }) as HTMLButtonElement;
    expect(finish.disabled).toBe(false);
  });

  it("accès refusé : l'explication et « Ouvrir les paramètres du micro », « Terminer » actif", async () => {
    await goToMicStep();
    micSays({ kind: "access-denied" });

    expect(screen.getByText("Windows bloque l'accès au micro")).toBeDefined();
    fireEvent.click(
      screen.getByRole("button", { name: /Ouvrir les paramètres du micro/ }),
    );
    expect(api.openMicSettings).toHaveBeenCalledOnce();
    const finish = screen.getByRole("button", {
      name: "Terminer",
    }) as HTMLButtonElement;
    expect(finish.disabled).toBe(false);
  });

  it("« Vérifier de nouveau » relance la vérification", async () => {
    await goToMicStep();
    micSays({ kind: "no-microphone" });

    fireEvent.click(
      screen.getByRole("button", { name: /Vérifier de nouveau/ }),
    );
    expect(api.startMicCheck).toHaveBeenCalledTimes(2);
    expect(screen.getByText("Vérification du micro…")).toBeDefined();
  });

  it("le micro se ferme en quittant l'étape 2", async () => {
    await goToMicStep();
    expect(api.stopMicCheck).not.toHaveBeenCalled();

    fireEvent.click(screen.getByRole("button", { name: "Précédent" }));
    expect(api.stopMicCheck).toHaveBeenCalledOnce();
  });
});
