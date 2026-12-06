import { useEffect, useState } from "react";
import {
  finishOnboarding,
  openMicSettings,
  quitOnboarding,
} from "@/shared/lib/onboarding-api";

/** Au-delà, la fenêtre ne s'est pas fermée malgré une commande réussie : la page se débloque. */
export const CLOSE_TIMEOUT_MS = 3000;

/**
 * Les commandes que l'accueil envoie au cœur : « Terminer », la croix et les paramètres du micro.
 * `isBusy` reste vrai après « Terminer » ou la croix, jusqu'à la fermeture de la fenêtre par le cœur
 * (un refus, ou une fenêtre qui reste ouverte au-delà de `CLOSE_TIMEOUT_MS`, le remet à faux) : pas de
 * double envoi, et jamais de page figée.
 */
export function useOnboardingCommands() {
  const [isBusy, setIsBusy] = useState(false);

  useEffect(() => {
    if (!isBusy) return;
    const timer = setTimeout(() => setIsBusy(false), CLOSE_TIMEOUT_MS);
    return () => clearTimeout(timer);
  }, [isBusy]);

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
