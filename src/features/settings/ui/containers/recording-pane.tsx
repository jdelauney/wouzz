// La rubrique « Enregistrement » avec ses données : le dossier des vidéos. Le chemin n'est jamais envoyé par
// la page : le cœur ouvre la boîte « Choisir un dossier » de Windows, vérifie qu'il peut y écrire, puis
// le garde. Un refus (dossier non inscriptible) arrive en message, l'ancien dossier reste.

import { useCallback, useEffect, useState } from "react";
import { RecordingSection } from "@/features/settings/ui/sections/recording-section";
import { fetchVideoFolder, pickVideoFolder } from "@/shared/lib/settings-api";

const READ_FAILED = "Le dossier des vidéos n'a pas pu être lu.";
const PICK_FAILED = "Le dossier n'a pas pu être choisi. L'ancien est gardé.";

type RecordingPaneProps = {
  /** Rétablit la rubrique ; la promesse se tient quand le cœur a répondu. */
  onReset: () => Promise<void>;
};

/** Le cœur répond par un message sans chemin technique : on le montre tel quel, sinon un texte général. */
function messageOf(error: unknown): string {
  return typeof error === "string" && error.length > 0 ? error : PICK_FAILED;
}

function useVideoFolder() {
  const [folder, setFolder] = useState<string | null>(null);
  const [isPicking, setIsPicking] = useState(false);
  const [problem, setProblem] = useState<string | null>(null);

  const read = useCallback(() => {
    return fetchVideoFolder()
      .then(setFolder)
      .catch((error: unknown) => {
        console.error("réglages : dossier illisible", error);
        setProblem(READ_FAILED);
      });
  }, []);

  useEffect(() => {
    read();
  }, [read]);

  const pick = useCallback(() => {
    setProblem(null);
    setIsPicking(true);
    pickVideoFolder()
      .then((chosen) => {
        // Annulé : rien ne change.
        if (chosen !== null) setFolder(chosen);
      })
      .catch((error: unknown) => {
        console.error("réglages : dossier refusé", error);
        setProblem(messageOf(error));
      })
      .finally(() => setIsPicking(false));
  }, []);

  return { folder, isPicking, problem, pick, read };
}

export function RecordingPane({ onReset }: RecordingPaneProps) {
  const video = useVideoFolder();
  return (
    <>
      <RecordingSection
        folder={video.folder}
        isPicking={video.isPicking}
        onPick={video.pick}
        onReset={() => onReset().then(video.read)}
      />
      {video.problem && (
        <p role="alert" className="mt-4 text-sm text-(--erreur)">
          {video.problem}
        </p>
      )}
    </>
  );
}
