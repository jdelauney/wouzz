// Les écritures en attente des rubriques (un réglage groupé qui n'est pas encore parti au cœur). Les Réglages
// les envoient toutes avant de se fermer : rien de ce que le créateur vient de régler n'est perdu.

type Flush = () => Promise<void> | undefined;

const flushers = new Set<Flush>();

/** Enregistre la fonction d'envoi d'une rubrique ; rend celle qui la retire (à la fermeture de la rubrique). */
export function registerPendingWrite(flush: Flush): () => void {
  flushers.add(flush);
  return () => {
    flushers.delete(flush);
  };
}

/** Envoie ce qui attend, quoi qu'il arrive ; `undefined` si rien n'attendait (la fermeture part aussitôt). */
export function flushPendingWrites(): Promise<unknown> | undefined {
  const sending = [...flushers]
    .map((flush) => flush())
    .filter((sent) => sent !== undefined);
  return sending.length > 0 ? Promise.allSettled(sending) : undefined;
}
