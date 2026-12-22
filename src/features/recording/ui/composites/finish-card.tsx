import type { CaptionStatus, FinishedVideo } from "@/shared/lib/finish-api";
import "../recording.css";
import { ExportCloseDialog } from "./export-close-dialog";
import { ExportNotice } from "./export-notice";
import { CloseAction, FinishActions } from "./finish-actions";
import {
  ActionError,
  CaptionsNotice,
  FinishStatus,
  SubtitledNotice,
} from "./finish-status";
import { FinishTitleBar } from "./finish-title-bar";
import type { NameFeedback } from "./name-feedback";
import { RenameField } from "./rename-field";
import type { SubtitledVersion } from "./subtitled-version";
import { useFinishFocus } from "./use-finish-focus";
import type { VideoExportController } from "./video-export";

interface FinishCardProps {
  video: FinishedVideo;
  /** Un message du cœur à montrer sous les boutons (une action a échoué). */
  message: string | null;
  /** Une action est en cours : ses boutons attendent pour qu'elle ne parte qu'une fois. */
  isBusy: boolean;
  /** Un renommage est en cours : « Renommer » attend. */
  isRenaming: boolean;
  /** Le retour du cœur au dernier renommage (refus, ou « renommée »). */
  nameFeedback: NameFeedback | null;
  /** Demande le renommage ; `true` s'il a réussi. */
  onRename: (name: string) => Promise<boolean>;
  /** Où en sont les sous-titres ; `null` s'ils n'étaient pas demandés. */
  captions: CaptionStatus | null;
  onCancelCaptions: () => void;
  /** Où en est la version sous-titrée de la vidéo. */
  subtitled: SubtitledVersion;
  onCreateSubtitled: () => void;
  onCancelSubtitled: () => void;
  onOpenSubtitled: () => void;
  /** Un `.srt` existe à côté de la vidéo : « Corriger les sous-titres » est proposé. */
  hasCaptions: boolean;
  onCorrectCaptions: () => void;
  /** L'export de la vidéo selon un profil. */
  videoExport: VideoExportController;
  onOpen: () => void;
  onReveal: () => void;
  onOpenFolder: () => void;
  onClose: () => void;
}

// Présentation seule : la fenêtre de fin de la maquette « Nommer d'abord ». Trois états : en
// finalisation (champ et boutons inactifs), prête (le nom est sélectionné), vidéo introuvable. La
// fenêtre épouse la carte : une bordure fine remplace l'ombre, qu'une fenêtre sans marge couperait.
export function FinishCard({
  video,
  message,
  isBusy,
  isRenaming,
  nameFeedback,
  onRename,
  captions,
  onCancelCaptions,
  subtitled,
  onCreateSubtitled,
  onCancelSubtitled,
  onOpenSubtitled,
  hasCaptions,
  onCorrectCaptions,
  videoExport,
  onOpen,
  onReveal,
  onOpenFolder,
  onClose,
}: FinishCardProps) {
  const isFinalizing = video.state === "finalizing";
  const isMissing = video.state === "missing";
  const { mainActionRef, nameRef } = useFinishFocus({
    isFinalizing,
    isMissing,
    isRenamed: nameFeedback?.kind === "renamed",
  });

  return (
    <section
      aria-labelledby="finish-title"
      aria-busy={isFinalizing}
      className="@container relative w-full rounded-(--rayon-carte) border border-(--contour) bg-(--surface) text-base text-(--texte) [animation:bar-enter_var(--duree-moyenne)_var(--courbe-entree)]"
    >
      {/* Pendant la question, le reste de la carte n'est ni cliquable ni atteignable au clavier. */}
      <div inert={videoExport.isAskingToClose}>
        <FinishTitleBar onClose={onClose} />
        <div className="px-5 pt-5 pb-4">
          <RenameField
            key={video.name}
            name={video.name}
            fileName={video.fileName}
            isDisabled={isFinalizing || isMissing}
            isRenaming={isRenaming}
            feedback={isMissing ? null : nameFeedback}
            inputRef={nameRef}
            onRename={onRename}
          />
          <FinishStatus video={video} />
          <CaptionsNotice status={captions} onCancel={onCancelCaptions} />
          <FinishActions
            mainActionRef={mainActionRef}
            isFinalizing={isFinalizing}
            isMissing={isMissing}
            isBusy={isBusy}
            onOpen={onOpen}
            onReveal={onReveal}
            onOpenFolder={onOpenFolder}
            subtitled={subtitled}
            onCreateSubtitled={onCreateSubtitled}
            onOpenSubtitled={onOpenSubtitled}
            hasCaptions={hasCaptions}
            onCorrectCaptions={onCorrectCaptions}
            videoExport={videoExport}
          />
          {/* Pendant la transcription, sa propre barre dit l'avancement : une seule à la fois. */}
          {captions?.kind !== "transcribing" && (
            <SubtitledNotice version={subtitled} onCancel={onCancelSubtitled} />
          )}
          <ExportNotice
            state={videoExport.state}
            onCancel={videoExport.cancel}
          />
          {message !== null && !isMissing && <ActionError message={message} />}
          <CloseAction onClose={onClose} />
        </div>
      </div>
      {videoExport.isAskingToClose && (
        <ExportCloseDialog
          fallbackFocusRef={mainActionRef}
          onKeepExporting={videoExport.keepExporting}
          onCancelAndClose={videoExport.cancelAndClose}
        />
      )}
    </section>
  );
}
