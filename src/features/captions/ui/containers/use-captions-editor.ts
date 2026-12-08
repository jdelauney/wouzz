import { useCallback, useEffect, useRef, useState } from "react";
import {
  closeCaptionsEditor,
  listenCloseRequested,
  type SaveCaptionsOutcome,
  saveCaptions,
} from "@/shared/lib/captions-api";
import { phraseFieldId } from "../composites/phrase-row";
import type { EditorFooterMessage } from "../sections/captions-editor-card";
import { type EditorRows, useEditorRows } from "./use-editor-rows";
import {
  type ReplaceAndRevert,
  type ReplaceNotice,
  useReplaceAndRevert,
} from "./use-replace-and-revert";

const SAVING = "Enregistrement…";
const SAVED = "Corrections enregistrées.";
const UNSAVED = "Corrections non enregistrées.";
const NOTHING_TO_SAVE = "Aucune correction à enregistrer.";
const TEXTS_REFUSED =
  "Un ou plusieurs textes dépassent deux lignes de 42 caractères : corrigez-les, puis enregistrez.";
const WRITE_FAILED =
  "Le fichier de sous-titres n'a pas pu être enregistré. S'il est ouvert dans un autre logiciel, fermez-le, puis réessayez. Vos corrections sont gardées ici.";
const SAVE_FAILED =
  "L'enregistrement a échoué. Vos corrections sont gardées ici : réessayez.";

type SaveStatus =
  | { kind: "idle" }
  | { kind: "saving" }
  | { kind: "saved" }
  | { kind: "info"; message: string }
  | { kind: "error"; message: string };

/** Ce que l'éditeur sait faire : corriger, enregistrer, fermer (en prévenant des corrections perdues). */
export interface CaptionsEditor extends EditorRows, ReplaceAndRevert {
  isSaving: boolean;
  /** La boîte « Vos corrections ne sont pas enregistrées » est ouverte. */
  isAskingToClose: boolean;
  /** Le pied de la fenêtre : l'état des corrections, ou ce qui a échoué. */
  message: EditorFooterMessage | null;
  save: () => Promise<boolean>;
  /** « Fermer », Échap, la croix : ferme tout de suite, ou demande quoi faire des corrections. */
  requestClose: () => void;
  saveAndClose: () => void;
  discardAndClose: () => void;
  keepEditing: () => void;
}

function closeWindow() {
  closeCaptionsEditor().catch((error) => {
    console.error("éditeur des sous-titres : fermeture impossible", error);
  });
}

// Alt + F4 : la fenêtre ne se ferme pas seule, le cœur nous prévient et la page décide.
function useCloseRequested(onRequested: () => void) {
  const latest = useRef(onRequested);
  latest.current = onRequested;
  useEffect(() => {
    let isStopped = false;
    let stopListening: (() => void) | undefined;
    listenCloseRequested(() => latest.current())
      .then((unlisten) => {
        if (isStopped) unlisten();
        else stopListening = unlisten;
      })
      .catch((error) => {
        console.error("éditeur des sous-titres : écoute impossible", error);
      });
    return () => {
      isStopped = true;
      stopListening?.();
    };
  }, []);
}

function focusFirstProblem(editor: EditorRows) {
  const first = editor.rows?.find((row) => editor.problemOf(row) !== null);
  if (first !== undefined) {
    document.getElementById(phraseFieldId(first.id))?.focus();
  }
}

export function useCaptionsEditor(): CaptionsEditor {
  const editorRows = useEditorRows();
  const { rows, isDirty, hasProblem, replace, reject } = editorRows;
  const [status, setStatus] = useState<SaveStatus>({ kind: "idle" });
  const [isAskingToClose, setIsAskingToClose] = useState(false);

  const applyOutcome = (outcome: SaveCaptionsOutcome): boolean => {
    if (outcome.status === "saved") {
      replace(outcome.phrases);
      setStatus({ kind: "saved" });
      return true;
    }
    if (outcome.status === "invalid") reject(outcome.problems);
    const message = outcome.status === "invalid" ? TEXTS_REFUSED : WRITE_FAILED;
    setStatus({ kind: "error", message });
    return false;
  };

  const save = async (): Promise<boolean> => {
    if (rows === null) return false;
    if (hasProblem) {
      setStatus({ kind: "error", message: TEXTS_REFUSED });
      focusFirstProblem(editorRows);
      return false;
    }
    setStatus({ kind: "saving" });
    try {
      return applyOutcome(await saveCaptions(rows.map((row) => row.draft)));
    } catch (error) {
      const message = typeof error === "string" ? error : SAVE_FAILED;
      setStatus({ kind: "error", message });
      return false;
    }
  };

  const say = (notice: ReplaceNotice) =>
    setStatus({ kind: notice.kind, message: notice.text });
  const replaceAndRevert = useReplaceAndRevert(editorRows, say);

  const edit = (id: number, text: string) => {
    editorRows.edit(id, text);
    setStatus({ kind: "idle" });
  };

  const requestClose = useCallback(() => {
    if (isDirty) setIsAskingToClose(true);
    else closeWindow();
  }, [isDirty]);
  useCloseRequested(requestClose);

  const saveAndClose = async () => {
    const isSaved = await save();
    // Un échec laisse la boîte : le créateur voit le message et ses corrections, dans l'éditeur.
    if (isSaved) closeWindow();
    else setIsAskingToClose(false);
  };

  return {
    ...editorRows,
    ...replaceAndRevert,
    edit,
    isSaving: status.kind === "saving",
    isAskingToClose,
    message: footerMessage(status, isDirty),
    save,
    requestClose,
    saveAndClose: () => void saveAndClose(),
    discardAndClose: closeWindow,
    keepEditing: () => setIsAskingToClose(false),
  };
}

function footerMessage(
  status: SaveStatus,
  isDirty: boolean,
): EditorFooterMessage | null {
  if (status.kind === "error") return { kind: "error", text: status.message };
  if (status.kind === "info") return { kind: "info", text: status.message };
  if (status.kind === "saving") return { kind: "info", text: SAVING };
  if (isDirty) return { kind: "info", text: UNSAVED };
  return {
    kind: "info",
    text: status.kind === "saved" ? SAVED : NOTHING_TO_SAVE,
  };
}
