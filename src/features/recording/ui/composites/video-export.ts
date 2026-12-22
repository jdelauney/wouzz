import type { ExportWeight } from "@/shared/lib/export-api";

/** Où en est l'export de la vidéo : à lancer, en cours, terminé, annulé, ou refusé (message du cœur). */
export type VideoExport =
  | { kind: "idle" }
  /** `profile` : le nom du profil ; `percent` : l'avancement annoncé par le cœur (0 à 99). */
  | { kind: "exporting"; profile: string; percent: number }
  /** `openError` : le message du cœur si « Ouvrir » a échoué, sinon `null`. */
  | {
      kind: "exported";
      fileName: string;
      weight: ExportWeight | null;
      openError: string | null;
    }
  /** Le créateur a annulé : aucun fichier ne reste, la vidéo est intacte. */
  | { kind: "cancelled" }
  | { kind: "failed"; message: string };

/** L'export et ses actions. */
export interface VideoExportController {
  state: VideoExport;
  /** Un export de cette fenêtre a créé un fichier : il reste ouvrable après un échec ou un abandon. */
  hasExportedFile: boolean;
  /** La fenêtre du choix est ouverte : « Exporter… » attend ; le résultat précédent reste affiché. */
  isChoosing: boolean;
  start: () => void;
  cancel: () => void;
  open: () => void;
  /** La fermeture est demandée pendant l'export : la question est à l'écran. */
  isAskingToClose: boolean;
  /** « Continuer l'export » : la fenêtre reste, rien ne change. */
  keepExporting: () => void;
  /** « Annuler l'export et fermer ». */
  cancelAndClose: () => void;
}
