import type { RefObject } from "react";
import { FinishButton } from "../elements/finish-button";
import { type NameFeedback, NameFeedbackMessage } from "./name-feedback";
import { useRenameDraft } from "./use-rename-draft";

interface RenameFieldProps {
  /** Le nom actuel de la vidéo, sans extension. */
  name: string;
  /** Le nom actuel, extension comprise : rappelé quand un refus laisse la vidéo comme elle est. */
  fileName: string;
  /** Champ et bouton inactifs : vidéo en finalisation ou introuvable. */
  isDisabled: boolean;
  /** Un renommage est en cours : « Renommer » attend pour ne partir qu'une fois. */
  isRenaming: boolean;
  feedback: NameFeedback | null;
  inputRef: RefObject<HTMLInputElement | null>;
  /** Demande le renommage ; `true` s'il a réussi. Sans effet si le nom n'a pas changé. */
  onRename: (name: string) => Promise<boolean>;
}

const INPUT_CLASS =
  "min-h-12 min-w-0 rounded-(--rayon-controle) border border-(--contour) bg-(--fond) px-3 text-[1.125rem] leading-[1.2] font-medium text-(--texte) transition-[border-color] duration-(--duree-rapide) ease-(--courbe-entree) selection:bg-(--accent-doux) selection:text-(--texte) hover:enabled:border-(--texte-secondaire) focus-visible:border-(--focus) focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-(--focus) aria-invalid:border-(--erreur) disabled:border-(--desactive-fond) disabled:bg-(--desactive-fond) disabled:text-(--desactive-texte)";

// Le champ de la maquette « Nommer d'abord » : libellé, champ, « .mp4 » gardé à droite, « Renommer »,
// aide, puis le retour du cœur sous le champ.
export function RenameField({
  name,
  fileName,
  isDisabled,
  isRenaming,
  feedback,
  inputRef,
  onRename,
}: RenameFieldProps) {
  const { draft, submit, onBlur, change } = useRenameDraft({
    name,
    isDisabled,
    inputRef,
    onRename,
  });

  return (
    <form onSubmit={submit} noValidate>
      <label htmlFor="video-name" className="mb-2 block font-semibold">
        Nom de la vidéo
      </label>
      <div className="grid grid-cols-[minmax(0,1fr)_auto_auto] items-center gap-2 @max-[25rem]:grid-cols-[minmax(0,1fr)_auto]">
        <input
          id="video-name"
          ref={inputRef}
          type="text"
          value={draft}
          disabled={isDisabled}
          spellCheck={false}
          autoComplete="off"
          aria-describedby="video-name-help video-name-feedback"
          aria-invalid={feedback?.kind === "error"}
          onChange={(event) => change(event.target.value)}
          onBlur={onBlur}
          className={INPUT_CLASS}
        />
        <span className="font-mono text-[1.125rem] leading-none font-medium text-(--texte-secondaire)">
          .mp4
        </span>
        <FinishButton
          type="submit"
          variant="secondary"
          disabled={isDisabled || isRenaming}
          className="min-h-12 @max-[25rem]:col-span-full"
        >
          Renommer
        </FinishButton>
      </div>
      <RenameHelp />
      <div id="video-name-feedback" aria-live="polite">
        {feedback !== null && (
          <NameFeedbackMessage feedback={feedback} fileName={fileName} />
        )}
      </div>
    </form>
  );
}

function RenameHelp() {
  return (
    <p id="video-name-help" className="mt-2 text-sm text-(--texte-secondaire)">
      Tapez le nouveau nom, puis{" "}
      <kbd className="rounded-(--rayon-controle) border border-(--contour) bg-(--surface-relevee) px-1 font-mono text-[0.8125rem] leading-snug text-(--texte)">
        Entrée
      </kbd>
      . L'extension reste .mp4.
    </p>
  );
}
