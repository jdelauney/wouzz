import { useCallback, useEffect, useReducer } from "react";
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

  useEffect(() => {
    if (!isActive) return;
    let isCancelled = false;
    let stopListening = () => {};
    dispatch({ kind: "restart" });
    // L'écoute se pose avant d'ouvrir le micro : le cœur envoie le nom dès qu'il l'a, rien n'est manqué.
    listenMicCheck(dispatch)
      .then((unlisten) => {
        if (isCancelled) return unlisten();
        stopListening = unlisten;
        return startMicCheck();
      })
      .catch((error) => {
        // Écoute ou ouverture du micro en échec : l'erreur est journalisée (jamais un nom de micro).
        // L'état « aucun micro » n'est ici qu'un affichage de repli : il débloque « Terminer » et
        // propose « Réessayer » ; il ne dit pas que l'ordinateur n'a pas de micro.
        console.error("accueil : vérification du micro impossible", error);
        dispatch({ kind: "no-microphone" });
      });
    return () => {
      isCancelled = true;
      stopListening();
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
    startMicCheck().catch((error) => {
      console.error("accueil : nouvelle vérification impossible", error);
      dispatch({ kind: "no-microphone" });
    });
  }, []);

  return { state, recheck };
}
