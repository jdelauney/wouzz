// Le niveau du micro de la ligne « Micro » du panneau. Ce container est le seul à écouter l'événement
// léger du cœur : seule la jauge se redessine 20 fois par seconde, pas la liste déroulante autour.

import { useEffect, useState } from "react";
import { listenMicLevel } from "@/shared/lib/panel-api";
import { MicGauge } from "@/shared/ui/mic-gauge";

/** Le niveau du micro (0 à 1), reçu par un événement léger du cœur tant que le panneau est ouvert. */
function useMicLevel(): number {
  const [level, setLevel] = useState(0);
  useEffect(() => {
    let isCancelled = false;
    let stopListening: (() => void) | undefined;
    listenMicLevel((next) => {
      if (!isCancelled) setLevel(next);
    })
      .then((stop) => {
        if (isCancelled) return stop();
        stopListening = stop;
      })
      .catch((error) =>
        console.error("panneau de l'icône : niveau du micro illisible", error),
      );
    return () => {
      isCancelled = true;
      stopListening?.();
    };
  }, []);
  return level;
}

type MicLevelProps = {
  /** Le texte qui nomme la jauge, pour les lecteurs d'écran. */
  labelId: string;
};

/** La jauge du panneau, branchée sur le niveau du micro. */
export function MicLevel({ labelId }: MicLevelProps) {
  const level = useMicLevel();
  return <MicGauge level={level} labelId={labelId} variant="compact" />;
}
