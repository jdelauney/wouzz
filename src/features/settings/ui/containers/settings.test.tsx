import {
  act,
  cleanup,
  fireEvent,
  render,
  screen,
  within,
} from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { CATEGORIES } from "@/features/settings/ui/categories";
import * as api from "@/shared/lib/settings-api";
import { Settings } from "./settings";

vi.mock("@/shared/lib/settings-api", () => ({
  fetchSettingsState: vi.fn(),
  listenSettingsState: vi.fn(),
  closeSettings: vi.fn(() => Promise.resolve()),
  fetchAppearance: vi.fn(),
  applySetting: vi.fn(),
  commitAppearance: vi.fn(),
  resetSection: vi.fn(),
  fetchCameraChoices: vi.fn(() =>
    Promise.resolve({ cameras: [], chosen: null }),
  ),
  chooseCamera: vi.fn(),
  fetchBubbleSize: vi.fn(() => Promise.resolve(200)),
  listenBubbleSize: vi.fn(() => Promise.resolve(() => {})),
  setBubbleSize: vi.fn(),
  fetchVideoFolder: vi.fn(() => Promise.resolve(null)),
  pickVideoFolder: vi.fn(),
  fetchPresets: vi.fn(() =>
    Promise.resolve({
      names: ["Tutoriel"],
      active: "Tutoriel",
      modified: false,
      max: 20,
    }),
  ),
  saveCurrentAsPreset: vi.fn(),
  choosePreset: vi.fn(),
  updatePreset: vi.fn(),
  renamePreset: vi.fn(),
  deletePreset: vi.fn(),
  listenPresetsChanged: vi.fn(() => Promise.resolve(() => {})),
}));
vi.mock("@/shared/lib/shortcuts-api", () => ({
  fetchShortcuts: vi.fn(() => Promise.resolve([])),
  beginShortcutCapture: vi.fn(() => Promise.resolve()),
  endShortcutCapture: vi.fn(() => Promise.resolve()),
  assignShortcut: vi.fn(),
}));
vi.mock("@/shared/lib/updates-api", () => ({
  fetchUpdateState: vi.fn(() =>
    Promise.resolve({ installed: "0.2.0", status: "idle" }),
  ),
  listenUpdateState: vi.fn(() => Promise.resolve(() => {})),
  checkForUpdates: vi.fn(),
  fetchStartupCheck: vi.fn(() => Promise.resolve(true)),
  chooseStartupCheck: vi.fn(() => Promise.resolve()),
  openUpdatePage: vi.fn(),
}));
vi.mock("@/shared/lib/recording-api", () => ({
  notifyWindowReady: vi.fn(() => Promise.resolve()),
}));

let pushState: (state: api.SettingsState) => void;

const PALETTE = [
  { id: "violet", label: "Violet", hex: "#b85df1" },
  { id: "bleu", label: "Bleu", hex: "#3b82f6" },
  { id: "vert", label: "Vert", hex: "#3eab5e" },
];
const BORDER_PALETTE = [
  { id: "graphite", label: "Graphite", hex: "#111114" },
  ...PALETTE,
];
const TUTORIAL_APPEARANCE: api.Appearance = {
  ring: { color: "violet", size: 56, thickness: 4, opacity: 100 },
  clicks: {
    left_color: "violet",
    right_color: "ambre",
    size: 76,
    duration_ms: 600,
  },
  keys: { position: "bottom_center", text_size: 26, duration_ms: 2000 },
  spotlight: { radius: 160, darkness: 60 },
  zoom: { start_tenths: 20 },
  annotations: {
    color: "rouge",
    thickness: 4,
    shape: "free",
    clear_after_secs: 0,
  },
  camera: {
    shape: "round",
    portrait_ratio: "3_4",
    shadow: false,
    border_width: 3,
    border_color: "graphite",
    corner_percent: 44,
    stick_to_edge: false,
  },
};

// Radix mesure la poignée du curseur avec ResizeObserver, absent de jsdom.
class ResizeObserverStub {
  observe() {}
  unobserve() {}
  disconnect() {}
}
vi.stubGlobal("ResizeObserver", ResizeObserverStub);

async function showSettings(
  isRecording: boolean,
  appearance: api.Appearance = TUTORIAL_APPEARANCE,
) {
  vi.mocked(api.fetchSettingsState).mockResolvedValue({ isRecording });
  vi.mocked(api.fetchAppearance).mockResolvedValue({
    appearance,
    palette: PALETTE,
    border_palette: BORDER_PALETTE,
  });
  vi.mocked(api.applySetting).mockResolvedValue(appearance);
  vi.mocked(api.commitAppearance).mockResolvedValue();
  vi.mocked(api.listenSettingsState).mockImplementation((onChange) => {
    pushState = onChange;
    return Promise.resolve(() => {});
  });
  render(<Settings />);
  await screen.findByRole("navigation", { name: "Rubriques des Réglages" });
}

