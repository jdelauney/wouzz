import { ProgressNotice, ResultNotice } from "./finish-notices";
import { weightComparison } from "./format-weight";
import type { VideoExport } from "./video-export";

interface ExportNoticeProps {
  state: VideoExport;
  onCancel: () => void;
}

// L'export : « Export YouTube… 45 % » avec « Annuler », puis le résultat et son poids comparé à celui de
// la vidéo exportée ; la vidéo reste intacte.
export function ExportNotice({ state, onCancel }: ExportNoticeProps) {
  switch (state.kind) {
    case "exporting":
      return (
        <ProgressNotice
          label={`Export ${state.profile}`}
          percent={state.percent}
          onCancel={onCancel}
        />
      );
    case "exported":
      return state.openError === null ? (
        <ResultNotice
          text={`Vidéo exportée : « ${state.fileName} »`}
          detail={
            state.weight === null ? undefined : weightComparison(state.weight)
          }
          hasCheck
        />
      ) : (
        <ResultNotice text={state.openError} isProblem />
      );
    case "cancelled":
      return <ResultNotice text="Export annulé. La vidéo est intacte." />;
    case "failed":
      return <ResultNotice text={state.message} isProblem />;
    default:
      return null;
  }
}
