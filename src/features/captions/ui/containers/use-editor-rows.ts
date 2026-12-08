import { useCallback, useEffect, useRef, useState } from "react";
import {
  type CaptionPhrase,
  type CaptionsEditorView,
  fetchCaptionsEditor,
  type PhraseProblem,
  type TextProblemReason,
} from "@/shared/lib/captions-api";
import { checkCaptionText } from "../composites/caption-text-check";

/** Une phrase en cours de correction : le texte enregistré, et celui que le créateur est en train de saisir. */
export interface EditorRow {
  id: number;
  startMs: number;
  time: string;
  savedText: string;
  draft: string;
}

/** Les phrases en cours de correction et leurs textes refusés. */
export interface EditorRows {
  /** `null` tant que le cœur n'a pas répondu. */
  rows: EditorRow[] | null;
  /** Le chemin de la vidéo donné par le cœur ; `null` tant qu'il n'a pas répondu. */
  videoPath: string | null;
  /** Des corrections sont en attente d'enregistrement. */
  isDirty: boolean;
  /** Pourquoi le texte de cette phrase ne convient pas (règle de la page, ou refus du cœur), ou `null`. */
  problemOf: (row: EditorRow) => TextProblemReason | null;
  /** Une phrase au moins a un texte qui ne convient pas. */
  hasProblem: boolean;
  edit: (id: number, text: string) => void;
  /** Pose les textes d'un « Remplacer » : un par phrase, dans l'ordre. */
  setDrafts: (texts: string[]) => void;
  /** Met les phrases de la transcription de départ dans l'éditeur ; les différences avec le fichier restent à enregistrer. */
  restore: (phrases: CaptionPhrase[]) => void;
  /** Remplace la liste par ce que le cœur a écrit (les phrases vidées ont disparu). */
  replace: (phrases: CaptionPhrase[]) => void;
  /** Garde les refus du cœur, phrase par phrase, jusqu'à la prochaine saisie. */
  reject: (problems: PhraseProblem[]) => void;
}

// Chaque phrase reçoit un numéro à elle : sa position change quand des phrases sont retirées.
function useRowBuilder() {
  const counter = useRef(0);
  return useCallback(
    (phrases: CaptionPhrase[]): EditorRow[] =>
      phrases.map((phrase) => ({
        id: counter.current++,
        startMs: phrase.startMs,
        time: phrase.time,
        savedText: phrase.text,
        draft: phrase.text,
      })),
    [],
  );
}

// Lit les phrases auprès du cœur une fois, à l'ouverture.
function useLoadedView(onLoaded: (view: CaptionsEditorView) => void) {
  useEffect(() => {
    let isCancelled = false;
    fetchCaptionsEditor()
      .then((view) => {
        if (!isCancelled && view !== null) onLoaded(view);
      })
      .catch((error) => {
        console.error("éditeur des sous-titres : phrases introuvables", error);
      });
    return () => {
      isCancelled = true;
    };
  }, [onLoaded]);
}

export function useEditorRows(): EditorRows {
  const [rows, setRows] = useState<EditorRow[] | null>(null);
  const [rejected, setRejected] = useState<Record<number, TextProblemReason>>(
    {},
  );
  const buildRows = useRowBuilder();

  const replace = useCallback(
    (phrases: CaptionPhrase[]) => {
      setRows(buildRows(phrases));
      setRejected({});
    },
    [buildRows],
  );
  const [videoPath, setVideoPath] = useState<string | null>(null);
  const showView = useCallback(
    (view: CaptionsEditorView) => {
      setVideoPath(view.videoPath);
      replace(view.phrases);
    },
    [replace],
  );
  useLoadedView(showView);

  const edit = useCallback((id: number, draft: string) => {
    setRows(
      (current) =>
        current?.map((row) => (row.id === id ? { ...row, draft } : row)) ??
        null,
    );
    setRejected(({ [id]: _forgotten, ...others }) => others);
  }, []);

  const setDrafts = useCallback((texts: string[]) => {
    setRows(
      (current) =>
        current?.map((row, index) => ({
          ...row,
          draft: texts[index] ?? row.draft,
        })) ?? null,
    );
    setRejected({});
  }, []);

  // Une phrase vidée depuis le dernier enregistrement n'est plus dans le fichier : sa version
  // enregistrée est vide, donc sa reprise compte comme une correction. Les autres se retrouvent
  // par leur heure de début, qui ne change jamais.
  const restore = (phrases: CaptionPhrase[]) => {
    const saved = new Map(rows?.map((row) => [row.startMs, row.savedText]));
    setRows(
      buildRows(phrases).map((row) => ({
        ...row,
        savedText: saved.get(row.startMs) ?? "",
      })),
    );
    setRejected({});
  };

  const reject = (problems: PhraseProblem[]) => {
    const found: Record<number, TextProblemReason> = {};
    for (const { index, reason } of problems) {
      const row = rows?.[index];
      if (row !== undefined) found[row.id] = reason;
    }
    setRejected(found);
  };

  const problemOf = (row: EditorRow) =>
    checkCaptionText(row.draft) ?? rejected[row.id] ?? null;

  return {
    rows,
    videoPath,
    isDirty: rows?.some((row) => row.draft !== row.savedText) ?? false,
    problemOf,
    hasProblem: rows?.some((row) => problemOf(row) !== null) ?? false,
    edit,
    setDrafts,
    restore,
    replace,
    reject,
  };
}