/** Les Réglages s'ouvrent sur « Préréglages » : les tests des effets ouvrent « Anneau » d'abord. */
async function showRing() {
  await showSettings(false);
  fireEvent.click(screen.getByRole("button", { name: "Anneau" }));
}

const EXPECTED_TITLES = [
  "Préréglages",
  "Anneau",
  "Effets de clic",
  "Affichage des touches",
  "Projecteur",
  "Zoom",
  "Annotations",
  "Bulle caméra",
  "Sous-titres",
  "Prompteur",
  "Enregistrement",
  "Raccourcis",
  "À propos",
];

describe("Settings", () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });
  afterEach(cleanup);

  it("la barre latérale montre les treize rubriques, « Préréglages » ouverte en tête, et la ligne d'état", async () => {
    await showSettings(false);

    const items = screen.getAllByRole("button", {
      name: new RegExp(`^(${EXPECTED_TITLES.join("|")})$`),
    });
    expect(items.map((item) => item.textContent)).toEqual(EXPECTED_TITLES);
    expect(CATEGORIES).toHaveLength(13);
    expect(
      screen
        .getByRole("button", { name: "Préréglages" })
        .getAttribute("aria-current"),
    ).toBe("true");
    expect(screen.getByRole("heading", { name: "Préréglages" })).toBeDefined();
    expect(screen.getByText("Wouzz est actif")).toBeDefined();
  });

  it("un clic ouvre la rubrique choisie", async () => {
    await showSettings(false);

    fireEvent.click(screen.getByRole("button", { name: "Projecteur" }));

    expect(screen.getByRole("heading", { name: "Projecteur" })).toBeDefined();
    expect(screen.queryByRole("heading", { name: "Préréglages" })).toBeNull();
    expect(
      screen
        .getByRole("button", { name: "Projecteur" })
        .getAttribute("aria-current"),
    ).toBe("true");
  });

  it("les flèches, Début et Fin changent de rubrique en emportant le focus", async () => {
    await showSettings(false);
    const press = (name: string, key: string) =>
      fireEvent.keyDown(screen.getByRole("button", { name }), { key });

    press("Anneau", "ArrowDown");
    expect(
      screen.getByRole("heading", { name: "Effets de clic" }),
    ).toBeDefined();
    expect(document.activeElement).toBe(
      screen.getByRole("button", { name: "Effets de clic" }),
    );

    // Au-delà de la première rubrique, on reboucle sur la dernière.
    press("Effets de clic", "ArrowUp");
    press("Anneau", "ArrowUp");
    press("Préréglages", "ArrowUp");
    expect(screen.getByRole("heading", { name: "À propos" })).toBeDefined();

    press("À propos", "Home");
    expect(screen.getByRole("heading", { name: "Préréglages" })).toBeDefined();
    press("Préréglages", "End");
    expect(screen.getByRole("heading", { name: "À propos" })).toBeDefined();
  });

  it("Tab atteint chaque rubrique : aucune n'est exclue de l'ordre du clavier", async () => {
    await showSettings(false);

    const items = EXPECTED_TITLES.map((name) =>
      screen.getByRole("button", { name }),
    );

    expect(items.every((item) => item.tabIndex === 0)).toBe(true);
  });

  it("pendant un enregistrement, la page dit d'arrêter avant de régler, et revient à l'arrêt", async () => {
    await showSettings(true);

    expect(
      screen.getByText("Arrêtez l'enregistrement pour régler les effets"),
    ).toBeDefined();
    expect(screen.queryByRole("heading", { name: "Préréglages" })).toBeNull();

    act(() => pushState({ isRecording: false }));

    expect(screen.getByRole("heading", { name: "Préréglages" })).toBeDefined();
  });

  it("un refus du cœur montre son message, pas le texte général", async () => {
    await showRing();
    vi.mocked(api.applySetting).mockRejectedValue(
      "Arrêtez l'enregistrement pour régler les effets.",
    );
    vi.spyOn(console, "error").mockImplementation(() => {});

    fireEvent.click(await screen.findByRole("radio", { name: "Bleu" }));

    expect((await screen.findByRole("alert")).textContent).toBe(
      "Arrêtez l'enregistrement pour régler les effets.",
    );
  });

  it("Échap ferme la fenêtre", async () => {
    await showSettings(false);

    fireEvent.keyDown(window, { key: "Escape" });

    expect(api.closeSettings).toHaveBeenCalled();
  });

  describe("rubrique Anneau", () => {
    it("montre les pastilles, les trois curseurs et leur valeur lue à droite", async () => {
      await showRing();
      await screen.findByRole("radio", { name: "Violet" });

      expect(
        screen
          .getByRole("radio", { name: "Violet" })
          .getAttribute("aria-checked"),
      ).toBe("true");
      expect(screen.getByRole("radio", { name: "Bleu" })).toBeDefined();
      expect(
        screen
          .getByRole("slider", { name: "Taille" })
          .getAttribute("aria-valuetext"),
      ).toBe("56 px");
      expect(screen.getByText("56 px").className).toContain("font-mono");
      expect(screen.getByText("4 px")).toBeDefined();
      expect(screen.getByText("100 %")).toBeDefined();
    });

    it("une pastille s'applique aussitôt puis est gardée", async () => {
      await showRing();

      fireEvent.click(await screen.findByRole("radio", { name: "Bleu" }));

      expect(api.applySetting).toHaveBeenCalledWith("ring_color", "bleu");
      expect(api.commitAppearance).toHaveBeenCalledTimes(1);
    });

    it("une flèche change la taille d'un cran, appliquée puis gardée", async () => {
      await showRing();
      const size = await screen.findByRole("slider", { name: "Taille" });

      fireEvent.keyDown(size, { key: "ArrowLeft" });

      expect(api.applySetting).toHaveBeenCalledWith("ring_size", 55);
      expect(screen.getByText("55 px")).toBeDefined();
      expect(api.commitAppearance).toHaveBeenCalledTimes(1);
    });

    it("« Rétablir » reprend les valeurs rendues par le cœur", async () => {
      await showRing();
      vi.mocked(api.resetSection).mockResolvedValue(TUTORIAL_APPEARANCE);
      const size = await screen.findByRole("slider", { name: "Taille" });
      fireEvent.keyDown(size, { key: "End" });
      expect(screen.getByText("96 px")).toBeDefined();

      fireEvent.click(screen.getByRole("button", { name: "Rétablir" }));

      expect(api.resetSection).toHaveBeenCalledWith("ring");
      expect(await screen.findByText("56 px")).toBeDefined();
    });

    it("un réglage non gardé est signalé, la valeur reste affichée", async () => {
      await showRing();
      vi.mocked(api.commitAppearance).mockRejectedValue("disque plein");
      vi.spyOn(console, "error").mockImplementation(() => {});

      fireEvent.click(await screen.findByRole("radio", { name: "Vert" }));

      expect((await screen.findByRole("alert")).textContent).toContain(
        "n'a pas pu le garder",
      );
    });

    it("pendant un enregistrement, aucun réglage n'est proposé", async () => {
      await showSettings(true);

      expect(screen.queryByRole("slider", { name: "Taille" })).toBeNull();
      expect(screen.queryByRole("button", { name: "Rétablir" })).toBeNull();
    });
  });

  describe("rubrique Annotations", () => {
    async function openAnnotations(shape: api.AnnotationShape) {
      await showSettings(false, {
        ...TUTORIAL_APPEARANCE,
        annotations: { ...TUTORIAL_APPEARANCE.annotations, shape },
      });
      fireEvent.click(screen.getByRole("button", { name: "Annotations" }));
      await screen.findByRole("radio", { name: "Flèche" });
    }

    it("propose les six formes et met en évidence la forme active", async () => {
      await openAnnotations("rectangle");

      // Le premier span de chaque forme est son libellé.
      const names = screen
        .getAllByRole("radio")
        .map((r) => r.querySelector("span")?.textContent);
      expect(names.slice(0, 6)).toEqual([
        "Libre",
        "Ligne",
        "Flèche",
        "Rectangle",
        "Rectangle arrondi",
        "Cercle ou ellipse",
      ]);
      const shapes = within(screen.getByRole("radiogroup", { name: "Forme" }));
      const checked = shapes
        .getAllByRole("radio", { checked: true })
        .map((r) => r.querySelector("span")?.textContent);
      expect(checked).toEqual(["Rectangle"]);
      expect(
        screen
          .getByRole("radio", { name: "Rectangle" })
          .getAttribute("aria-description"),
      ).toBeNull();
    });

    it("la forme choisie est appliquée puis gardée", async () => {
      await openAnnotations("free");

      fireEvent.click(screen.getByRole("radio", { name: "Flèche" }));

      expect(api.applySetting).toHaveBeenCalledWith(
        "annotations_shape",
        "arrow",
      );
      expect(api.commitAppearance).toHaveBeenCalledTimes(1);
    });

    it("« Effacer après » propose Jamais puis 2 à 10 s, et montre le choix actif", async () => {
      await showSettings(false, {
        ...TUTORIAL_APPEARANCE,
        annotations: {
          ...TUTORIAL_APPEARANCE.annotations,
          clear_after_secs: 3,
        },
      });
      fireEvent.click(screen.getByRole("button", { name: "Annotations" }));
      const group = within(
        await screen.findByRole("radiogroup", { name: "Effacer après" }),
      );

      const labels = group.getAllByRole("radio").map((r) => r.textContent);
      expect(labels).toEqual([
        "Jamais",
        ...[2, 3, 4, 5, 6, 7, 8, 9, 10].map((s) => `${s} s`),
      ]);
      const checked = group.getAllByRole("radio", { checked: true });
      expect(checked.map((r) => r.textContent)).toEqual(["3 s"]);
    });

    it("le délai choisi est appliqué puis gardé, « Jamais » le remet à 0", async () => {
      await openAnnotations("free");
      const group = within(
        screen.getByRole("radiogroup", { name: "Effacer après" }),
      );
      expect(
        group
          .getAllByRole("radio", { checked: true })
          .map((r) => r.textContent),
      ).toEqual(["Jamais"]);

      fireEvent.click(group.getByRole("radio", { name: "5 s" }));
      expect(api.applySetting).toHaveBeenCalledWith(
        "annotations_clear_after",
        5,
      );
      expect(api.commitAppearance).toHaveBeenCalledTimes(1);

      fireEvent.click(group.getByRole("radio", { name: "Jamais" }));
      expect(api.applySetting).toHaveBeenLastCalledWith(
        "annotations_clear_after",
        0,
      );
    });
  });

  describe("rubrique Bulle caméra", () => {
    async function openCamera() {
      await showSettings(false);
      vi.mocked(api.fetchCameraChoices).mockResolvedValue({
        cameras: ["Caméra USB Lumo", "Caméra intégrée"],
        chosen: null,
      });
      fireEvent.click(screen.getByRole("button", { name: "Bulle caméra" }));
      await screen.findByRole("radio", { name: "Rond" });
    }

    it("la forme carré arrondi est appliquée puis gardée", async () => {
      await openCamera();

      fireEvent.click(screen.getByRole("radio", { name: "Carré" }));

      expect(api.applySetting).toHaveBeenCalledWith(
        "camera_shape",
        "rounded_square",
      );
      expect(api.commitAppearance).toHaveBeenCalledTimes(1);
    });

    it("la proportion n'apparaît qu'avec Portrait, puis elle est appliquée et gardée", async () => {
      await openCamera();
      expect(screen.queryByRole("radio", { name: "9:16" })).toBeNull();

      fireEvent.click(screen.getByRole("radio", { name: "Portrait" }));
      fireEvent.click(await screen.findByRole("radio", { name: "9:16" }));

      expect(api.applySetting).toHaveBeenCalledWith("camera_shape", "portrait");
      expect(api.applySetting).toHaveBeenCalledWith(
        "camera_portrait_ratio",
        "9_16",
      );
      expect(api.commitAppearance).toHaveBeenCalledTimes(2);
    });

    it("l'ombre est appliquée puis gardée", async () => {
      await openCamera();

      fireEvent.click(screen.getByRole("switch", { name: "Ombre" }));

      expect(api.applySetting).toHaveBeenCalledWith("camera_shadow", 1);
      expect(api.commitAppearance).toHaveBeenCalledTimes(1);
    });

    it("« Coller au bord » est décochée au départ, appliquée puis gardée", async () => {
      await openCamera();

      const stick = screen.getByRole("switch", { name: "Coller au bord" });
      expect(stick.getAttribute("aria-checked")).toBe("false");
      fireEvent.click(stick);

      expect(api.applySetting).toHaveBeenCalledWith("camera_stick_to_edge", 1);
      expect(api.commitAppearance).toHaveBeenCalledTimes(1);
    });

    it("le contour : « Aucun » à 0, valeur lue à droite, pastille Graphite en plus de la palette", async () => {
      await openCamera();

      expect(screen.getByRole("slider", { name: "Contour" })).toBeDefined();
      expect(screen.getByText("3 px")).toBeDefined();
      expect(screen.getByRole("radio", { name: "Graphite" })).toBeDefined();
      fireEvent.click(screen.getByRole("radio", { name: "Violet" }));

      expect(api.applySetting).toHaveBeenCalledWith(
        "camera_border_color",
        "violet",
      );
      expect(api.commitAppearance).toHaveBeenCalledTimes(1);
    });

    it("l'arrondi : curseur grisé en rond, actif sinon, valeur à droite, appliqué puis gardé", async () => {
      await openCamera();

      const slider = screen.getByRole("slider", { name: "Arrondi" });
      expect(screen.getByText("44 %")).toBeDefined();
      expect(slider.hasAttribute("data-disabled")).toBe(true);
      // Grisé : la valeur lue à droite prend la couleur du texte désactivé.
      expect(screen.getByText("44 %").className).toContain(
        "text-(--desactive-texte)",
      );

      fireEvent.click(screen.getByRole("radio", { name: "Rectangle" }));
      expect(screen.getByText("44 %").className).not.toContain(
        "text-(--desactive-texte)",
      );
      expect(
        screen
          .getByRole("slider", { name: "Arrondi" })
          .hasAttribute("data-disabled"),
      ).toBe(false);
      fireEvent.keyDown(screen.getByRole("slider", { name: "Arrondi" }), {
        key: "End",
      });

      expect(api.applySetting).toHaveBeenCalledWith("camera_corner", 100);
    });

    it("le contour à 0 s'écrit « Aucun »", async () => {
      await showSettings(false, {
        ...TUTORIAL_APPEARANCE,
        camera: { ...TUTORIAL_APPEARANCE.camera, border_width: 0 },
      });
      vi.mocked(api.fetchCameraChoices).mockResolvedValue({
        cameras: [],
        chosen: null,
      });
      fireEvent.click(screen.getByRole("button", { name: "Bulle caméra" }));

      expect((await screen.findAllByText("Aucun")).length).toBeGreaterThan(0);
    });

    it("une caméra choisie puis débranchée est marquée absente", async () => {
      await showSettings(false);
      vi.mocked(api.fetchCameraChoices).mockResolvedValue({
        cameras: ["Caméra intégrée"],
        chosen: "Caméra USB Lumo",
      });

      fireEvent.click(screen.getByRole("button", { name: "Bulle caméra" }));

      expect(await screen.findByText(/Introuvable/)).toBeDefined();
    });

    it("« Rétablir » ramène la forme ronde et relit la caméra", async () => {
      await openCamera();
      vi.mocked(api.resetSection).mockResolvedValue(TUTORIAL_APPEARANCE);

      fireEvent.click(screen.getByRole("button", { name: "Rétablir" }));

      await screen.findByRole("radio", { name: "Rond" });
      expect(api.resetSection).toHaveBeenCalledWith("camera");
      expect(api.fetchCameraChoices).toHaveBeenCalledTimes(2);
    });

    it("une taille refusée par le cœur revient à la taille réelle lue", async () => {
      vi.mocked(api.fetchBubbleSize)
        .mockResolvedValueOnce(200)
        .mockResolvedValueOnce(300);
      vi.mocked(api.setBubbleSize).mockRejectedValueOnce("taille refusée");
      vi.spyOn(console, "error").mockImplementation(() => {});
      await openCamera();
      const size = await screen.findByRole("slider", { name: "Taille" });
      expect(size.getAttribute("aria-valuetext")).toBe("200 px");

      fireEvent.keyDown(size, { key: "End" });

      expect(api.setBubbleSize).toHaveBeenCalledWith(800);
      await vi.waitFor(() =>
        expect(
          screen
            .getByRole("slider", { name: "Taille" })
            .getAttribute("aria-valuetext"),
        ).toBe("300 px"),
      );
    });
  });

  describe("rubrique Enregistrement", () => {
    async function openRecording() {
      await showSettings(false);
      vi.mocked(api.fetchVideoFolder).mockResolvedValue(null);
      fireEvent.click(screen.getByRole("button", { name: "Enregistrement" }));
      await screen.findByText("Vidéos\\Wouzz");
    }

    it("sans choix, montre le dossier par défaut ; le dossier choisi par la boîte de Windows s'affiche", async () => {
      await openRecording();
      vi.mocked(api.pickVideoFolder).mockResolvedValue("D:\\Tutoriels");

      fireEvent.click(
        screen.getByRole("button", { name: "Choisir un dossier…" }),
      );

      expect(await screen.findByText("D:\\Tutoriels")).toBeDefined();
      // La page n'envoie aucun chemin : le cœur ouvre la boîte.
      expect(api.pickVideoFolder).toHaveBeenCalledWith();
    });

    it("un dossier refusé montre le message du cœur et garde l'ancien dossier", async () => {
      await openRecording();
      vi.mocked(api.pickVideoFolder).mockRejectedValue(
        "Wouzz ne peut pas écrire dans ce dossier. Choisissez-en un autre : l'ancien dossier est gardé.",
      );
      vi.spyOn(console, "error").mockImplementation(() => {});

      fireEvent.click(
        screen.getByRole("button", { name: "Choisir un dossier…" }),
      );

      expect((await screen.findByRole("alert")).textContent).toContain(
        "ne peut pas écrire",
      );
      expect(screen.getByText("Vidéos\\Wouzz")).toBeDefined();
    });

    it("annuler la boîte ne change rien", async () => {
      await openRecording();
      vi.mocked(api.pickVideoFolder).mockResolvedValue(null);

      fireEvent.click(
        screen.getByRole("button", { name: "Choisir un dossier…" }),
      );

      await vi.waitFor(() => expect(api.pickVideoFolder).toHaveBeenCalled());
      expect(screen.getByText("Vidéos\\Wouzz")).toBeDefined();
      expect(screen.queryByRole("alert")).toBeNull();
    });
  });

  describe("rubrique Préréglages", () => {
    const WITH_ONE = {
      names: ["Tutoriel", "Formation en salle"],
      active: "Tutoriel",
      modified: false,
      max: 20,
    };

    it("seul « Tutoriel » existe : la liste le montre actif, avec l'invitation à enregistrer", async () => {
      await showSettings(false);

      const list = await screen.findByRole("list", { name: "Préréglages" });

      expect(list.textContent).toBe("TutorielActif");
      expect(
        screen.getByText(/Enregistrez vos réglages sous un nom/),
      ).toBeDefined();
    });

    it("« Choisir » demande le préréglage au cœur et la liste montre le nouvel actif", async () => {
      vi.mocked(api.fetchPresets).mockResolvedValueOnce(WITH_ONE);
      vi.mocked(api.choosePreset).mockResolvedValue({
        ...WITH_ONE,
        active: "Formation en salle",
      });
      await showSettings(false);

      fireEvent.click(
        await screen.findByRole("button", {
          name: "Choisir le préréglage Formation en salle",
        }),
      );

      expect(api.choosePreset).toHaveBeenCalledWith("Formation en salle");
      expect(
        (await screen.findByRole("list", { name: "Préréglages" })).textContent,
      ).toBe(
        "Tutoriel" +
          "Choisir" +
          "Formation en salle" +
          "Actif" +
          "Renommer" +
          "Supprimer",
      );
    });

    it("un préréglage du créateur modifié montre « (modifié) » et « Mettre à jour », qui l'enregistre", async () => {
      const modified = {
        ...WITH_ONE,
        active: "Formation en salle",
        modified: true,
      };
      vi.mocked(api.fetchPresets).mockResolvedValueOnce(modified);
      vi.mocked(api.updatePreset).mockResolvedValue({
        ...modified,
        modified: false,
      });
      await showSettings(false);
      const list = await screen.findByRole("list", { name: "Préréglages" });
      expect(list.textContent).toContain("Actif (modifié)");

      fireEvent.click(
        screen.getByRole("button", {
          name: "Mettre à jour le préréglage Formation en salle",
        }),
      );

      expect(api.updatePreset).toHaveBeenCalledTimes(1);
      expect(
        await screen.findByRole("list", { name: "Préréglages" }),
      ).toBeDefined();
      expect(list.textContent).not.toContain("(modifié)");
      expect(
        screen.queryByRole("button", { name: /Mettre à jour/ }),
      ).toBeNull();
    });

    it("« Tutoriel » n'a ni bouton « Renommer » ni bouton « Supprimer »", async () => {
      await showSettings(false);
      await screen.findByRole("list", { name: "Préréglages" });

      expect(screen.queryByRole("button", { name: /Renommer/ })).toBeNull();
      expect(screen.queryByRole("button", { name: /Supprimer/ })).toBeNull();
    });

    it("la confirmation nomme le préréglage ; « Supprimer » ne part qu'après elle, « Annuler » ne supprime rien", async () => {
      vi.mocked(api.fetchPresets).mockResolvedValueOnce(WITH_ONE);
      vi.mocked(api.deletePreset).mockResolvedValue({
        ...WITH_ONE,
        names: ["Tutoriel"],
      });
      await showSettings(false);

      fireEvent.click(
        await screen.findByRole("button", {
          name: "Supprimer le préréglage Formation en salle",
        }),
      );
      expect(
        screen.getByText("Supprimer le préréglage Formation en salle ?"),
      ).toBeDefined();
      expect(api.deletePreset).not.toHaveBeenCalled();
      fireEvent.click(screen.getByRole("button", { name: "Annuler" }));
      expect(api.deletePreset).not.toHaveBeenCalled();

      fireEvent.click(
        screen.getByRole("button", {
          name: "Supprimer le préréglage Formation en salle",
        }),
      );
      fireEvent.click(screen.getByRole("button", { name: "Supprimer" }));

      await vi.waitFor(() =>
        expect(api.deletePreset).toHaveBeenCalledWith("Formation en salle"),
      );
      await vi.waitFor(() =>
        expect(
          screen.getByRole("list", { name: "Préréglages" }).textContent,
        ).toBe("TutorielActif"),
      );
    });

    it("renommer envoie le nouveau nom ; un nom pris montre le message du cœur et garde l'ancien nom", async () => {
      vi.mocked(api.fetchPresets).mockResolvedValueOnce(WITH_ONE);
      vi.mocked(api.renamePreset).mockRejectedValueOnce(
        "Ce nom est déjà pris. Choisissez-en un autre.",
      );
      await showSettings(false);
      fireEvent.click(
        await screen.findByRole("button", {
          name: "Renommer le préréglage Formation en salle",
        }),
      );
      const field = screen.getByRole("textbox", {
        name: "Nouveau nom du préréglage Formation en salle",
      });
      fireEvent.change(field, { target: { value: "Tutoriel" } });
      fireEvent.click(screen.getByRole("button", { name: "Renommer" }));

      expect((await screen.findByRole("alert")).textContent).toBe(
        "Ce nom est déjà pris. Choisissez-en un autre.",
      );
      expect(api.renamePreset).toHaveBeenCalledWith(
        "Formation en salle",
        "Tutoriel",
      );

      vi.mocked(api.renamePreset).mockResolvedValueOnce({
        ...WITH_ONE,
        names: ["Tutoriel", "Formation"],
      });
      fireEvent.change(field, { target: { value: "Formation" } });
      fireEvent.click(screen.getByRole("button", { name: "Renommer" }));

      await vi.waitFor(() =>
        expect(
          screen.queryByRole("textbox", { name: /Nouveau nom/ }),
        ).toBeNull(),
      );
      expect(
        screen.getByRole("list", { name: "Préréglages" }).textContent,
      ).not.toContain("Formation en salle");
    });

    it("« Tutoriel » modifié montre « (modifié) » mais aucun bouton « Mettre à jour »", async () => {
      vi.mocked(api.fetchPresets).mockResolvedValueOnce({
        ...WITH_ONE,
        modified: true,
      });
      await showSettings(false);

      const list = await screen.findByRole("list", { name: "Préréglages" });

      expect(list.textContent).toContain("Actif (modifié)");
      expect(
        screen.queryByRole("button", { name: /Mettre à jour/ }),
      ).toBeNull();
    });

    it("un nom enregistré arrive dans la liste et le champ est vidé", async () => {
      await showSettings(false);
      vi.mocked(api.saveCurrentAsPreset).mockResolvedValue(WITH_ONE);
      const field = await screen.findByRole("textbox", { name: "Nom" });

      fireEvent.change(field, { target: { value: "Formation en salle" } });
      fireEvent.click(
        screen.getByRole("button", { name: "Enregistrer mes réglages" }),
      );

      expect(await screen.findByText("Formation en salle")).toBeDefined();
      expect(api.saveCurrentAsPreset).toHaveBeenCalledWith(
        "Formation en salle",
      );
      expect((field as HTMLInputElement).value).toBe("");
    });

    it("un nom refusé montre le message du cœur à côté du champ et garde la saisie", async () => {
      await showSettings(false);
      vi.mocked(api.saveCurrentAsPreset).mockRejectedValue(
        "Ce nom est déjà pris. Choisissez-en un autre.",
      );
      vi.spyOn(console, "error").mockImplementation(() => {});
      const field = await screen.findByRole("textbox", { name: "Nom" });

      fireEvent.change(field, { target: { value: "tutoriel" } });
      fireEvent.click(
        screen.getByRole("button", { name: "Enregistrer mes réglages" }),
      );

      const alert = await screen.findByRole("alert");
      expect(alert.textContent).toBe(
        "Ce nom est déjà pris. Choisissez-en un autre.",
      );
      expect(field.getAttribute("aria-describedby")).toBe(alert.id);
      expect((field as HTMLInputElement).value).toBe("tutoriel");
    });

    it("un refus de « Choisir » s'affiche sous la liste, sans marquer le champ « Nom »", async () => {
      vi.mocked(api.fetchPresets).mockResolvedValueOnce(WITH_ONE);
      vi.mocked(api.choosePreset).mockRejectedValueOnce(
        "Ce préréglage n'existe plus.",
      );
      vi.spyOn(console, "error").mockImplementation(() => {});
      await showSettings(false);

      fireEvent.click(
        await screen.findByRole("button", {
          name: "Choisir le préréglage Formation en salle",
        }),
      );

      expect((await screen.findByRole("alert")).textContent).toBe(
        "Ce préréglage n'existe plus.",
      );
      const field = screen.getByRole("textbox", { name: "Nom" });
      expect(field.getAttribute("aria-invalid")).toBe("false");
      expect(field.getAttribute("aria-describedby")).toBeNull();
      expect(field.className).not.toContain("border-(--erreur)");
    });

    it("un nom saisi comme du HTML s'affiche comme du texte", async () => {
      await showSettings(false);
      vi.mocked(api.saveCurrentAsPreset).mockResolvedValue({
        names: ["Tutoriel", "<b>gras</b>"],
        active: "Tutoriel",
        modified: false,
        max: 20,
      });
      const field = await screen.findByRole("textbox", { name: "Nom" });

      fireEvent.change(field, { target: { value: "<b>gras</b>" } });
      fireEvent.click(
        screen.getByRole("button", { name: "Enregistrer mes réglages" }),
      );

      expect(await screen.findByText("<b>gras</b>")).toBeDefined();
    });

    it("une relecture refusée montre son message sous la liste déjà affichée, et une relecture réussie l'efface", async () => {
      // Deux écouteurs s'inscrivent : celui des préréglages et celui de l'aspect (use-appearance).
      // Déclencher les deux ne change que la relecture de l'aspect, réussie ici.
      const listeners: Array<() => void> = [];
      vi.mocked(api.listenPresetsChanged).mockImplementation((onChange) => {
        listeners.push(onChange);
        return Promise.resolve(() => {});
      });
      vi.mocked(api.fetchPresets).mockResolvedValueOnce(WITH_ONE);
      await showSettings(false);
      await screen.findByRole("list", { name: "Préréglages" });
      vi.mocked(api.fetchPresets).mockRejectedValueOnce("panne");
      vi.spyOn(console, "error").mockImplementation(() => {});

      act(() => {
        for (const listen of listeners) listen();
      });

      expect((await screen.findByRole("alert")).textContent).toBe(
        "Les préréglages n'ont pas pu être lus.",
      );
      expect(screen.getByRole("list", { name: "Préréglages" })).toBeDefined();

      vi.mocked(api.fetchPresets).mockResolvedValueOnce(WITH_ONE);
      act(() => {
        for (const listen of listeners) listen();
      });

      await vi.waitFor(() => expect(screen.queryByRole("alert")).toBeNull());
    });

    it("« Renommer » et « Supprimer » effacent le refus de « Choisir » affiché sous la liste", async () => {
      vi.mocked(api.fetchPresets).mockResolvedValueOnce(WITH_ONE);
      vi.mocked(api.choosePreset).mockRejectedValueOnce(
        "Ce préréglage n'existe plus.",
      );
      vi.spyOn(console, "error").mockImplementation(() => {});
      await showSettings(false);
      fireEvent.click(
        await screen.findByRole("button", {
          name: "Choisir le préréglage Formation en salle",
        }),
      );
      expect(await screen.findByRole("alert")).toBeDefined();

      fireEvent.click(
        screen.getByRole("button", {
          name: "Renommer le préréglage Formation en salle",
        }),
      );
      vi.mocked(api.renamePreset).mockResolvedValueOnce({
        ...WITH_ONE,
        names: ["Tutoriel", "Formation"],
      });
      fireEvent.change(
        screen.getByRole("textbox", {
          name: "Nouveau nom du préréglage Formation en salle",
        }),
        { target: { value: "Formation" } },
      );
      fireEvent.click(screen.getByRole("button", { name: "Renommer" }));
      await vi.waitFor(() =>
        expect(
          screen.queryByRole("textbox", { name: /Nouveau nom/ }),
        ).toBeNull(),
      );
      expect(screen.queryByRole("alert")).toBeNull();

      vi.mocked(api.choosePreset).mockRejectedValueOnce(
        "Ce préréglage n'existe plus.",
      );
      fireEvent.click(
        screen.getByRole("button", { name: "Choisir le préréglage Formation" }),
      );
      expect(await screen.findByRole("alert")).toBeDefined();

      vi.mocked(api.deletePreset).mockResolvedValueOnce({
        ...WITH_ONE,
        names: ["Tutoriel"],
      });
      fireEvent.click(
        screen.getByRole("button", {
          name: "Supprimer le préréglage Formation",
        }),
      );
      fireEvent.click(screen.getByRole("button", { name: "Supprimer" }));
      await vi.waitFor(() =>
        expect(
          screen.getByRole("list", { name: "Préréglages" }).textContent,
        ).toBe("TutorielActif"),
      );
      expect(screen.queryByRole("alert")).toBeNull();
    });
  });
});
