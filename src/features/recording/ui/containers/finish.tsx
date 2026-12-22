import { useEffect } from "react";
import { FinishCard } from "../composites/finish-card";
import { useFinishWindowFit } from "./use-finish-window-fit";
import { useFinishedVideo } from "./use-finished-video";

// La fenêtre de fin d'enregistrement : le nom et la durée de la vidéo, « Renommer », « Ouvrir » et
// « Afficher dans le dossier ». Échap la ferme, comme « Fermer » ; quand la question « annuler l'export ? »
// est à l'écran, il vaut « ne pas fermer ». Fenêtre de contrôle : le cœur la protège de la capture avant
// de la montrer, elle n'apparaît jamais dans une vidéo.
export function Finish() {
  const controller = useFinishedVideo();
  const { video, close } = controller;
  const { isAskingToClose, keepExporting } = controller.videoExport;
  const cardRef = useFinishWindowFit(video !== null);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      // Une touche maintenue ne doit pas ouvrir puis refermer la question.
      if (event.key !== "Escape" || event.repeat) return;
      if (isAskingToClose) keepExporting();
      else close();
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [close, isAskingToClose, keepExporting]);

  if (video === null) return null;

  return (
    <main ref={cardRef} className="w-screen">
      <FinishCard
        video={video}
        message={controller.message}
        isBusy={controller.isBusy}
        captions={controller.captions.status}
        onCancelCaptions={controller.captions.cancel}
        subtitled={controller.subtitled.version}
        onCreateSubtitled={controller.subtitled.create}
        onCancelSubtitled={controller.subtitled.cancel}
        onOpenSubtitled={controller.subtitled.open}
        hasCaptions={controller.captions.status?.kind === "created"}
        onCorrectCaptions={controller.correctCaptions}
        videoExport={controller.videoExport}
        isRenaming={controller.isRenaming}
        nameFeedback={controller.nameFeedback}
        onRename={controller.rename}
        onOpen={controller.open}
        onReveal={controller.reveal}
        onOpenFolder={controller.openFolder}
        onClose={close}
      />
    </main>
  );
}
