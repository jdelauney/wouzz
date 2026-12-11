import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import type { Document } from "@/features/prompter/domain/markdown-types";
import {
  type Cursor,
  cumulativeWeights,
  resolveCursor,
  sectionStartWeight,
} from "@/features/prompter/domain/playback-cursor";
import {
  createEngine,
  type Snapshot,
} from "@/features/prompter/domain/playback-engine";

export type EngineHandle = {
  snapshot: Snapshot;
  cursor: Cursor;
  play(): void;
  pause(): void;
  toggle(): void;
  setSpeed(wpm: number): void;
  seekWord(wordProgress: number): void;
  seekToken(tokenIndex: number): void;
  seekSection(sectionId: string): void;
};

/**
 * Position à laquelle reprendre la lecture, en poids. Un objet neuf par
 * chargement : c'est son identité, et non sa valeur, qui signale qu'une reprise
 * est demandée — deux chargements successifs peuvent viser le même poids.
 */
export type ResumeRequest = { wordProgress: number };

export function useEngine({
  doc,
  wpm,
  resume = null,
}: {
  doc: Document;
  wpm: number;
  resume?: ResumeRequest | null;
}): EngineHandle {
  const cum = useMemo(() => cumulativeWeights(doc), [doc]);

  // Lue au moment de créer le moteur. Charger un document remplace `doc`, donc
  // le moteur : sans cette valeur initiale, le moteur neuf naîtrait à zéro et
  // le `seek` de l'appelant frapperait celui qu'on jette.
  const resumeRef = useRef(resume);
  resumeRef.current = resume;

  // biome-ignore lint/correctness/useExhaustiveDependencies: `wpm` volontairement absent, voir ci-dessous
  const engine = useMemo(
    () =>
      createEngine({
        totalWeight: doc.totalWeight,
        wpm,
        now: () => performance.now(),
        initialProgress: resumeRef.current?.wordProgress ?? 0,
      }),
    // Volontairement sans `wpm` : changer de vitesse ne doit pas recréer le
    // moteur et perdre la progression. C'est setSpeed qui s'en charge.
    [doc],
  );

  const [snapshot, setSnapshot] = useState<Snapshot>(() => engine.snapshot());
  const frame = useRef<number | null>(null);

  const stop = useCallback(() => {
    if (frame.current !== null) {
      cancelAnimationFrame(frame.current);
      frame.current = null;
    }
  }, []);

  /** Relit le moteur et poursuit la boucle tant que la lecture est en cours. */
  const pump = useCallback(() => {
    const next = engine.snapshot();
    setSnapshot(next);

    if (next.state === "playing") {
      frame.current = requestAnimationFrame(pump);
    } else {
      frame.current = null;
    }
  }, [engine]);

  const start = useCallback(() => {
    if (frame.current === null) {
      frame.current = requestAnimationFrame(pump);
    }
  }, [pump]);

  // `engine` dans les dépendances, pas seulement `stop` : changer de document
  // recrée le moteur, et sans cette annulation la frame de l'ancien continuerait
  // de tourner. Elle laisserait `frame.current` occupé, ce qui bloquerait
  // silencieusement toute relecture du nouveau document.
  // biome-ignore lint/correctness/useExhaustiveDependencies: `engine` relance le nettoyage à chaque document
  useEffect(() => stop, [stop, engine]);

  useEffect(() => {
    engine.setSpeed(wpm);
    setSnapshot(engine.snapshot());
  }, [engine, wpm]);

  // Recharger le MÊME fichier ne change pas `doc`, donc ne recrée pas le
  // moteur : la position initiale ci-dessus ne serait alors jamais appliquée.
  // Le garde évite de marquer le moteur comme démarré quand il vient de naître
  // au bon endroit — sans lui, un document neuf passerait de « idle » à
  // « paused » sans que rien n'ait été joué.
  useEffect(() => {
    if (!resume) return;
    if (engine.snapshot().wordProgress === resume.wordProgress) return;
    engine.seek(resume.wordProgress);
    setSnapshot(engine.snapshot());
  }, [engine, resume]);

  const refresh = useCallback(() => setSnapshot(engine.snapshot()), [engine]);

  const handle: EngineHandle = {
    snapshot,
    cursor: resolveCursor(doc, cum, snapshot.wordProgress),

    play() {
      engine.play();
      refresh();
      start();
    },
    pause() {
      engine.pause();
      stop();
      refresh();
    },
    toggle() {
      if (engine.snapshot().state === "playing") handle.pause();
      else handle.play();
    },
    setSpeed(next) {
      engine.setSpeed(next);
      refresh();
    },
    seekWord(wordProgress) {
      engine.seek(wordProgress);
      refresh();
    },
    seekToken(tokenIndex) {
      const clamped = Math.max(0, Math.min(tokenIndex, doc.tokens.length - 1));
      engine.seek(cum[clamped]);
      refresh();
    },
    seekSection(sectionId) {
      engine.seek(sectionStartWeight(doc, cum, sectionId));
      refresh();
    },
  };

  return handle;
}
