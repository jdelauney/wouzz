import {
  type FocusEvent,
  type FormEvent,
  type RefObject,
  useState,
} from "react";

interface RenameDraftOptions {
  /** Le nom actuel de la vidéo, sans extension. */
  name: string;
  isDisabled: boolean;
  inputRef: RefObject<HTMLInputElement | null>;
  /** Demande le renommage ; `true` s'il a réussi. */
  onRename: (name: string) => Promise<boolean>;
}

// Le texte en cours de saisie dans le champ du nom, et ce qui le valide : Entrée, « Renommer » ou la
// perte du focus. Le texte tapé reste dans le champ après un refus, pour le corriger.
export function useRenameDraft({
  name,
  isDisabled,
  inputRef,
  onRename,
}: RenameDraftOptions) {
  const [draft, setDraft] = useState(name);
  // Le dernier nom refusé : la perte du focus ne le renvoie pas en boucle au cœur.
  const [refusedDraft, setRefusedDraft] = useState<string | null>(null);

  const rename = async (isDeliberate: boolean) => {
    if (await onRename(draft)) return;
    setRefusedDraft(draft);
    // Après Entrée ou « Renommer », le focus revient au champ pour corriger.
    if (isDeliberate) inputRef.current?.focus();
  };

  const submit = (event: FormEvent) => {
    event.preventDefault();
    void rename(true);
  };

  // Quitter le champ pour autre chose que « Renommer » valide aussi, si le nom a changé.
  const onBlur = (event: FocusEvent<HTMLInputElement>) => {
    const next = event.relatedTarget;
    if (next instanceof Node && event.currentTarget.form?.contains(next))
      return;
    if (isDisabled || draft === refusedDraft) return;
    void rename(false);
  };

  const change = (text: string) => {
    setDraft(text);
    setRefusedDraft(null);
  };

  return { draft, submit, onBlur, change };
}
