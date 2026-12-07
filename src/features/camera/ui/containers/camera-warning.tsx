// La fenêtre « camera-warning » : le message qui dit pourquoi la bulle caméra n'a pas pu s'ouvrir.
// Fenêtre de contrôle : le cœur la protège de la capture avant de la montrer (jamais dans la vidéo).
// Même boîte de dialogue que l'avertissement du micro ; Échap ferme.

import { useEffect, useState } from "react";
import {
  type CameraProblem,
  closeCameraWarning,
  fetchCameraProblem,
  openCameraSettings,
} from "@/shared/lib/camera-api";
import { notifyWindowReady } from "@/shared/lib/recording-api";
import { CameraWarningDialog } from "../composites/camera-warning-dialog";

function logFailure(what: string) {
  return (error: unknown) =>
    console.error(`message de la caméra : ${what}`, error);
}

/** Demande au cœur quel message montrer, puis le prévient que le contenu est prêt (il montre alors la fenêtre). */
function useCameraProblem(): CameraProblem | null {
  const [problem, setProblem] = useState<CameraProblem | null>(null);
  useEffect(() => {
    let isCancelled = false;
    fetchCameraProblem()
      .then((fetched) => {
        if (!isCancelled) setProblem(fetched);
      })
      .catch(logFailure("texte introuvable"));
    return () => {
      isCancelled = true;
    };
  }, []);
  useEffect(() => {
    if (problem === null) return;
    notifyWindowReady().catch(logFailure("le cœur n'a pas été prévenu"));
  }, [problem]);
  return problem;
}

function useEscapeToClose() {
  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        closeCameraWarning().catch(logFailure("fermeture impossible"));
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, []);
}

export function CameraWarningWindow() {
  const problem = useCameraProblem();
  useEscapeToClose();
  const close = () => {
    closeCameraWarning().catch(logFailure("fermeture impossible"));
  };
  const openSettings = () => {
    openCameraSettings().catch(logFailure("paramètres introuvables"));
  };
  if (problem === null) return null;
  return (
    <main className="grid h-screen w-screen place-items-center">
      <CameraWarningDialog
        problem={problem}
        onClose={close}
        onOpenSettings={openSettings}
      />
    </main>
  );
}
