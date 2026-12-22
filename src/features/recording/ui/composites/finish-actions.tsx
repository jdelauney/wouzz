import type { Ref } from "react";
import { FinishButton } from "../elements/finish-button";
import { FinishGlyph } from "../elements/finish-glyph";
import type { SubtitledVersion } from "./subtitled-version";
import type { VideoExportController } from "./video-export";

interface FinishActionsProps {
  /** Le bouton principal (« Ouvrir », ou « Ouvrir le dossier » si la vidéo a disparu) : il reçoit le focus. */
  mainActionRef: Ref<HTMLButtonElement>;
  isFinalizing: boolean;
  isMissing: boolean;
  /** Une action est en cours : les boutons attendent pour qu'elle ne parte qu'une fois. */
  isBusy: boolean;
  subtitled: SubtitledVersion;
  onCreateSubtitled: () => void;
  onOpenSubtitled: () => void;
  /** Un `.srt` existe à côté de la vidéo : « Corriger les sous-titres » est proposé. */
  hasCaptions: boolean;
  onCorrectCaptions: () => void;
  videoExport: VideoExportController;
  onOpen: () => void;
  onReveal: () => void;
  onOpenFolder: () => void;
}

const GLYPH = "size-[1.125rem]";

// Les actions sur la vidéo : « Ouvrir » et « Afficher dans le dossier » (inactifs pendant la
// finalisation), ou seulement « Ouvrir le dossier » quand la vidéo a disparu.
export function FinishActions({
  mainActionRef,
  isFinalizing,
  isMissing,
  isBusy,
  subtitled,
  onCreateSubtitled,
  onOpenSubtitled,
  hasCaptions,
  onCorrectCaptions,
  videoExport,
  onOpen,
  onReveal,
  onOpenFolder,
}: FinishActionsProps) {
  const isDisabled = isFinalizing || isBusy;
  const isExporting =
    videoExport.isChoosing || videoExport.state.kind === "exporting";
  return (
    <div className="mt-5 flex flex-wrap gap-2 border-t border-(--filet) pt-5">
      {isMissing ? (
        <FinishButton
          ref={mainActionRef}
          variant="primary"
          disabled={isBusy}
          onClick={onOpenFolder}
        >
          <FinishGlyph name="folder" className={GLYPH} />
          Ouvrir le dossier Vidéos\Wouzz
        </FinishButton>
      ) : (
        <>
          <FinishButton
            ref={mainActionRef}
            variant="primary"
            disabled={isDisabled}
            onClick={onOpen}
          >
            <FinishGlyph name="play" className={GLYPH} />
            Ouvrir
          </FinishButton>
          <FinishButton
            variant="secondary"
            disabled={isDisabled}
            onClick={onReveal}
          >
            <FinishGlyph name="folder" className={GLYPH} />
            Afficher dans le dossier
          </FinishButton>
          {subtitled.kind === "created" ? (
            <FinishButton variant="secondary" onClick={onOpenSubtitled}>
              <FinishGlyph name="play" className={GLYPH} />
              Ouvrir la version sous-titrée
            </FinishButton>
          ) : (
            <FinishButton
              variant="secondary"
              disabled={
                isDisabled || isExporting || subtitled.kind === "creating"
              }
              onClick={onCreateSubtitled}
            >
              Créer une version sous-titrée
            </FinishButton>
          )}
          {hasCaptions && (
            <FinishButton
              variant="secondary"
              disabled={isDisabled || subtitled.kind === "creating"}
              onClick={onCorrectCaptions}
            >
              Corriger les sous-titres
            </FinishButton>
          )}
          <ExportButtons
            videoExport={videoExport}
            isDisabled={isDisabled || subtitled.kind === "creating"}
          />
        </>
      )}
    </div>
  );
}

interface ExportButtonsProps {
  videoExport: VideoExportController;
  /** La vidéo n'est pas prête, ou une autre création tourne. */
  isDisabled: boolean;
}

// « Exporter… », et « Ouvrir la vidéo exportée » une fois le fichier créé : on peut exporter de nouveau.
function ExportButtons({ videoExport, isDisabled }: ExportButtonsProps) {
  const { kind } = videoExport.state;
  return (
    <>
      <FinishButton
        variant="secondary"
        disabled={isDisabled || videoExport.isChoosing || kind === "exporting"}
        onClick={videoExport.start}
      >
        Exporter…
      </FinishButton>
      {videoExport.hasExportedFile && kind !== "exporting" && (
        <FinishButton variant="secondary" onClick={videoExport.open}>
          <FinishGlyph name="play" className={GLYPH} />
          Ouvrir la vidéo exportée
        </FinishButton>
      )}
    </>
  );
}

interface CloseActionProps {
  onClose: () => void;
}

// « Fermer » avec sa touche : la vidéo reste dans son dossier.
export function CloseAction({ onClose }: CloseActionProps) {
  return (
    <div className="mt-3 flex items-center justify-end gap-2">
      <FinishButton variant="quiet" onClick={onClose}>
        Fermer
        <kbd className="rounded-(--rayon-controle) border border-(--contour) bg-(--surface-relevee) px-1 font-mono text-[0.8125rem] leading-snug">
          Échap
        </kbd>
      </FinishButton>
    </div>
  );
}
