import { useRef, useState } from "react";
import {
  type FinishedVideo,
  renameFinishedVideo,
} from "@/shared/lib/finish-api";
import type { NameFeedback } from "../composites/name-feedback";

const RENAME_FAILED = "La vidéo n'a pas pu être renommée.";

interface VideoRenameOptions {
  video: FinishedVideo | null;
  /** La vidéo à jour, après un renommage réussi. */
  onRenamed: (video: FinishedVideo) => void;
  /** Après un refus : relit l'état du cœur, la vidéo a pu devenir introuvable. */
  onRefused: () => Promise<void>;
}

export interface VideoRename {
  /** Le retour du cœur au dernier renommage : le refus et sa raison, ou « renommée ». */
  nameFeedback: NameFeedback | null;
  isRenaming: boolean;
  /** Renomme la vidéo (nom tapé, sans extension) ; `true` si elle porte le nouveau nom. */
  rename: (name: string) => Promise<boolean>;
  /** Se termine quand le renommage en cours est fini (réussi ou refusé) ; tout de suite sinon. */
  whenSettled: () => Promise<void>;
}

// Demande le renommage au cœur. Un refus laisse la vidéo comme elle est (le cœur le garantit) et ne
// montre que sa raison.
async function requestRename(
  name: string,
  {
    onRenamed,
    onRefused,
    onFeedback,
  }: Pick<VideoRenameOptions, "onRenamed" | "onRefused"> & {
    onFeedback: (feedback: NameFeedback) => void;
  },
): Promise<boolean> {
  try {
    const renamed = await renameFinishedVideo(name);
    onRenamed(renamed);
    onFeedback({ kind: "renamed", fileName: renamed.fileName });
    return true;
  } catch (error) {
    const text = typeof error === "string" ? error : RENAME_FAILED;
    onFeedback({ kind: "error", text });
    await onRefused();
    return false;
  }
}

// Le renommage du nom tapé. La promesse du renommage en cours est gardée : « Ouvrir » (cliqué juste
// après avoir tapé le nom, la perte du focus lance le renommage) l'attend, et ouvre ainsi la vidéo
// sous son nouveau nom si le renommage a réussi, sous l'ancien s'il a été refusé.
export function useVideoRename({
  video,
  onRenamed,
  onRefused,
}: VideoRenameOptions): VideoRename {
  const [nameFeedback, setNameFeedback] = useState<NameFeedback | null>(null);
  const [isRenaming, setIsRenaming] = useState(false);
  const pending = useRef<Promise<unknown>>(Promise.resolve());

  const rename = (name: string): Promise<boolean> => {
    // Un nom inchangé ne fait rien.
    if (video === null || name.trim() === video.name) {
      return Promise.resolve(false);
    }
    setIsRenaming(true);
    const started = requestRename(name, {
      onRenamed,
      onRefused,
      onFeedback: setNameFeedback,
    }).finally(() => setIsRenaming(false));
    pending.current = started;
    return started;
  };

  return {
    nameFeedback,
    isRenaming,
    rename,
    whenSettled: () => pending.current.then(() => undefined),
  };
}
