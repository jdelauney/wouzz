// La rubrique « À propos » branchée sur le cœur : elle montre le dernier résultat connu, suit les
// vérifications (celle du lancement comprise), en demande une au clic et garde le choix du lancement.

import { useEffect, useState } from "react";
import { useStartupCheck } from "@/features/settings/ui/containers/use-startup-check";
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
  const startup = useStartupCheck();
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

  return (
    <>
      <AboutSection
        update={update}
        isStartupCheckEnabled={startup.isEnabled}
        onToggleStartupCheck={startup.choose}
        onCheck={check}
        onOpenPage={openPage}
      />
      {startup.problem && (
        <p role="alert" className="mt-4 text-sm text-(--erreur)">
          {startup.problem}
        </p>
      )}
    </>
  );
}
