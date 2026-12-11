// Les préférences du prompteur côté page, partagées avec les Réglages : lues à l'ouverture, suivies
// quand les Réglages les changent, et gardées après une courte pause quand on les change ici
// (vitesse, taille, miroir). Un changement local se voit tout de suite à l'écran ; l'enregistrement
// est regroupé pour ne pas écrire à chaque cran du curseur.

import { useCallback, useEffect, useRef, useState } from "react";
import {
  DEFAULT_PROMPTER_PREFERENCES,
  fetchPrompterPreferences,
  listenPrompterPreferences,
  type PrompterPreferences,
  savePrompterPreferences,
} from "@/shared/lib/prompter-preferences-api";

/** Pause avant d'écrire : un glissement de curseur change la vitesse à chaque pixel. */
const SAVE_DELAY_MS = 300;

function samePreferences(a: PrompterPreferences, b: PrompterPreferences) {
  return JSON.stringify(a) === JSON.stringify(b);
}

export function usePrompterPreferences() {
  const [preferences, setPreferences] = useState<PrompterPreferences | null>(
    null,
  );
  const [saveFailed, setSaveFailed] = useState(false);
  // Les préférences les plus récentes, lues par les gestes sans attendre le prochain rendu.
  const latest = useRef<PrompterPreferences | null>(null);
  const timer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  // Un changement local n'est pas encore parti vers le cœur.
  const isDirty = useRef(false);
  // Les écritures se suivent : une ancienne valeur n'arrive jamais après une récente.
  const queue = useRef<Promise<void>>(Promise.resolve());
  const pendingWrites = useRef(0);

  const show = useCallback((next: PrompterPreferences) => {
    latest.current = next;
    setPreferences(next);
  }, []);

  useEffect(() => {
    let isCancelled = false;
    fetchPrompterPreferences()
      .then((first) => {
        if (!isCancelled && latest.current === null) show(first);
      })
      .catch((error) => {
        // Sans préférences relues, le prompteur s'ouvre avec les valeurs d'origine.
        console.error("prompteur : préférences illisibles", error);
        if (!isCancelled && latest.current === null) {
          show(DEFAULT_PROMPTER_PREFERENCES);
        }
      });
    return () => {
      isCancelled = true;
    };
  }, [show]);

  // Les Réglages changent une valeur : le prompteur ouvert la suit. Pendant un réglage local (en
  // attente ou en cours d'écriture), l'événement est ignoré : c'est l'écho d'une valeur plus ancienne
  // ou de la nôtre, et l'appliquer ferait sauter le curseur sous la main.
  useEffect(() => {
    let isCancelled = false;
    let stopListening: (() => void) | undefined;
    listenPrompterPreferences((incoming) => {
      if (isDirty.current || pendingWrites.current > 0) return;
      if (latest.current && samePreferences(latest.current, incoming)) return;
      show(incoming);
    })
      .then((stop) => {
        if (isCancelled) return stop();
        stopListening = stop;
      })
      .catch((error) =>
        console.error("prompteur : réglages non écoutés", error),
      );
    return () => {
      isCancelled = true;
      stopListening?.();
    };
  }, [show]);

  /** Écrit tout de suite ce qui attend ; rend la main une fois l'écriture finie. */
  const flush = useCallback((): Promise<void> => {
    clearTimeout(timer.current);
    if (!isDirty.current || latest.current === null) return queue.current;
    isDirty.current = false;
    const toWrite = latest.current;
    pendingWrites.current += 1;
    queue.current = queue.current
      .then(() => savePrompterPreferences(toWrite))
      .then(() => setSaveFailed(false))
      .catch((error) => {
        console.error("prompteur : réglages non enregistrés", error);
        setSaveFailed(true);
      })
      .finally(() => {
        pendingWrites.current -= 1;
      });
    return queue.current;
  }, []);

  /** Change les préférences ici : visible tout de suite, enregistré après une courte pause. */
  const update = useCallback(
    (change: (current: PrompterPreferences) => PrompterPreferences) => {
      if (latest.current === null) return;
      show(change(latest.current));
      isDirty.current = true;
      clearTimeout(timer.current);
      timer.current = setTimeout(() => void flush(), SAVE_DELAY_MS);
    },
    [flush, show],
  );

  return { preferences, saveFailed, update, flush };
}
