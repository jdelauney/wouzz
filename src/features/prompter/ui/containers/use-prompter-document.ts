// Le texte du prompteur et la position de lecture côté page : lus à l'ouverture, gardés après une
// courte pause de frappe et à la fermeture. Le cœur décide : il refuse un texte hors bornes et garde
// l'ancien ; la page ne fait que répéter la limite de 20 000 caractères pour l'arrêter à la saisie.

import { useCallback, useEffect, useRef, useState } from "react";
import { sameProgress } from "@/features/prompter/domain/resume-point";
import {
  type ClippedText,
  clipInsertion,
} from "@/features/prompter/domain/text-limit";
import {
  fetchPrompterDocument,
  MAX_TEXT_CHARS,
  type PrompterDocument,
  type PrompterProgress,
  savePrompterDocument,
} from "@/shared/lib/prompter-api";

/** Pause de frappe avant d'écrire : le disque est lent, pas d'écriture à chaque touche. */
const SAVE_DELAY_MS = 500;
const SAVE_PROBLEM =
  "Le texte n'a pas pu être enregistré. Il reste affiché : continuez ou réessayez.";

/** Rend la position de lecture du moment, ou `null` si la lecture n'est pas ouverte. */
export type ProgressSource = () => PrompterProgress | null;

export function usePrompterDocument() {
  const [document, setDocument] = useState<PrompterDocument | null>(null);
  const [problem, setProblem] = useState<string | null>(null);
  // Le document le plus récent, lu par les gestes sans attendre le prochain rendu.
  const latest = useRef<PrompterDocument | null>(null);
  const timer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  // Le document à garder, tant qu'il n'est pas écrit ; `null` : rien à écrire.
  const pending = useRef<PrompterDocument | null>(null);
  // Les écritures se suivent : un ancien texte n'arrive jamais après un récent.
  // Chaque maillon dit si son écriture a réussi.
  const queue = useRef<Promise<boolean>>(Promise.resolve(true));
  // La vue « Lire » : sa position change à chaque image, elle n'est relue qu'au moment de garder.
  const progressSource = useRef<ProgressSource | null>(null);

  useEffect(() => {
    let isCancelled = false;
    fetchPrompterDocument()
      .then((first) => {
        if (isCancelled) return;
        latest.current = first;
        setDocument(first);
      })
      // Sans texte relu, la fenêtre reste cachée : le cœur la referme et prévient la personne.
      .catch((error) => console.error("prompteur : lecture impossible", error));
    return () => {
      isCancelled = true;
    };
  }, []);

  /** Reprend la position de lecture du moment (fermeture, passage en « Écrire ») avant d'écrire. */
  const pullProgress = useCallback(() => {
    const current = progressSource.current?.();
    if (!current || latest.current === null) return;
    if (sameProgress(latest.current.progress, current)) return;
    const next = { ...latest.current, progress: current };
    latest.current = next;
    pending.current = next;
  }, []);

  /** Écrit tout de suite ce qui attend ; rend la main une fois l'écriture finie, `true` si elle a réussi. */
  const flush = useCallback((): Promise<boolean> => {
    clearTimeout(timer.current);
    pullProgress();
    const toWrite = pending.current;
    if (toWrite === null) return queue.current;
    pending.current = null;
    queue.current = queue.current
      .then(() => savePrompterDocument(toWrite))
      .then(() => {
        setProblem(null);
        return true;
      })
      .catch((error) => {
        console.error("prompteur : enregistrement impossible", error);
        // Le texte reste à garder : la prochaine frappe ou la fermeture réessaie.
        pending.current ??= toWrite;
        setProblem(SAVE_PROBLEM);
        return false;
      });
    return queue.current;
  }, [pullProgress]);

  /** Applique un changement au document et programme son écriture. */
  const update = useCallback(
    (patch: Partial<PrompterDocument>) => {
      if (latest.current === null) return;
      const next = { ...latest.current, ...patch };
      latest.current = next;
      pending.current = next;
      setDocument(next);
      clearTimeout(timer.current);
      timer.current = setTimeout(() => void flush(), SAVE_DELAY_MS);
    },
    [flush],
  );

  /** Garde la saisie, coupée à la limite sans toucher à la fin du texte ; rend le texte retenu et le curseur. */
  const changeText = useCallback(
    (typed: string, caret: number): ClippedText => {
      const clipped = clipInsertion(
        latest.current?.text ?? "",
        typed,
        caret,
        MAX_TEXT_CHARS,
      );
      update({ text: clipped.text });
      return clipped;
    },
    [update],
  );
  /** Garde la position de lecture (au plus toutes les 5 s en lecture, à la pause, à la sortie). */
  const changeProgress = useCallback(
    (progress: PrompterProgress) => {
      if (latest.current && sameProgress(latest.current.progress, progress))
        return;
      update({ progress });
    },
    [update],
  );

  /** La vue « Lire » s'inscrit pour qu'une fermeture garde la position exacte ; `null` au départ. */
  const registerProgressSource = useCallback(
    (source: ProgressSource | null) => {
      progressSource.current = source;
    },
    [],
  );

  return {
    document,
    problem,
    changeText,
    changeProgress,
    registerProgressSource,
    flush,
  };
}
