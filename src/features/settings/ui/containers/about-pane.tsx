// La rubrique « À propos » branchée sur le cœur : elle montre le dernier résultat connu, suit les
// vérifications (celle du lancement comprise) et en demande une au clic.

import { useEffect, useState } from "react";
import { AboutSection } from "@/features/settings/ui/sections/about-section";
import {
  checkForUpdates,
  fetchUpdateState,
  listenUpdateState,
  openUpdatePage,
  type UpdateState,
} from "@/shared/lib/updates-api";

function logFailure(what: string) {
  return (error: unknown) => console.error(`réglages : ${what}`, error);
}

function openPage() {
  openUpdatePage().catch(logFailure("page de téléchargement impossible"));
}

/** L'état des mises à jour : lu à l'ouverture, puis suit les événements du cœur. */
function useUpdateState() {
  const [update, setUpdate] = useState<UpdateState | null>(null);

  useEffect(() => {
    let isCancelled = false;
    let hasEvent = false;
    let stopListening: (() => void) | undefined;
    // L'écoute d'abord, la lecture ensuite : un résultat arrivé entre les deux n'est pas perdu.
    listenUpdateState((next) => {
      hasEvent = true;
      if (!isCancelled) setUpdate(next);
    })
      .then((stop) => {
        if (isCancelled) return stop();
        stopListening = stop;
        return fetchUpdateState().then((first) => {
          if (!isCancelled && !hasEvent) setUpdate(first);
        });
      })
      .catch(logFailure("version introuvable"));
    return () => {
      isCancelled = true;
      stopListening?.();
    };
  }, []);

  return [update, setUpdate] as const;
}

export function AboutPane() {
  const [update, setUpdate] = useUpdateState();
  if (update === null) return null;
  const { installed } = update;

  function check() {
    setUpdate({ installed, status: "checking" });
    checkForUpdates()
      .then((result) => {
        // « En cours » : la vérification du lancement répondra par un événement, peut-être déjà reçu.
        if (result.status !== "checking") setUpdate(result);
      })
      .catch((error) => {
        logFailure("vérification impossible")(error);
        setUpdate({ installed, status: "failed" });
      });
  }

  return <AboutSection update={update} onCheck={check} onOpenPage={openPage} />;
}
