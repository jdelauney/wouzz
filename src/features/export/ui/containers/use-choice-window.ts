// La fenêtre du choix et le cœur : ce qu'elle lit à l'ouverture, les étapes de l'outil d'export et de
// la vérification de la limite, et la réponse envoyée.

import { useCallback, useEffect, useState } from "react";
import {
  answerExportChoice,
  type ExportChoice,
  type ExportChoiceState,
  type ExportLimitCheck,
  type ExportToolState,
  fetchExportChoice,
  listenExportLimitCheck,
  listenExportToolState,
  openExportToolSources,
  startExportToolDownload,
} from "@/shared/lib/export-api";
import { notifyWindowReady } from "@/shared/lib/recording-api";

const UNKNOWN_FAILURE =
  "Le choix n'a pas pu être envoyé. Fermez la fenêtre, puis réessayez.";

function logFailure(what: string) {
  return (error: unknown) => console.error(`choix du profil : ${what}`, error);
}

// Lit les profils auprès du cœur, puis le prévient : il montre la fenêtre une fois la liste affichée.
export function useChoiceState(onLoaded: (state: ExportChoiceState) => void) {
  const [state, setState] = useState<ExportChoiceState | null>(null);

  useEffect(() => {
    let isCancelled = false;
    fetchExportChoice()
      .then((fetched) => {
        if (isCancelled || fetched === null) return;
        onLoaded(fetched);
        setState(fetched);
      })
      .catch(logFailure("profils introuvables"));
    return () => {
      isCancelled = true;
    };
  }, [onLoaded]);

  useEffect(() => {
    if (state === null) return;
    notifyWindowReady().catch(logFailure("le cœur n'a pas été prévenu"));
  }, [state]);

  return state;
}

// Une écoute du cœur, le temps de la fenêtre.
function useCoreEvent<T>(
  listen: (onChange: (value: T) => void) => Promise<() => void>,
  onChange: (value: T) => void,
  what: string,
) {
  useEffect(() => {
    let isCancelled = false;
    let stopListening: (() => void) | undefined;
    listen(onChange)
      .then((stop) => {
        if (isCancelled) return stop();
        stopListening = stop;
      })
      .catch(logFailure(what));
    return () => {
      isCancelled = true;
      stopListening?.();
    };
  }, [listen, onChange, what]);
}

// Les étapes après « Exporter », écoutées dès l'ouverture, avant tout clic, pour n'en manquer aucune.
// L'état lu avec les profils sert de départ à celle de l'outil. La vérification de la limite ramène
// aux profils.
export function useCoreSteps(initialTool: ExportToolState | null) {
  // `undefined` : rien reçu depuis l'ouverture.
  const [tool, setTool] = useState<ExportToolState | null>();
  const [check, setCheck] = useState<ExportLimitCheck | null>(null);
  const onCheck = useCallback((next: ExportLimitCheck) => {
    setTool(null);
    setCheck(next);
  }, []);
  const forgetCheck = useCallback(() => setCheck(null), []);

  useCoreEvent(
    listenExportToolState,
    setTool,
    "étapes du téléchargement illisibles",
  );
  useCoreEvent(
    listenExportLimitCheck,
    onCheck,
    "vérification de la limite illisible",
  );

  return {
    tool: tool === undefined ? initialTool : tool,
    check,
    forgetCheck,
  };
}

// Les actions propres à l'annonce de l'outil ; un lien qui ne s'ouvre pas le dit dans la carte.
export function useToolActions() {
  const [sourcesError, setSourcesError] = useState<string | null>(null);

  const download = useCallback(() => {
    startExportToolDownload().catch(logFailure("lancement impossible"));
  }, []);

  const openSources = useCallback(() => {
    setSourcesError(null);
    openExportToolSources().catch((failure) => {
      logFailure("sources non ouvertes")(failure);
      setSourcesError(typeof failure === "string" ? failure : null);
    });
  }, []);

  return { sourcesError, download, openSources };
}

// Envoie la réponse une seule fois ; refusée, elle laisse la fenêtre ouverte avec le message du cœur.
export function useChoiceAnswer() {
  const [isAnswering, setIsAnswering] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const answer = useCallback((choice: ExportChoice | null) => {
    setIsAnswering(true);
    answerExportChoice(choice).catch((failure) => {
      logFailure("réponse impossible")(failure);
      setError(typeof failure === "string" ? failure : UNKNOWN_FAILURE);
      setIsAnswering(false);
    });
  }, []);

  /** Le cœur attend un nouveau choix : la page redevient utilisable. */
  const release = useCallback(() => setIsAnswering(false), []);

  return { isAnswering, error, answer, release };
}

// Vrai seulement quand `isActive` dure : une attente très courte ne fait rien clignoter.
export function useLasting(isActive: boolean, delay: number) {
  const [isLasting, setIsLasting] = useState(false);

  useEffect(() => {
    if (!isActive) return;
    const timer = setTimeout(() => setIsLasting(true), delay);
    return () => {
      clearTimeout(timer);
      setIsLasting(false);
    };
  }, [isActive, delay]);

  return isLasting;
}
