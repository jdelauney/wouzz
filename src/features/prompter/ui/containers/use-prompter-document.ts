// Le texte du prompteur côté page : lu à l'ouverture, gardé après une courte pause de frappe et à la
// fermeture. Le cœur décide : il refuse un texte hors bornes et garde l'ancien ; la page ne fait que
// répéter la limite de 20 000 caractères pour l'arrêter à la saisie.

import { useCallback, useEffect, useRef, useState } from "react";
import {
  fetchPrompterDocument,
  MAX_TEXT_CHARS,
  type PrompterDocument,
  savePrompterDocument,
} from "@/shared/lib/prompter-api";

/** Pause de frappe avant d'écrire : le disque est lent, pas d'écriture à chaque touche. */
const SAVE_DELAY_MS = 500;
const SAVE_PROBLEM =
  "Le texte n'a pas pu être enregistré. Il reste affiché : continuez ou réessayez.";

/** Le texte coupé à la limite, en caractères Unicode comme le cœur (un emoji compte pour un). */
export function clipToLimit(text: string): string {
  const characters = Array.from(text);
  if (characters.length <= MAX_TEXT_CHARS) return text;
  return characters.slice(0, MAX_TEXT_CHARS).join("");
}

export function usePrompterDocument() {
  const [document, setDocument] = useState<PrompterDocument | null>(null);
  const [problem, setProblem] = useState<string | null>(null);
  // Le document le plus récent, lu par les gestes sans attendre le prochain rendu.
  const latest = useRef<PrompterDocument | null>(null);
  const timer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  // Le document à garder, tant qu'il n'est pas écrit ; `null` : rien à écrire.
  const pending = useRef<PrompterDocument | null>(null);
  // Les écritures se suivent : un ancien texte n'arrive jamais après un récent.
  const queue = useRef<Promise<void>>(Promise.resolve());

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

  /** Écrit tout de suite ce qui attend ; rend la main une fois l'écriture finie (réussie ou non). */
  const flush = useCallback((): Promise<void> => {
    clearTimeout(timer.current);
    const toWrite = pending.current;
    if (toWrite === null) return queue.current;
    pending.current = null;
    queue.current = queue.current
      .then(() => savePrompterDocument(toWrite))
      .then(() => setProblem(null))
      .catch((error) => {
        console.error("prompteur : enregistrement impossible", error);
        // Le texte reste à garder : la prochaine frappe ou la fermeture réessaie.
        pending.current ??= toWrite;
        setProblem(SAVE_PROBLEM);
      });
    return queue.current;
  }, []);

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

  const changeText = useCallback(
    (typed: string) => update({ text: clipToLimit(typed) }),
    [update],
  );
  const changeSpeed = useCallback(
    (speedWpm: number) => update({ speedWpm }),
    [update],
  );
  const changeTextSize = useCallback(
    (textSize: number) => update({ textSize }),
    [update],
  );

  return { document, problem, changeText, changeSpeed, changeTextSize, flush };
}
