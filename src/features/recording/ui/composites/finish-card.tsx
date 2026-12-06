import { useEffect, useRef } from "react";
import type { FinishedVideo } from "@/shared/lib/finish-api";
import { FinishButton } from "../elements/finish-button";
import { FinishGlyph } from "../elements/finish-glyph";
import { VideoName } from "../elements/video-name";
import "../recording.css";
import {
  ActionError,
  FinalizingNotice,
  FinishDetails,
  MissingNotice,
} from "./finish-status";
import { FinishTitleBar } from "./finish-title-bar";

interface FinishCardProps {
  video: FinishedVideo;
  /** Un message du cœur à montrer sous les boutons (une action a échoué). */
  message: string | null;
  /** Une action est en cours : les boutons attendent pour qu'elle ne parte qu'une fois. */
  isBusy: boolean;
  onOpen: () => void;
  onReveal: () => void;
  onOpenFolder: () => void;
  onClose: () => void;
}

// Présentation seule : la fenêtre de fin de la maquette « Nommer d'abord », sans le champ du nom
// (T21). Trois états : en finalisation (boutons inactifs), prête, vidéo introuvable.
export function FinishCard({
  video,
  message,
  isBusy,
  onOpen,
  onReveal,
  onOpenFolder,
  onClose,
}: FinishCardProps) {
  const mainActionRef = useRef<HTMLButtonElement>(null);
  const isFinalizing = video.state === "finalizing";
  const isMissing = video.state === "missing";

  // L'action principale prend le focus dès que la vidéo est prête : Entrée l'ouvre.
  useEffect(() => {
    if (!isFinalizing) mainActionRef.current?.focus();
  }, [isFinalizing]);

  return (
    <section
      aria-labelledby="finish-title"
      aria-busy={isFinalizing}
      className="w-full rounded-(--rayon-carte) bg-(--surface) text-base text-(--texte) [animation:bar-enter_var(--duree-moyenne)_var(--courbe-entree)] [box-shadow:var(--ombre-flottante)]"
    >
      <FinishTitleBar onClose={onClose} />
      <div className="px-5 pt-5 pb-4">
        <VideoName name={video.name} />
        {isFinalizing && <FinalizingNotice duration={video.duration} />}
        {video.state === "ready" && <FinishDetails duration={video.duration} />}
        {isMissing && <MissingNotice fileName={video.fileName} />}
        <div className="mt-5 flex flex-wrap gap-2 border-t border-(--filet) pt-5">
          {isMissing ? (
            <FinishButton
              ref={mainActionRef}
              variant="primary"
              disabled={isBusy}
              onClick={onOpenFolder}
            >
              <FinishGlyph name="folder" className="size-[1.125rem]" />
              Ouvrir le dossier Vidéos\Wouzz
            </FinishButton>
          ) : (
            <>
              <FinishButton
                ref={mainActionRef}
                variant="primary"
                disabled={isFinalizing || isBusy}
                onClick={onOpen}
              >
                <FinishGlyph name="play" className="size-[1.125rem]" />
                Ouvrir
              </FinishButton>
              <FinishButton
                variant="secondary"
                disabled={isFinalizing || isBusy}
                onClick={onReveal}
              >
                <FinishGlyph name="folder" className="size-[1.125rem]" />
                Afficher dans le dossier
              </FinishButton>
            </>
          )}
        </div>
        {message !== null && !isMissing && <ActionError message={message} />}
        <div className="mt-3 flex items-center justify-end gap-2">
          <FinishButton variant="quiet" onClick={onClose}>
            Fermer
            <kbd className="rounded-(--rayon-controle) border border-(--contour) bg-(--surface-relevee) px-1 font-mono text-[0.8125rem] leading-snug">
              Échap
            </kbd>
          </FinishButton>
        </div>
      </div>
    </section>
  );
}
