// La rubrique « Raccourcis » avec ses données : la liste lue à l'ouverture, la capture d'un raccourci et son
// envoi au cœur. Pendant la capture, le cœur retire les raccourcis de Wouzz ; la page les lui fait reposer à la
// fin de la capture (Échap, perte du focus, changement de rubrique). Le cœur les repose aussi tout seul si la
// fenêtre perd le focus ou se ferme. La page capte `keydown` et n'envoie que les modificateurs et le code de
// touche ; le cœur valide et répond par un message en clair, l'ancien raccourci restant en cas de refus.

import { useEffect, useRef, useState } from "react";
import {
  type ShortcutProblem,
  ShortcutsSection,
} from "@/features/settings/ui/sections/shortcuts-section";
import { readCapture } from "@/features/settings/ui/shortcut-capture";
import {
  assignShortcut,
  beginShortcutCapture,
  endShortcutCapture,
  fetchShortcuts,
  restoreShortcut,
  type ShortcutActionId,
  type ShortcutKeys,
  type ShortcutRow,
} from "@/shared/lib/shortcuts-api";

const READ_FAILED = "Les raccourcis n'ont pas pu être lus.";
const REFUSED = "Le raccourci n'a pas pu être attribué.";

/** Le cœur répond par un message en clair : on le montre tel quel, sinon un texte général. */
function messageOf(error: unknown): string {
  return typeof error === "string" && error.length > 0 ? error : REFUSED;
}

function logFailure(what: string) {
  return (error: unknown) => console.error(`réglages : ${what}`, error);
}

type RowsSetter = (rows: ShortcutRow[]) => void;
type ProblemSetter = (problem: ShortcutProblem | null) => void;

/** Lit la liste à l'ouverture. */
function useShortcutRows() {
  const [rows, setRows] = useState<ShortcutRow[] | null>(null);
  const [readProblem, setReadProblem] = useState<string | null>(null);
  useEffect(() => {
    let isCancelled = false;
    fetchShortcuts()
      .then((fresh) => {
        if (!isCancelled) setRows(fresh);
      })
      .catch((error: unknown) => {
        console.error("réglages : raccourcis illisibles", error);
        if (!isCancelled) setReadProblem(READ_FAILED);
      });
    return () => {
      isCancelled = true;
    };
  }, []);
  return { rows, setRows, readProblem };
}

/** Écoute le clavier tant qu'une capture est en cours ; la phase de capture passe avant la fermeture par Échap. */
function useCaptureKeys(
  isCapturing: boolean,
  onKeys: (keys: ShortcutKeys) => void,
  onStop: () => void,
) {
  useEffect(() => {
    if (!isCapturing) return;
    const onKeyDown = (event: KeyboardEvent) => {
      // Rien de ce qu'on presse ne doit agir ailleurs dans la page (ni fermer les Réglages, ni changer le focus).
      event.preventDefault();
      event.stopPropagation();
      if (event.repeat) return;
      const result = readCapture(event);
      if (result.kind === "cancel") onStop();
      else if (result.kind === "keys") onKeys(result.keys);
    };
    window.addEventListener("keydown", onKeyDown, true);
    window.addEventListener("blur", onStop);
    return () => {
      window.removeEventListener("keydown", onKeyDown, true);
      window.removeEventListener("blur", onStop);
    };
  }, [isCapturing, onKeys, onStop]);
}

/** Attribue le raccourci pressé : rend la liste à jour, ou montre le refus du cœur (l'ancien reste). */
function attributeShortcut(
  action: ShortcutActionId,
  keys: ShortcutKeys,
  setRows: RowsSetter,
  setProblem: ProblemSetter,
) {
  assignShortcut(action, keys)
    .then((fresh) => {
      setProblem(null);
      setRows(fresh);
    })
    .catch((error: unknown) => {
      console.error("réglages : raccourci refusé", error);
      setProblem({ action, message: messageOf(error) });
    });
}

/** « Rétablir » : ramène le raccourci d'origine, ou montre le refus du cœur (le raccourci actuel reste). */
function restoreDefault(
  action: ShortcutActionId,
  setRows: RowsSetter,
  setProblem: ProblemSetter,
) {
  setProblem(null);
  restoreShortcut(action)
    .then(setRows)
    .catch((error: unknown) => {
      console.error("réglages : raccourci non rétabli", error);
      setProblem({ action, message: messageOf(error) });
    });
}

/** Capture d'un raccourci : début, fin (Échap, perte du focus, changement de rubrique) et attribution. Le cœur repose les raccourcis après chaque attribution. */
function useShortcutCapture(setRows: RowsSetter, setProblem: ProblemSetter) {
  const [capturing, setCapturing] = useState<ShortcutActionId | null>(null);
  const current = useRef<ShortcutActionId | null>(null);
  current.current = capturing;
  const stop = () => {
    if (current.current === null) return;
    current.current = null;
    setCapturing(null);
    endShortcutCapture().catch(logFailure("reprise des raccourcis impossible"));
  };
  const start = (action: ShortcutActionId) => {
    setProblem(null);
    beginShortcutCapture()
      .then(() => setCapturing(action))
      .catch((error: unknown) =>
        setProblem({ action, message: messageOf(error) }),
      );
  };
  const assign = (keys: ShortcutKeys) => {
    const action = current.current;
    if (action === null) return;
    current.current = null;
    setCapturing(null);
    attributeShortcut(action, keys, setRows, setProblem);
  };
  // biome-ignore lint/correctness/useExhaustiveDependencies: nettoyage de fin de vie seulement.
  useEffect(() => stop, []);
  useCaptureKeys(capturing !== null, assign, stop);
  return { capturing, start };
}

export function ShortcutsPane() {
  const { rows, setRows, readProblem } = useShortcutRows();
  const [problem, setProblem] = useState<ShortcutProblem | null>(null);
  const capture = useShortcutCapture(setRows, setProblem);
  if (rows === null) {
    return readProblem === null ? null : (
      <p role="alert" className="text-sm text-(--erreur)">
        {readProblem}
      </p>
    );
  }
  return (
    <ShortcutsSection
      rows={rows}
      capturing={capture.capturing}
      problem={problem}
      onStart={capture.start}
      onRestore={(action) => restoreDefault(action, setRows, setProblem)}
    />
  );
}
