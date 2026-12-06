import { useCallback, useEffect, useReducer, useRef } from "react";
import {
  listenMicCheck,
  startMicCheck,
  stopMicCheck,
} from "@/shared/lib/onboarding-api";
import { type MicCheckState, micCheckReducer } from "../mic-check-state";

/** Au-delà, un micro qui ne répond pas vaut « aucun micro » : « Terminer » ne reste jamais bloqué. */
export const CHECK_TIMEOUT_MS = 6000;

const FIRST_STATE: MicCheckState = { status: "checking" };

/**
 * La vérification du micro : active seulement à l'étape 2. Le cœur ouvre le micro quand on y arrive
 * et le ferme quand on la quitte (fonction de nettoyage) ; « Terminer » et la croix ferment
 * l'accueil, donc le cœur le ferme aussi de son côté.
 */
export function useMicCheck(isActive: boolean) {
  const [state, dispatch] = useReducer(micCheckReducer, FIRST_STATE);
  // Null tant que l'écoute n'est pas posée : « Vérifier de nouveau » la repose alors avant le micro.
  const stopListening = useRef<(() => void) | null>(null);

  useEffect(() => {
    if (!isActive) return;
    let isCancelled = false;
    dispatch({ kind: "restart" });
    // L'écoute se pose avant d'ouvrir le micro : le cœur envoie le nom dès qu'il l'a, rien n'est manqué.
    listenMicCheck(dispatch)
      .then((unlisten) => {
        if (isCancelled) return unlisten();
        stopListening.current = unlisten;
        return startMicCheck();
      })
      .catch((error) => {
        // Écoute ou ouverture du micro en échec : journalisé (jamais un nom de micro). Ce n'est pas
        // un constat d'absence de micro : « vérification impossible » débloque « Terminer ».
        console.error("accueil : vérification du micro impossible", error);
        dispatch({ kind: "check-failed" });
      });
    return () => {
      isCancelled = true;
      stopListening.current?.();
      stopListening.current = null;
      stopMicCheck().catch((error) => {
        console.error("accueil : micro non fermé", error);
      });
    };
  }, [isActive]);

  useEffect(() => {
    if (!isActive || state.status !== "checking") return;
    const timer = setTimeout(
      () => dispatch({ kind: "no-microphone" }),
      CHECK_TIMEOUT_MS,
    );
    return () => clearTimeout(timer);
  }, [isActive, state.status]);

  const recheck = useCallback(() => {
    dispatch({ kind: "restart" });
    const fail = (error: unknown) => {
      console.error("accueil : nouvelle vérification impossible", error);
      dispatch({ kind: "check-failed" });
    };
    if (stopListening.current) {
      startMicCheck().catch(fail);
      return;
    }
    listenMicCheck(dispatch)
      .then((unlisten) => {
        stopListening.current = unlisten;
        return startMicCheck();
      })
      .catch(fail);
  }, []);

  return { state, recheck };
}
