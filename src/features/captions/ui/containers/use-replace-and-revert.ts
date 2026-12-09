import { useState } from "react";
import {
  type ReplaceCaptionsOutcome,
  type ReplaceReason,
  type RevertCaptionsOutcome,
  replaceInCaptions,
  revertCaptionsToOrigin,
} from "@/shared/lib/captions-api";
import { MAX_LINE_CHARS } from "../caption-text-check";
import type { EditorRows } from "./use-editor-rows";

const REPLACE_FAILED =
  "Le remplacement a échoué. Vos textes sont gardés ici : réessayez.";
const REVERT_FAILED =
  "Le retour au texte d'origine a échoué. Vos corrections sont gardées ici : réessayez.";
const ORIGIN_UNREADABLE =
  "La transcription de départ n'a pas pu être lue. Vos corrections sont gardées ici.";
const REVERTED =
  "Texte d'origine repris dans l'éditeur. « Enregistrer » l'écrit dans le fichier.";
const UNSAVED_SUFFIX = "Corrections non enregistrées.";

const REPLACE_REJECTIONS: Record<ReplaceReason, string> = {
  "empty-search": "Saisissez le texte à chercher.",
  "same-text": "Les deux textes sont identiques : rien à remplacer.",
  "control-character":
    "Ce texte contient un caractère que les sous-titres ne peuvent pas afficher.",
  "too-long":
    "Le texte cherché ou le remplacement est trop long (84 caractères au plus).",
};

/** Ce que le pied de la fenêtre dit après un « Remplacer » ou un retour à l'origine. */
export interface ReplaceNotice {
  kind: "info" | "error";
  text: string;
}

/** « Remplacer » partout et « Revenir au texte d'origine » : ce que la page en sait. */
export interface ReplaceAndRevert {
  isReplacing: boolean;
  /** La boîte de confirmation du retour à l'origine est ouverte. */
  isAskingRevert: boolean;
  replaceAll: (search: string, replacement: string) => void;
  askRevert: () => void;
  confirmRevert: () => void;
  cancelRevert: () => void;
}

type Say = (notice: ReplaceNotice) => void;

function correctedSentence(replaced: number): string {
  if (replaced === 0) return "Aucune phrase corrigée.";
  return replaced === 1
    ? "1 phrase corrigée."
    : `${replaced} phrases corrigées.`;
}

function skippedSentence(times: string[]): string {
  const subject =
    times.length === 1
      ? "1 phrase laissée telle quelle"
      : `${times.length} phrases laissées telles quelles`;
  return `${subject} (${times.join(", ")}) : le texte dépasserait deux lignes de ${MAX_LINE_CHARS} caractères.`;
}

/** Le résumé d'un « Remplacer » : combien de phrases corrigées, lesquelles sont laissées et pourquoi. */
export function replacedSummary(
  replaced: number,
  skippedTimes: string[],
): string {
  const parts = [correctedSentence(replaced)];
  if (skippedTimes.length > 0) parts.push(skippedSentence(skippedTimes));
  if (replaced > 0) parts.push(UNSAVED_SUFFIX);
  return parts.join(" ");
}

function noticeOfReplace(
  outcome: ReplaceCaptionsOutcome,
  search: string,
  times: string[],
): ReplaceNotice {
  if (outcome.status === "nothing-found") {
    return { kind: "info", text: `Aucune phrase ne contient « ${search} ».` };
  }
  if (outcome.status === "rejected") {
    return { kind: "error", text: REPLACE_REJECTIONS[outcome.reason] };
  }
  const skippedTimes = outcome.skipped.map((index) => times[index] ?? "");
  return {
    kind: "info",
    text: replacedSummary(outcome.replaced, skippedTimes),
  };
}

function noticeOfRevert(outcome: RevertCaptionsOutcome): ReplaceNotice {
  return outcome.status === "reverted"
    ? { kind: "info", text: REVERTED }
    : { kind: "error", text: ORIGIN_UNREADABLE };
}

// Un échec du cœur : son message s'il est lisible, sinon le message de repli ; le détail va dans la console.
function failureNotice(
  what: string,
  error: unknown,
  fallback: string,
): ReplaceNotice {
  console.error(`éditeur des sous-titres : ${what}`, error);
  return { kind: "error", text: typeof error === "string" ? error : fallback };
}

// « Remplacer » partout : le cœur applique, la page montre les textes comme des corrections en attente.
function useReplace(editor: EditorRows, say: Say) {
  const [isReplacing, setIsReplacing] = useState(false);
  const { rows, setDrafts } = editor;

  const replaceAll = (search: string, replacement: string) => {
    if (rows === null || isReplacing) return;
    setIsReplacing(true);
    replaceInCaptions(
      rows.map((row) => row.draft),
      search,
      replacement,
    )
      .then((outcome) => {
        if (outcome.status === "replaced") setDrafts(outcome.texts);
        say(
          noticeOfReplace(
            outcome,
            search,
            rows.map((row) => row.time),
          ),
        );
      })
      .catch((error) =>
        say(failureNotice("remplacement impossible", error, REPLACE_FAILED)),
      )
      .finally(() => setIsReplacing(false));
  };

  return { isReplacing, replaceAll };
}

// « Revenir au texte d'origine » : la boîte de confirmation, puis le cœur reprend la transcription.
function useRevert(editor: EditorRows, say: Say) {
  const [isAskingRevert, setIsAskingRevert] = useState(false);
  const { restore, followVideoPath } = editor;

  const confirmRevert = () => {
    setIsAskingRevert(false);
    revertCaptionsToOrigin()
      .then((outcome) => {
        if (outcome.status === "reverted") {
          restore(outcome.phrases);
          followVideoPath(outcome.videoPath);
        }
        say(noticeOfRevert(outcome));
      })
      .catch((error) =>
        say(failureNotice("retour impossible", error, REVERT_FAILED)),
      );
  };

  return {
    isAskingRevert,
    askRevert: () => setIsAskingRevert(true),
    confirmRevert,
    cancelRevert: () => setIsAskingRevert(false),
  };
}

/**
 * Le cœur applique les deux actions (il fait foi) ; la page affiche le résultat comme une correction
 * en attente d'enregistrement. `say` écrit dans le pied de la fenêtre.
 */
export function useReplaceAndRevert(
  editor: EditorRows,
  say: Say,
): ReplaceAndRevert {
  const replacing = useReplace(editor, say);
  const reverting = useRevert(editor, say);
  return { ...replacing, ...reverting };
}
