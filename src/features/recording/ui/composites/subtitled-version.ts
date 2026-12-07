/** Où en est la version sous-titrée de la vidéo : à créer, en création, créée, ou refusée (message du cœur). */
export type SubtitledVersion =
  | { kind: "idle" }
  | { kind: "creating" }
  /** `openError` : le message du cœur si « Ouvrir » a échoué, sinon `null`. */
  | { kind: "created"; openError: string | null }
  | { kind: "failed"; message: string };
