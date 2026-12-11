// @vitest-environment jsdom

import { act, cleanup, render } from "@testing-library/react";
import { useMemo, useState } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { parse } from "@/features/prompter/domain/markdown-parse";
import { useEngine } from "@/features/prompter/ui/containers/use-engine";

// Sans `globals`, Testing Library ne nettoie pas seul le DOM entre deux tests.
afterEach(() => cleanup());

/** Horloge et boucle d'animation contrôlées à la main. */
function installFakeFrames() {
  let time = 0;
  let pending: FrameRequestCallback | null = null;

  vi.stubGlobal("performance", { now: () => time });
  vi.stubGlobal("requestAnimationFrame", (cb: FrameRequestCallback) => {
    pending = cb;
    return 1;
  });
  vi.stubGlobal("cancelAnimationFrame", () => {
    pending = null;
  });

  return {
    /** Avance le temps puis exécute la frame en attente. */
    tick(ms: number) {
      time += ms;
      const cb = pending;
      pending = null;
      if (cb) cb(time);
    },
    hasPendingFrame: () => pending !== null,
  };
}

const DOC = parse("un deux trois quatre cinq six sept huit");
const DOC_SECTIONS = parse("# Un\n\nalpha beta\n\n# Deux\n\ngamma delta");

function Probe({
  doc = DOC,
  onRender,
}: {
  doc?: typeof DOC;
  onRender: (h: ReturnType<typeof useEngine>) => void;
}) {
  const handle = useEngine({ doc, wpm: 150 });
  onRender(handle);
  return null;
}

/** Sonde dont la source change en cours de route, comme lors d'un changement de script. */
function ProbeSource({
  onRender,
}: {
  onRender: (
    h: ReturnType<typeof useEngine>,
    setSource: (md: string) => void,
  ) => void;
}) {
  const [markdown, setMarkdown] = useState(
    "un deux trois quatre cinq six sept huit",
  );
  const doc = useMemo(() => parse(markdown), [markdown]);
  const handle = useEngine({ doc, wpm: 150 });
  onRender(handle, setMarkdown);
  return null;
}

/** Même sonde, mais avec la vitesse pilotée de l'extérieur comme le fera l'appli. */
function ProbePilotee({
  onRender,
}: {
  onRender: (
    h: ReturnType<typeof useEngine>,
    setWpm: (n: number) => void,
  ) => void;
}) {
  const [wpm, setWpm] = useState(150);
  const handle = useEngine({ doc: DOC, wpm });
  onRender(handle, setWpm);
  return null;
}

/** Sonde qui demande une reprise dès le premier rendu. */
function ProbeReprise({
  resume,
  onRender,
}: {
  resume: { wordProgress: number };
  onRender: (h: ReturnType<typeof useEngine>) => void;
}) {
  const handle = useEngine({ doc: DOC, wpm: 150, resume });
  onRender(handle);
  return null;
}

