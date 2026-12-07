/** Où en est la version sous-titrée de la vidéo : à créer, en création, créée, annulée, ou refusée (message du cœur). */
export type SubtitledVersion =
  | { kind: "idle" }
  /** `percent` : l'avancement annoncé par le cœur (0 à 100). */
  | { kind: "creating"; percent: number }
  /** `openError` : le message du cœur si « Ouvrir » a échoué, sinon `null`. */
  | { kind: "created"; openError: string | null }
  /** Le créateur a annulé : rien n'est créé, la vidéo est intacte. */
  | { kind: "cancelled" }
  | { kind: "failed"; message: string };
