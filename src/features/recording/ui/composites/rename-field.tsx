import {
  type FocusEvent,
  type FormEvent,
  type RefObject,
  useState,
} from "react";
import { FinishButton } from "../elements/finish-button";
import { FinishGlyph } from "../elements/finish-glyph";

/** Ce que le cœur a répondu au dernier renommage, à montrer sous le champ. */
export type NameFeedback =
  | { kind: "error"; text: string }
  | { kind: "renamed"; fileName: string };

interface RenameFieldProps {
  /** Le nom actuel de la vidéo, sans extension. */
  name: string;
  /** Le nom actuel, extension comprise : rappelé quand un refus laisse la vidéo comme elle est. */
  fileName: string;
  /** Champ et bouton inactifs : vidéo en finalisation ou introuvable. */
  isDisabled: boolean;
  /** Un renommage est en cours : « Renommer » attend pour ne partir qu'une fois. */
  isBusy: boolean;
  feedback: NameFeedback | null;
  inputRef: RefObject<HTMLInputElement | null>;
  /** Demande le renommage ; `true` s'il a réussi. Sans effet si le nom n'a pas changé. */
  onRename: (name: string) => Promise<boolean>;
}

// Le champ de la maquette « Nommer d'abord » : libellé, champ, « .mp4 » gardé à droite, « Renommer »,
// aide, puis le retour du cœur sous le champ. Entrée, « Renommer » ou la perte du focus renomment.
// Le texte tapé reste dans le champ après un refus, pour le corriger.
export function RenameField({
  name,
  fileName,
  isDisabled,
  isBusy,
  feedback,
  inputRef,
  onRename,
}: RenameFieldProps) {
  const [draft, setDraft] = useState(name);
  // Le dernier nom refusé : la perte du focus ne le renvoie pas en boucle au cœur.
  const [refusedDraft, setRefusedDraft] = useState<string | null>(null);
  const isInvalid = feedback?.kind === "error";

  const submit = (event: FormEvent) => {
    event.preventDefault();
    void rename(true);
  };

  const rename = async (isDeliberate: boolean) => {
    const isRenamed = await onRename(draft);
    if (isRenamed) return;
    setRefusedDraft(draft);
    // Après Entrée ou « Renommer », le focus revient au champ pour corriger.
    if (isDeliberate) inputRef.current?.focus();
  };

  // Quitter le champ pour autre chose que « Renommer » valide aussi, si le nom a changé.
  const onBlur = (event: FocusEvent<HTMLInputElement>) => {
    const next = event.relatedTarget;
    if (next instanceof Node && event.currentTarget.form?.contains(next))
      return;
    if (isDisabled || draft === refusedDraft) return;
    void rename(false);
  };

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
          aria-invalid={isInvalid}
          onChange={(event) => {
            setDraft(event.target.value);
            setRefusedDraft(null);
          }}
          onBlur={onBlur}
          className="min-h-12 min-w-0 rounded-(--rayon-controle) border border-(--contour) bg-(--fond) px-3 text-[1.125rem] leading-[1.2] font-medium text-(--texte) transition-[border-color] duration-(--duree-rapide) ease-(--courbe-entree) selection:bg-(--accent-doux) selection:text-(--texte) hover:enabled:border-(--texte-secondaire) focus-visible:border-(--focus) focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-(--focus) aria-invalid:border-(--erreur) disabled:border-(--desactive-fond) disabled:bg-(--desactive-fond) disabled:text-(--desactive-texte)"
        />
        <span className="font-mono text-[1.125rem] leading-none font-medium text-(--texte-secondaire)">
          .mp4
        </span>
        <FinishButton
          type="submit"
          variant="secondary"
          disabled={isDisabled || isBusy}
          className="min-h-12 @max-[25rem]:col-span-full"
        >
          Renommer
        </FinishButton>
      </div>
      <p
        id="video-name-help"
        className="mt-2 text-sm text-(--texte-secondaire)"
      >
        Tapez le nouveau nom, puis{" "}
        <kbd className="rounded-(--rayon-controle) border border-(--contour) bg-(--surface-relevee) px-1 font-mono text-[0.8125rem] leading-snug text-(--texte)">
          Entrée
        </kbd>
        . L'extension reste .mp4.
      </p>
      <div id="video-name-feedback" aria-live="polite">
        {feedback !== null && (
          <NameFeedbackMessage feedback={feedback} fileName={fileName} />
        )}
      </div>
    </form>
  );
}

interface NameFeedbackMessageProps {
  feedback: NameFeedback;
  fileName: string;
}

// Refus en rouge avec « La vidéo garde son nom », ou « Renommée » en vert (maquette : `.retour`).
function NameFeedbackMessage({ feedback, fileName }: NameFeedbackMessageProps) {
  const appear =
    "mt-3 text-sm [animation:finish-message_var(--duree-moyenne)_var(--courbe-entree)]";
  if (feedback.kind === "renamed") {
    return (
      <p className={`${appear} flex items-start gap-2 text-(--succes)`}>
        <FinishGlyph name="check" className="mt-[0.15rem] size-4" />
        <span>Renommée : {feedback.fileName}</span>
      </p>
    );
  }
  return (
    <div className={appear}>
      <p className="flex items-start gap-2 font-medium text-(--erreur)">
        <FinishGlyph name="alert" className="mt-[0.15rem] size-4" />
        <span>{feedback.text}</span>
      </p>
      <p className="mt-1 ml-6 text-(--texte-secondaire)">
        La vidéo garde son nom :{" "}
        <span className="font-mono text-(--texte)">{fileName}</span>
      </p>
    </div>
  );
}
