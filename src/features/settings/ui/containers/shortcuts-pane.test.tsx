import {
  act,
  cleanup,
  fireEvent,
  render,
  screen,
  waitFor,
} from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { readCapture } from "@/features/settings/ui/shortcut-capture";
import * as api from "@/shared/lib/shortcuts-api";
import { ShortcutsPane } from "./shortcuts-pane";

vi.mock("@/shared/lib/shortcuts-api", () => ({
  fetchShortcuts: vi.fn(),
  beginShortcutCapture: vi.fn(),
  endShortcutCapture: vi.fn(),
  assignShortcut: vi.fn(),
  restoreShortcut: vi.fn(),
}));

const ROWS: api.ShortcutRow[] = [
  {
    action: "record",
    title: "Enregistrer ou arrêter",
    label: "Ctrl + Maj + R",
    isDefault: true,
  },
  {
    action: "zoom",
    title: "Zoom en direct",
    label: "Ctrl + Maj + G",
    isDefault: true,
  },
];

const ZOOM_CAPSULE = /^Enregistrer un raccourci : Zoom en direct/;

async function startZoomCapture() {
  render(<ShortcutsPane />);
  const capsule = await screen.findByRole("button", { name: ZOOM_CAPSULE });
  // `act` attend aussi la pose de l'écoute du clavier : le texte seul peut s'afficher juste avant elle.
  await act(async () => {
    fireEvent.click(capsule);
  });
  expect(screen.getByText("Pressez votre raccourci…")).toBeDefined();
}

function press(init: KeyboardEventInit & { keyCode?: number }) {
  fireEvent.keyDown(window, init);
}

