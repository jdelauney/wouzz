import {
  cleanup,
  fireEvent,
  render,
  screen,
  waitFor,
} from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { flushPendingWrites } from "@/features/settings/ui/containers/pending-writes";
import * as api from "@/shared/lib/prompter-preferences-api";
import { PrompterPane } from "./prompter-pane";

vi.mock("@/shared/lib/prompter-preferences-api", async (importOriginal) => ({
  ...(await importOriginal<typeof api>()),
  fetchPrompterPreferences: vi.fn(),
  savePrompterPreferences: vi.fn(() => Promise.resolve()),
  listenPrompterPreferences: vi.fn(),
}));

// Radix mesure la poignée du curseur avec ResizeObserver, absent de jsdom.
class ResizeObserverStub {
  observe() {}
  unobserve() {}
  disconnect() {}
}
vi.stubGlobal("ResizeObserver", ResizeObserverStub);

const ORIGIN = api.DEFAULT_PROMPTER_PREFERENCES;
let pushFromPrompter: (preferences: api.PrompterPreferences) => void;

async function showPane(preferences: api.PrompterPreferences = ORIGIN) {
  vi.mocked(api.fetchPrompterPreferences).mockResolvedValue(preferences);
  vi.mocked(api.listenPrompterPreferences).mockImplementation((onChanged) => {
    pushFromPrompter = onChanged;
    return Promise.resolve(() => {});
  });
  render(<PrompterPane />);
  await screen.findByLabelText("Taille du texte");
}

function type(label: string, text: string, key: "Enter" | "blur" = "Enter") {
  const field = screen.getByLabelText(label);
  fireEvent.change(field, { target: { value: text } });
  if (key === "Enter") fireEvent.keyDown(field, { key });
  else fireEvent.blur(field);
}

const karaoke = (): api.PrompterPreferences => ({
  ...ORIGIN,
  playback: { ...ORIGIN.playback, granularity: "karaoke" },
});

