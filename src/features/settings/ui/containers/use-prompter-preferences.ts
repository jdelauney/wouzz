// Les préférences du prompteur côté Réglages : lues à l'ouverture de la rubrique, enregistrées sans attendre
// de bouton (les changements rapprochés partent ensemble, au bout de ~300 ms), et mises à jour quand le
// prompteur les change de son côté. Le cœur revérifie et refuse ce qui est hors bornes : on montre son
// message et on reprend ce qu'il garde. Une écriture en attente part aussi à la fermeture de la rubrique
// ou des Réglages (`pending-writes`).

import { useCallback, useEffect, useRef, useState } from "react";
import { registerPendingWrite } from "@/features/settings/ui/containers/pending-writes";
import {
  DEFAULT_PROMPTER_PREFERENCES,
  fetchPrompterPreferences,
  listenPrompterPreferences,
  type PrompterPreferences,
  savePrompterPreferences,
} from "@/shared/lib/prompter-preferences-api";

/** Délai de regroupement : une rafale de changements (curseur, saisie) donne une seule écriture. */
const SAVE_DELAY_MS = 300;
const READ_FAILED = "Les préférences du prompteur n'ont pas pu être lues.";
const SAVE_FAILED =
  "Les préférences du prompteur n'ont pas pu être gardées. Réessayez.";

/** Le cœur répond par un message sans détail technique : on le montre tel quel, sinon un texte général. */
function messageOf(error: unknown): string {
  return typeof error === "string" && error.length > 0 ? error : SAVE_FAILED;
}

export function usePrompterPreferences() {
  const [preferences, setPreferences] = useState<PrompterPreferences | null>(
    null,
  );
  const [problem, setProblem] = useState<string | null>(null);
  // Les dernières préférences montrées, et la minuterie du regroupement (`null` : rien n'attend).
  const latest = useRef<PrompterPreferences | null>(null);
  const timer = useRef<ReturnType<typeof setTimeout> | null>(null);
  // Écritures parties au cœur et pas encore répondues : leur écho ne doit pas écraser un réglage plus récent.
  const inFlight = useRef(0);
  // File des écritures : chacune part quand la précédente est finie, la plus récente gagne toujours.
  const queue = useRef<Promise<void>>(Promise.resolve());

  const show = useCallback((next: PrompterPreferences) => {
    latest.current = next;
    setPreferences(next);
  }, []);

  const reread = useCallback(() => {
    fetchPrompterPreferences().then(show, (error: unknown) => {
      console.error("réglages : préférences du prompteur illisibles", error);
      setProblem(READ_FAILED);
    });
  }, [show]);

  const send = useCallback(
    (toSend: PrompterPreferences) => {
      inFlight.current += 1;
      queue.current = queue.current
        .then(() => savePrompterPreferences(toSend))
        .catch((error: unknown) => {
          console.error("réglages : préférences du prompteur refusées", error);
          setProblem(messageOf(error));
          reread();
        })
        .finally(() => {
          inFlight.current -= 1;
        });
      return queue.current;
    },
    [reread],
  );

  /** Envoie tout de suite ce qui attend ; `undefined` si rien n'attend. */
  const flush = useCallback((): Promise<void> | undefined => {
    if (timer.current === null || latest.current === null) return undefined;
    clearTimeout(timer.current);
    timer.current = null;
    return send(latest.current);
  }, [send]);

  const change = useCallback(
    (next: PrompterPreferences) => {
      setProblem(null);
      show(next);
      if (timer.current !== null) clearTimeout(timer.current);
      timer.current = setTimeout(() => {
        timer.current = null;
        send(next);
      }, SAVE_DELAY_MS);
    },
    [send, show],
  );

  const restoreOrigin = useCallback(() => {
    change(DEFAULT_PROMPTER_PREFERENCES);
    flush();
  }, [change, flush]);

  useEffect(() => {
    let isCancelled = false;
    let stopListening: (() => void) | undefined;
    // L'écoute d'abord, la lecture ensuite : aucun changement du prompteur ne passe entre les deux.
    listenPrompterPreferences((next) => {
      const isBusy = timer.current !== null || inFlight.current > 0;
      if (!isCancelled && !isBusy) show(next);
    })
      .then((stop) => {
        if (isCancelled) return stop();
        stopListening = stop;
        reread();
      })
      .catch((error: unknown) => {
        console.error("réglages : écoute du prompteur impossible", error);
        setProblem(READ_FAILED);
      });
    const unregister = registerPendingWrite(flush);
    return () => {
      isCancelled = true;
      stopListening?.();
      unregister();
      flush();
    };
  }, [flush, reread, show]);

  return { preferences, problem, change, restoreOrigin };
}
