/** Où en est l'export de la vidéo : à lancer, en cours, terminé, annulé, ou refusé (message du cœur). */
export type VideoExport =
  | { kind: "idle" }
  /** `profile` : le nom du profil ; `percent` : l'avancement annoncé par le cœur (0 à 99). */
  | { kind: "exporting"; profile: string; percent: number }
  /** `openError` : le message du cœur si « Ouvrir » a échoué, sinon `null`. */
  | { kind: "exported"; fileName: string; openError: string | null }
  /** Le créateur a annulé : aucun fichier ne reste, la vidéo est intacte. */
  | { kind: "cancelled" }
  | { kind: "failed"; message: string };

/** L'export et ses actions. */
export interface VideoExportController {
  state: VideoExport;
  /** La fenêtre du choix est ouverte : « Exporter… » attend ; le résultat précédent reste affiché. */
  isChoosing: boolean;
  start: () => void;
  cancel: () => void;
  open: () => void;
}