describe("useEngine", () => {
  let frames: ReturnType<typeof installFakeFrames>;

  beforeEach(() => {
    frames = installFakeFrames();
  });

  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it("expose une progression nulle au montage", () => {
    let handle = null as ReturnType<typeof useEngine> | null;
    render(<Probe onRender={(h) => (handle = h)} />);

    expect(handle?.snapshot.wordProgress).toBe(0);
    expect(handle?.cursor.tokenIndex).toBe(0);
    expect(handle?.snapshot.state).toBe("idle");
  });

  it("ne demande pas de frame tant que la lecture n'a pas démarré", () => {
    render(<Probe onRender={() => {}} />);

    expect(frames.hasPendingFrame()).toBe(false);
  });

  it("avance la progression frame après frame en lecture", () => {
    let handle = null as ReturnType<typeof useEngine> | null;
    render(<Probe onRender={(h) => (handle = h)} />);

    act(() => handle?.play());
    act(() => frames.tick(60_000));

    expect(handle?.snapshot.wordProgress).toBeGreaterThan(0);
    expect(handle?.snapshot.state).not.toBe("idle");
  });

  it("fait suivre le curseur de token", () => {
    let handle = null as ReturnType<typeof useEngine> | null;
    render(<Probe onRender={(h) => (handle = h)} />);

    act(() => handle?.seekToken(4));

    expect(handle?.cursor.tokenIndex).toBe(4);
  });

  it("arrête de demander des frames après une pause", () => {
    let handle = null as ReturnType<typeof useEngine> | null;
    render(<Probe onRender={(h) => (handle = h)} />);

    act(() => handle?.play());
    act(() => frames.tick(1_000));
    act(() => handle?.pause());

    // Sans attendre la frame suivante : `pause()` doit annuler tout de suite.
    // Vérifier seulement après un tick de plus laisserait passer un `pause()`
    // qui oublierait d'annuler, puisque la boucle se corrigerait d'elle-même.
    expect(frames.hasPendingFrame()).toBe(false);

    act(() => frames.tick(1_000));
    expect(frames.hasPendingFrame()).toBe(false);
  });

  it("abandonne la boucle de l'ancien document quand la source change", () => {
    let handle = null as ReturnType<typeof useEngine> | null;
    let setSource: ((md: string) => void) | null = null;
    render(
      <ProbeSource
        onRender={(h, s) => {
          handle = h;
          setSource = s;
        }}
      />,
    );

    act(() => handle?.play());
    act(() => frames.tick(500));
    expect(frames.hasPendingFrame()).toBe(true);

    act(() => setSource?.("alpha beta gamma delta"));

    // La frame de l'ancien moteur doit avoir été annulée, sinon elle garderait
    // `frame.current` occupé et la lecture du nouveau script ne démarrerait pas.
    expect(frames.hasPendingFrame()).toBe(false);

    act(() => handle?.play());
    expect(frames.hasPendingFrame()).toBe(true);
  });

  it("bascule entre lecture et pause avec toggle", () => {
    let handle = null as ReturnType<typeof useEngine> | null;
    render(<Probe onRender={(h) => (handle = h)} />);

    act(() => handle?.toggle());
    expect(handle?.snapshot.state).toBe("playing");

    act(() => handle?.toggle());
    expect(handle?.snapshot.state).toBe("paused");
  });

  it("bascule sur l'état réel du moteur, pas sur le dernier rendu", () => {
    let handle = null as ReturnType<typeof useEngine> | null;
    render(<Probe onRender={(h) => (handle = h)} />);

    // Deux bascules dans le même lot, sans rendu entre les deux. C'est le seul
    // cas qui distingue `engine.snapshot()` du snapshot React figé dans la
    // closure : avec ce dernier, le second appel verrait encore « idle » et
    // relancerait la lecture au lieu de la mettre en pause.
    act(() => {
      handle?.toggle();
      handle?.toggle();
    });

    expect(handle?.snapshot.state).toBe("paused");
  });

  it("saute à une position exprimée en poids", () => {
    let handle = null as ReturnType<typeof useEngine> | null;
    render(<Probe onRender={(h) => (handle = h)} />);

    const cible = DOC.totalWeight / 2;
    act(() => handle?.seekWord(cible));

    expect(handle?.snapshot.wordProgress).toBeCloseTo(cible, 5);
  });

  it("saute au premier mot d'une section", () => {
    let handle = null as ReturnType<typeof useEngine> | null;
    render(<Probe doc={DOC_SECTIONS} onRender={(h) => (handle = h)} />);

    const deuxieme = DOC_SECTIONS.sections[1];
    act(() => handle?.seekSection(deuxieme.id));

    expect(handle?.cursor.tokenIndex).toBe(deuxieme.tokenRange[0]);
  });

  it("garde la position acquise quand la vitesse change", () => {
    let handle = null as ReturnType<typeof useEngine> | null;
    let setWpm: ((n: number) => void) | null = null;
    render(
      <ProbePilotee
        onRender={(h, s) => {
          handle = h;
          setWpm = s;
        }}
      />,
    );

    act(() => handle?.play());
    act(() => frames.tick(1_000));

    const avant = handle?.snapshot.wordProgress;
    expect(avant).toBeGreaterThan(0);

    // C'est le seul test qui garde l'omission délibérée de `wpm` dans les
    // dépendances du moteur. L'y remettre recréerait le moteur à chaque
    // changement de vitesse, et la lecture repartirait de zéro en plein
    // enregistrement.
    act(() => setWpm?.(300));

    expect(handle?.snapshot.wordProgress).toBeCloseTo(avant ?? 0, 5);
  });

  it("place le curseur dès le PREMIER rendu quand une reprise est demandée", () => {
    const cible = DOC.totalWeight / 2;
    const rendus: number[] = [];
    render(
      <ProbeReprise
        resume={{ wordProgress: cible }}
        onRender={(h) => rendus.push(h.snapshot.wordProgress)}
      />,
    );

    // C'est le premier rendu qui compte, pas le dernier. Rattraper la position
    // dans un effet laisserait une image affichée au tout début du script :
    // ouvrir un fichier ferait clignoter le prompteur sur son premier mot.
    expect(rendus[0]).toBeCloseTo(cible, 5);
  });

  it("annule la boucle au démontage", () => {
    let handle = null as ReturnType<typeof useEngine> | null;
    const view = render(<Probe onRender={(h) => (handle = h)} />);

    act(() => handle?.play());
    view.unmount();

    expect(frames.hasPendingFrame()).toBe(false);
  });
});