describe("rubrique Prompteur", () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });
  afterEach(cleanup);

  it("montre les champs du texte, de la fenêtre et de la lecture, et les calques en mode ligne", async () => {
    await showPane();

    for (const label of [
      "Police",
      "Taille du texte",
      "Interligne",
      "Lignes visibles",
      "Marges",
      "Couleur du texte",
      "Couleur du fond",
      "Estompage haut",
      "Estompage bas",
      "Position du repère",
      "Vitesse",
      "Compte à rebours",
    ]) {
      expect(screen.getByLabelText(label), label).toBeDefined();
    }
    expect(
      screen.getByRole("slider", { name: "Opacité de la fenêtre" }),
    ).toBeDefined();
    expect(screen.getByRole("switch", { name: "Miroir" })).toBeDefined();
    expect(screen.getByRole("group", { name: "Zone lue" })).toBeDefined();
    expect(
      screen.getByRole("group", { name: "Bandeau de lecture" }),
    ).toBeDefined();
    expect(screen.queryByRole("heading", { name: "Surligneur" })).toBeNull();
  });

  it("en karaoké : couleurs des mots, surligneur imposé et grisé, plus de calques", async () => {
    await showPane(karaoke());

    expect(screen.getByLabelText("Mot courant")).toBeDefined();
    expect(screen.queryByRole("group", { name: "Zone lue" })).toBeNull();
    const enabled = screen.getByRole("switch", { name: "Activé" });
    expect(enabled.getAttribute("aria-checked")).toBe("true");
    expect((enabled as HTMLButtonElement).disabled).toBe(true);
  });

  it("taper 180 n'envoie rien avant Entrée, puis garde 180 en un seul envoi", async () => {
    await showPane();
    const field = screen.getByLabelText("Taille du texte") as HTMLInputElement;

    fireEvent.change(field, { target: { value: "1" } });
    fireEvent.change(field, { target: { value: "18" } });
    fireEvent.change(field, { target: { value: "180" } });
    expect(field.value).toBe("180");
    expect(api.savePrompterPreferences).not.toHaveBeenCalled();
    fireEvent.keyDown(field, { key: "Enter" });

    await waitFor(() =>
      expect(api.savePrompterPreferences).toHaveBeenCalledOnce(),
    );
    expect(
      vi.mocked(api.savePrompterPreferences).mock.calls[0][0].appearance
        .fontSize,
    ).toBe(180);
  });

  it("une valeur hors bornes dit la borne et garde la valeur précédente", async () => {
    await showPane();

    type("Taille du texte", "900", "blur");

    expect((await screen.findByRole("alert")).textContent).toBe(
      "Entre 8 et 400",
    );
    expect(
      (screen.getByLabelText("Taille du texte") as HTMLInputElement).value,
    ).toBe("48");
    expect(api.savePrompterPreferences).not.toHaveBeenCalled();
  });

  it("le curseur d'opacité de la fenêtre garde 95 % comme 0,95", async () => {
    await showPane();

    fireEvent.keyDown(
      screen.getByRole("slider", { name: "Opacité de la fenêtre" }),
      {
        key: "ArrowLeft",
      },
    );

    await waitFor(() =>
      expect(api.savePrompterPreferences).toHaveBeenCalledOnce(),
    );
    expect(
      vi.mocked(api.savePrompterPreferences).mock.calls[0][0].appearance
        .windowOpacity,
    ).toBe(0.95);
  });

  it("règle l'opacité du fond (0 à 100 %) et celle du texte (20 à 100 %) par pas de 5", async () => {
    await showPane();
    const background = screen.getByRole("slider", { name: "Opacité du fond" });
    const text = screen.getByRole("slider", { name: "Opacité du texte" });

    expect(background.getAttribute("aria-valuemin")).toBe("0");
    expect(background.getAttribute("aria-valuemax")).toBe("100");
    expect(text.getAttribute("aria-valuemin")).toBe("20");

    fireEvent.keyDown(background, { key: "ArrowLeft" });
    fireEvent.keyDown(text, { key: "ArrowLeft" });

    await waitFor(() => expect(api.savePrompterPreferences).toHaveBeenCalled());
    await flushPendingWrites();
    const saved = vi
      .mocked(api.savePrompterPreferences)
      .mock.calls.slice(-1)[0]?.[0];
    expect(saved?.appearance.backgroundOpacity).toBe(0.95);
    expect(saved?.appearance.textOpacity).toBe(0.95);
  });

  it("un changement venu du prompteur met la rubrique à jour", async () => {
    await showPane();

    pushFromPrompter({
      ...ORIGIN,
      appearance: { ...ORIGIN.appearance, fontSize: 72 },
    });

    await waitFor(() =>
      expect(
        (screen.getByLabelText("Taille du texte") as HTMLInputElement).value,
      ).toBe("72"),
    );
  });

  it("« Revenir aux valeurs d'origine » enregistre aussitôt les valeurs d'origine", async () => {
    await showPane(karaoke());

    fireEvent.click(
      screen.getByRole("button", { name: "Revenir aux valeurs d'origine" }),
    );

    await waitFor(() =>
      expect(api.savePrompterPreferences).toHaveBeenCalledWith(ORIGIN),
    );
    expect(screen.getByRole("group", { name: "Zone lue" })).toBeDefined();
  });

  it("le message du cœur est montré quand il refuse, et ce qu'il garde est repris", async () => {
    await showPane();
    vi.spyOn(console, "error").mockImplementation(() => {});
    vi.mocked(api.savePrompterPreferences).mockRejectedValue(
      "Le réglage « Vitesse » est hors des bornes autorisées.",
    );

    type("Vitesse", "300");

    expect((await screen.findByRole("alert")).textContent).toBe(
      "Le réglage « Vitesse » est hors des bornes autorisées.",
    );
    await waitFor(() =>
      expect((screen.getByLabelText("Vitesse") as HTMLInputElement).value).toBe(
        "140",
      ),
    );
  });

  it("une écriture en attente part quand les Réglages se ferment", async () => {
    await showPane();
    type("Vitesse", "200");

    const pending = flushPendingWrites();

    expect(pending).toBeDefined();
    await pending;
    expect(api.savePrompterPreferences).toHaveBeenCalledOnce();
    expect(flushPendingWrites()).toBeUndefined();
  });

  it("deux écritures qui se chevauchent partent l'une après l'autre : la plus récente gagne", async () => {
    await showPane();
    let finishFirst: () => void = () => {};
    vi.mocked(api.savePrompterPreferences).mockImplementationOnce(
      () =>
        new Promise<void>((resolve) => {
          finishFirst = resolve;
        }),
    );

    type("Taille du texte", "100");
    await waitFor(() =>
      expect(api.savePrompterPreferences).toHaveBeenCalledOnce(),
    );
    type("Taille du texte", "120");
    await new Promise((resolve) => setTimeout(resolve, 450));
    expect(api.savePrompterPreferences).toHaveBeenCalledOnce();

    finishFirst();

    await waitFor(() =>
      expect(api.savePrompterPreferences).toHaveBeenCalledTimes(2),
    );
    const sizes = vi
      .mocked(api.savePrompterPreferences)
      .mock.calls.map(([sent]) => sent.appearance.fontSize);
    expect(sizes).toEqual([100, 120]);
  });
});
