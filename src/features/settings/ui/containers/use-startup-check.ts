// « Vérifier les mises à jour au lancement » : le choix gardé par le cœur. L'interrupteur bascule
// aussitôt ; si le fichier ne peut pas être écrit, il reprend la vraie valeur et un message le dit.

import { useEffect, useState } from "react";
import {
  chooseStartupCheck,
  fetchStartupCheck,
} from "@/shared/lib/updates-api";

const REFUSED = "Ce réglage n'a pas pu être appliqué.";

function logFailure(what: string) {
  return (error: unknown) => console.error(`réglages : ${what}`, error);
}

export function useStartupCheck() {
  const [isEnabled, setIsEnabled] = useState<boolean | null>(null);
  const [problem, setProblem] = useState<string | null>(null);

  useEffect(() => {
    fetchStartupCheck()
      .then(setIsEnabled)
      .catch(logFailure("choix du lancement illisible"));
  }, []);

  const choose = (next: boolean) => {
    setProblem(null);
    setIsEnabled(next);
    chooseStartupCheck(next).catch((error: unknown) => {
      logFailure("choix du lancement non gardé")(error);
      // Le cœur répond par un message sans détail technique : on le montre tel quel.
      setProblem(typeof error === "string" ? error : REFUSED);
      fetchStartupCheck()
        .then(setIsEnabled)
        .catch(logFailure("choix du lancement illisible"));
    });
  };

  return { isEnabled, problem, choose };
}
