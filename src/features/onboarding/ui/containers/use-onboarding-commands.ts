import { useState } from "react";
import {
  finishOnboarding,
  openMicSettings,
  quitOnboarding,
} from "@/shared/lib/onboarding-api";

/**
 * Les commandes que l'accueil envoie au cœur : « Terminer », la croix et les paramètres du micro.
 * `isBusy` reste vrai après « Terminer » ou la croix, jusqu'à la fermeture de la fenêtre par le cœur
 * (un refus le remet à faux) : pas de double envoi.
 */
export function useOnboardingCommands() {
  const [isBusy, setIsBusy] = useState(false);

  const send = (command: () => Promise<void>) => {
    setIsBusy(true);
    command().catch((error) => {
      console.error("accueil : commande refusée", error);
      setIsBusy(false);
    });
  };

  const openSettings = () => {
    openMicSettings().catch((error) => {
      console.error("accueil : paramètres du micro non ouverts", error);
    });
  };

  return {
    isBusy,
    finish: () => send(finishOnboarding),
    quit: () => send(quitOnboarding),
    openSettings,
  };
}
