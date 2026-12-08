import {
  type Dispatch,
  type SetStateAction,
  useCallback,
  useEffect,
  useRef,
  useState,
} from "react";
import {
  type CaptionPhrase,
  type CaptionsEditorView,
  fetchCaptionsEditor,
  type PhraseProblem,
  type TextProblemReason,
} from "@/shared/lib/captions-api";
import { checkCaptionText } from "../caption-text-check";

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
  /** Suit le chemin de la vidéo que le cœur rend après « Enregistrer » ou « Revenir au texte d'origine ». */
  followVideoPath: (videoPath: string) => void;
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

type Rejected = Record<number, TextProblemReason>;
type SetRows = Dispatch<SetStateAction<EditorRow[] | null>>;
type SetRejected = Dispatch<SetStateAction<Rejected>>;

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

// Une phrase vidée depuis le dernier enregistrement n'est plus dans le fichier : sa version
// enregistrée est vide, donc sa reprise compte comme une correction. Les autres se retrouvent
// par leur heure de début, qui ne change jamais.
function withSavedTexts(previous: EditorRow[] | null, fresh: EditorRow[]) {
  const saved = new Map(previous?.map((row) => [row.startMs, row.savedText]));
  return fresh.map((row) => ({
    ...row,
    savedText: saved.get(row.startMs) ?? "",
  }));
}

// Les refus du cœur, phrase par phrase, retrouvés par leur position dans la liste courante.
function rejectionsOf(
  rows: EditorRow[] | null,
  problems: PhraseProblem[],
): Rejected {
  const found: Rejected = {};
  for (const { index, reason } of problems) {
    const row = rows?.[index];
    if (row !== undefined) found[row.id] = reason;
  }
  return found;
}

// Remplacer la liste (à l'ouverture, après un enregistrement) ou la reprendre de la transcription.
function useRowReplacement(
  rows: EditorRow[] | null,
  setRows: SetRows,
  setRejected: SetRejected,
) {
  const buildRows = useRowBuilder();
  const replace = useCallback(
    (phrases: CaptionPhrase[]) => {
      setRows(buildRows(phrases));
      setRejected({});
    },
    [buildRows, setRows, setRejected],
  );
  const restore = (phrases: CaptionPhrase[]) => {
    setRows(withSavedTexts(rows, buildRows(phrases)));
    setRejected({});
  };
  return { replace, restore };
}

// Le chemin de la vidéo arrive avec les phrases, à l'ouverture, puis suit ce que le cœur garde
// (une vidéo renommée pendant la correction change de chemin).
function useLoadedVideoPath(replace: (phrases: CaptionPhrase[]) => void) {
  const [videoPath, setVideoPath] = useState<string | null>(null);
  const showView = useCallback(
    (view: CaptionsEditorView) => {
      setVideoPath(view.videoPath);
      replace(view.phrases);
    },
    [replace],
  );
  useLoadedView(showView);
  return { videoPath, setVideoPath };
}

// La saisie d'une phrase oublie le refus de cette phrase, jusqu'à la prochaine vérification.
function useEdit(setRows: SetRows, setRejected: SetRejected) {
  return useCallback(
    (id: number, draft: string) => {
      setRows(
        (current) =>
          current?.map((row) => (row.id === id ? { ...row, draft } : row)) ??
          null,
      );
      setRejected(({ [id]: _forgotten, ...others }) => others);
    },
    [setRows, setRejected],
  );
}

// Un « Remplacer » pose ses textes, un par phrase, et oublie tous les refus.
function useSetDrafts(setRows: SetRows, setRejected: SetRejected) {
  return useCallback(
    (texts: string[]) => {
      setRows(
        (current) =>
          current?.map((row, index) => ({
            ...row,
            draft: texts[index] ?? row.draft,
          })) ?? null,
      );
      setRejected({});
    },
    [setRows, setRejected],
  );
}

export function useEditorRows(): EditorRows {
  const [rows, setRows] = useState<EditorRow[] | null>(null);
  const [rejected, setRejected] = useState<Rejected>({});
  const { replace, restore } = useRowReplacement(rows, setRows, setRejected);
  const { videoPath, setVideoPath } = useLoadedVideoPath(replace);
  const edit = useEdit(setRows, setRejected);
  const setDrafts = useSetDrafts(setRows, setRejected);

  const reject = (problems: PhraseProblem[]) =>
    setRejected(rejectionsOf(rows, problems));
  const problemOf = (row: EditorRow) =>
    checkCaptionText(row.draft) ?? rejected[row.id] ?? null;

  return {
    rows,
    videoPath,
    followVideoPath: setVideoPath,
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
