// La ligne « Version X disponible » du panneau : un lien vers la page de téléchargement. Rien n'est
// affiché tant que le cœur n'annonce pas de version plus récente, même si la vérification échoue.

import { useEffect, useState } from "react";
import {
  fetchAvailableUpdate,
  listenAvailableUpdate,
  openUpdatePage,
} from "@/shared/lib/updates-api";
import { Button } from "@/shared/ui/button";

function logFailure(what: string) {
  return (error: unknown) =>
    console.error(`panneau de l'icône : ${what}`, error);
}

function openPage() {
  openUpdatePage().catch(logFailure("page de téléchargement impossible"));
}

/** La version à annoncer : lue à l'ouverture, puis suit les vérifications du cœur. */
function useAvailableUpdate() {
  const [version, setVersion] = useState<string | null>(null);

  useEffect(() => {
    let isCancelled = false;
    let hasEvent = false;
    let stopListening: (() => void) | undefined;
    // L'écoute d'abord, la lecture ensuite : un résultat arrivé entre les deux n'est pas perdu.
    listenAvailableUpdate((next) => {
      hasEvent = true;
      if (!isCancelled) setVersion(next);
    })
      .then((stop) => {
        if (isCancelled) return stop();
        stopListening = stop;
        return fetchAvailableUpdate().then((first) => {
          if (!isCancelled && !hasEvent) setVersion(first);
        });
      })
      .catch(logFailure("mise à jour inconnue"));
    return () => {
      isCancelled = true;
      stopListening?.();
    };
  }, []);

  return version;
}

export function UpdateNotice() {
  const version = useAvailableUpdate();
  if (version === null) return null;

  return (
    <Button
      type="button"
      variant="link"
      className="h-(--cible) cursor-pointer justify-start px-3 text-sm underline"
      onClick={openPage}
    >
      Version {version} disponible
    </Button>
  );
}
