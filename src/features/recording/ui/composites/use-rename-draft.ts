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

// Le texte tapé, et le dernier nom refusé : la perte du focus ne le renvoie pas en boucle au cœur.
function useDraftState(name: string) {
  const [draft, setDraft] = useState(name);
  const [refusedDraft, setRefusedDraft] = useState<string | null>(null);
  const change = (text: string) => {
    setDraft(text);
    setRefusedDraft(null);
  };
  return { draft, refusedDraft, change, refuse: setRefusedDraft };
}

// Quitter le champ pour « Renommer » (dans le même formulaire) ne compte pas comme une sortie.
function leavesForm(event: FocusEvent<HTMLInputElement>): boolean {
  const next = event.relatedTarget;
  return !(next instanceof Node && event.currentTarget.form?.contains(next));
}

// Le texte en cours de saisie dans le champ du nom, et ce qui le valide : Entrée, « Renommer » ou la
// perte du focus. Le texte tapé reste dans le champ après un refus, pour le corriger.
export function useRenameDraft({
  name,
  isDisabled,
  inputRef,
  onRename,
}: RenameDraftOptions) {
  const { draft, refusedDraft, change, refuse } = useDraftState(name);

  const rename = async (isDeliberate: boolean) => {
    if (await onRename(draft)) return;
    refuse(draft);
    // Après Entrée ou « Renommer », le focus revient au champ pour corriger.
    if (isDeliberate) inputRef.current?.focus();
  };

  const submit = (event: FormEvent) => {
    event.preventDefault();
    void rename(true);
  };

  // Quitter le champ pour autre chose que « Renommer » valide aussi, si le nom a changé.
  const onBlur = (event: FocusEvent<HTMLInputElement>) => {
    if (isDisabled || draft === refusedDraft || !leavesForm(event)) return;
    void rename(false);
  };

  return { draft, submit, onBlur, change };
}
