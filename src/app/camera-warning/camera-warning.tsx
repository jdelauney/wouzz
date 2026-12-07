// La fenêtre « camera-warning » : le message qui dit pourquoi la bulle caméra n'a pas pu s'ouvrir.
// Fenêtre de contrôle : le cœur la protège de la capture avant de la montrer (jamais dans la vidéo).
// Même boîte de dialogue que l'avertissement du micro ; Échap ferme.

import { useEffect, useState } from "react";
import {
  CAMERA_MESSAGES,
  type CameraProblem,
  closeCameraWarning,
  fetchCameraProblem,
  openCameraSettings,
} from "@/shared/lib/camera-api";
import { notifyWindowReady } from "@/shared/lib/recording-api";
import { Button } from "@/shared/ui/button";
import "@/features/recording/ui/recording.css";

const BUTTON_CLASSES = "h-(--cible) cursor-pointer px-4 text-sm";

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

export function CameraWarningWindow() {
  const problem = useCameraProblem();
  useEscapeToClose();
  if (problem === null) return null;
  return (
    <main className="grid h-screen w-screen place-items-center">
      <CameraWarningDialog problem={problem} />
    </main>
  );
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

// Présentation seule : « titre, texte, boutons à droite », comme l'avertissement du micro. Le bouton
// principal prend le focus ; « Ouvrir les paramètres de la caméra » n'existe que pour l'accès refusé.
function CameraWarningDialog({ problem }: { problem: CameraProblem }) {
  const { title, text } = CAMERA_MESSAGES[problem];
  const isAccessDenied = problem === "access-denied";
  return (
    <div
      role="alertdialog"
      aria-modal="true"
      aria-labelledby="camera-warning-title"
      aria-describedby="camera-warning-text"
      className="flex max-w-105 flex-col gap-4 rounded-(--rayon-carte) bg-(--surface) p-6 text-(--texte) [animation:bar-enter_var(--duree-moyenne)_var(--courbe-entree)] [box-shadow:var(--ombre-flottante)]"
    >
      <div className="flex items-center gap-3">
        <svg
          viewBox="0 0 24 24"
          width="24"
          height="24"
          fill="none"
          stroke="currentColor"
          strokeWidth="2"
          strokeLinecap="round"
          strokeLinejoin="round"
          aria-hidden="true"
          className="shrink-0 text-(--alerte)"
        >
          <path d="M15 10l5-3v10l-5-3M3 7h12v10H3zM3 3l18 18" />
        </svg>
        <h1
          id="camera-warning-title"
          className="text-lg leading-tight font-semibold"
        >
          {title}
        </h1>
      </div>
      <p
        id="camera-warning-text"
        className="text-sm leading-normal text-(--texte-secondaire)"
      >
        {text}
      </p>
      <div className="flex flex-wrap justify-end gap-2">
        <Button
          type="button"
          variant={isAccessDenied ? "outline" : "default"}
          autoFocus={!isAccessDenied}
          onClick={() =>
            closeCameraWarning().catch(logFailure("fermeture impossible"))
          }
          className={BUTTON_CLASSES}
        >
          Fermer
        </Button>
        {isAccessDenied && (
          <Button
            type="button"
            autoFocus
            onClick={() =>
              openCameraSettings().catch(logFailure("paramètres introuvables"))
            }
            className={BUTTON_CLASSES}
          >
            Ouvrir les paramètres de la caméra
          </Button>
        )}
      </div>
    </div>
  );
}
