import { FinishGlyph } from "../elements/finish-glyph";

/** Ce que le cœur a répondu au dernier renommage, à montrer sous le champ. */
export type NameFeedback =
  | { kind: "error"; text: string }
  | { kind: "renamed"; fileName: string };

interface NameFeedbackMessageProps {
  feedback: NameFeedback;
  /** Le nom actuel de la vidéo, extension comprise : rappelé quand un refus la laisse comme elle est. */
  fileName: string;
}

const APPEAR =
  "mt-3 text-sm [animation:finish-message_var(--duree-moyenne)_var(--courbe-entree)]";

// Refus en rouge avec « La vidéo garde son nom », ou « Renommée » en vert (maquette : `.retour`).
export function NameFeedbackMessage({
  feedback,
  fileName,
}: NameFeedbackMessageProps) {
  if (feedback.kind === "renamed") {
    return (
      <p className={`${APPEAR} flex items-start gap-2 text-(--succes)`}>
        <FinishGlyph name="check" className="mt-[0.15rem] size-4" />
        <span>Renommée : {feedback.fileName}</span>
      </p>
    );
  }
  return (
    <div className={APPEAR}>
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