describe("ShortcutsPane", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    vi.mocked(api.fetchShortcuts).mockResolvedValue(ROWS);
    vi.mocked(api.beginShortcutCapture).mockResolvedValue();
    vi.mocked(api.endShortcutCapture).mockResolvedValue();
  });
  afterEach(cleanup);

  it("montre une ligne par action avec son raccourci dans une capsule", async () => {
    render(<ShortcutsPane />);

    expect(await screen.findByText("Zoom en direct")).toBeDefined();
    expect(screen.getByText("Ctrl + Maj + G")).toBeDefined();
    expect(screen.getByText("Ctrl + Maj + R")).toBeDefined();
  });

  it("sous Annoter, une seule ligne en lecture seule dit que la molette choisit la forme", async () => {
    vi.mocked(api.fetchShortcuts).mockResolvedValue([
      ...ROWS,
      {
        action: "annotate",
        title: "Annoter (maintenir)",
        label: "Ctrl + Maj + D",
        isDefault: true,
      },
    ]);
    render(<ShortcutsPane />);

    const annotate = await screen.findByRole("button", {
      name: /^Enregistrer un raccourci : Annoter/,
    });
    const line = screen.getByText(
      "Forme d'annotation : molette pendant Annoter (Libre → Ligne → Flèche → Rectangle → Rectangle arrondi → Cercle ou ellipse)",
    );
    expect(
      annotate.compareDocumentPosition(line) & Node.DOCUMENT_POSITION_FOLLOWING,
    ).toBeTruthy();
    expect(screen.queryByRole("button", { name: /Forme/ })).toBeNull();
    expect(screen.queryByText(/Forme : /)).toBeNull();
  });

  it("Échap pendant la capture : rien ne change, les raccourcis sont reposés", async () => {
    await startZoomCapture();
    expect(api.beginShortcutCapture).toHaveBeenCalledTimes(1);

    press({ key: "Escape", keyCode: 27 });

    await waitFor(() =>
      expect(api.endShortcutCapture).toHaveBeenCalledTimes(1),
    );
    expect(api.assignShortcut).not.toHaveBeenCalled();
    expect(screen.queryByText("Pressez votre raccourci…")).toBeNull();
    expect(screen.getByText("Ctrl + Maj + G")).toBeDefined();
  });

  it("la combinaison pressée part au cœur, et la liste à jour la remplace", async () => {
    vi.mocked(api.assignShortcut).mockResolvedValue([
      ROWS[0],
      { ...ROWS[1], label: "Ctrl + Alt + Z", isDefault: false },
    ]);
    await startZoomCapture();

    press({ key: "z", keyCode: 0x5a, ctrlKey: true, altKey: true });

    expect(await screen.findByText("Ctrl + Alt + Z")).toBeDefined();
    expect(api.assignShortcut).toHaveBeenCalledWith("zoom", {
      ctrl: true,
      alt: true,
      shift: false,
      win: false,
      key: 0x5a,
    });
  });

  it("un refus du cœur reste sous la ligne, l'ancien raccourci est gardé", async () => {
    vi.mocked(api.assignShortcut).mockRejectedValue(
      "Ajoutez Ctrl ou Alt à cette touche.",
    );
    await startZoomCapture();

    press({ key: "z", keyCode: 0x5a });

    expect(
      await screen.findByText("Ajoutez Ctrl ou Alt à cette touche."),
    ).toBeDefined();
    expect(screen.getByText("Ctrl + Maj + G")).toBeDefined();
  });

  it("un modificateur seul attend la suite", async () => {
    await startZoomCapture();

    press({ key: "Control", keyCode: 17, ctrlKey: true });

    expect(screen.getByText("Pressez votre raccourci…")).toBeDefined();
    expect(api.assignShortcut).not.toHaveBeenCalled();
  });

  it("Rétablir est désactivé à l'origine et ramène l'origine sinon", async () => {
    const changed: api.ShortcutRow[] = [
      ROWS[0],
      { ...ROWS[1], label: "Ctrl + Alt + Z", isDefault: false },
    ];
    vi.mocked(api.fetchShortcuts).mockResolvedValue(changed);
    vi.mocked(api.restoreShortcut).mockResolvedValue(ROWS);
    render(<ShortcutsPane />);
    const restoreZoom = await screen.findByRole("button", {
      name: "Rétablir le raccourci d'origine : Zoom en direct",
    });
    const restoreRecord = screen.getByRole("button", {
      name: "Rétablir le raccourci d'origine : Enregistrer ou arrêter",
    });
    expect((restoreRecord as HTMLButtonElement).disabled).toBe(true);

    fireEvent.click(restoreZoom);

    expect(await screen.findByText("Ctrl + Maj + G")).toBeDefined();
    expect(api.restoreShortcut).toHaveBeenCalledWith("zoom");
  });

  it("Rétablir refusé montre le message et garde le raccourci actuel", async () => {
    vi.mocked(api.fetchShortcuts).mockResolvedValue([
      { ...ROWS[1], label: "Ctrl + Alt + Z", isDefault: false },
    ]);
    vi.mocked(api.restoreShortcut).mockRejectedValue(
      "Ce raccourci est déjà pris par « Projecteur ».",
    );
    render(<ShortcutsPane />);

    fireEvent.click(
      await screen.findByRole("button", {
        name: "Rétablir le raccourci d'origine : Zoom en direct",
      }),
    );

    expect(
      await screen.findByText("Ce raccourci est déjà pris par « Projecteur »."),
    ).toBeDefined();
    expect(screen.getByText("Ctrl + Alt + Z")).toBeDefined();
  });

  it("quitter la rubrique en pleine capture repose les raccourcis", async () => {
    await startZoomCapture();

    cleanup();

    expect(api.endShortcutCapture).toHaveBeenCalledTimes(1);
  });
});

describe("readCapture", () => {
  const base = {
    key: "g",
    keyCode: 0x47,
    ctrlKey: false,
    altKey: false,
    shiftKey: false,
    metaKey: false,
  };

  it("n'envoie que les modificateurs et le code de touche", () => {
    expect(readCapture({ ...base, ctrlKey: true, shiftKey: true })).toEqual({
      kind: "keys",
      keys: { ctrl: true, alt: false, shift: true, win: false, key: 0x47 },
    });
  });

  it("Échap annule, un modificateur attend", () => {
    expect(readCapture({ ...base, key: "Escape", keyCode: 27 })).toEqual({
      kind: "cancel",
    });
    expect(readCapture({ ...base, key: "Meta", keyCode: 91 })).toEqual({
      kind: "wait",
    });
  });
});
