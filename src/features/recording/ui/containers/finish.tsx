import { useEffect } from "react";
import { FinishCard } from "../composites/finish-card";
import { useFinishedVideo } from "./use-finished-video";

// La fenêtre de fin d'enregistrement : le nom et la durée de la vidéo, « Renommer », « Ouvrir » et
// « Afficher dans le dossier ». Échap la ferme, comme « Fermer ». Fenêtre de contrôle : le cœur la protège de la
// capture avant de la montrer, elle n'apparaît jamais dans une vidéo.
export function Finish() {
  const {
    video,
    message,
    isBusy,
    nameFeedback,
    rename,
    open,
    reveal,
    openFolder,
    close,
  } = useFinishedVideo();

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") close();
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  });

  if (video === null) return null;

  return (
    <main className="grid h-screen w-screen content-start p-4">
      <FinishCard
        video={video}
        message={message}
        isBusy={isBusy}
        nameFeedback={nameFeedback}
        onRename={rename}
        onOpen={open}
        onReveal={reveal}
        onOpenFolder={openFolder}
        onClose={close}
      />
    </main>
  );
}
