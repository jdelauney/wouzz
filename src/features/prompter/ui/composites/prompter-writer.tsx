// La vue « Écrire » du prompteur : la grande zone de texte, le compteur de caractères et le bouton
// « Lire ». Rien ne se décide ici : le texte arrive prêt, chaque geste remonte par un rappel.
// Le texte est affiché comme du texte (jamais interprété comme du balisage).

import { useId, useLayoutEffect, useRef } from "react";
import type { ClippedText } from "@/features/prompter/domain/text-limit";
import { MAX_TEXT_CHARS } from "@/shared/lib/prompter-api";
import { Button } from "@/shared/ui/button";

const NUMBER_FORMAT = new Intl.NumberFormat("fr-FR");
const INVITATION = "Écrivez ou collez votre texte";
const LIMIT_MESSAGE =
  "Limite atteinte : le texte s'arrête à 20 000 caractères.";

type PrompterWriterProps = {
  text: string;
  /** Nombre de caractères du texte (comptés comme le cœur : un caractère Unicode vaut un). */
  length: number;
  /** Le texte vient d'être arrêté à la limite : le compteur le signale. */
  isAtLimit: boolean;
  /** Problème d'enregistrement à dire à la personne, ou `null`. */
  problem: string | null;
  /** Reçoit la saisie et la position du curseur ; rend le texte retenu (coupé à la limite) et le curseur. */
  onChange: (text: string, caret: number) => ClippedText;
  /** Absent : « Lire » reste inactif (la lecture n'est pas encore disponible). */
  onRead?: () => void;
};

export function PrompterWriter({
  text,
  length,
  isAtLimit,
  problem,
  onChange,
  onRead,
}: PrompterWriterProps) {
  const isEmpty = text.trim() === "";
  const canRead = !isEmpty && onRead !== undefined;
  const counterId = useId();
  const field = useRef<HTMLTextAreaElement>(null);
  // Curseur à remettre après un texte coupé : sans cela, il sauterait à la fin de la zone.
  const caretToRestore = useRef<number | null>(null);
  // Sans liste de dépendances : le texte retenu peut être identique à l'ancien (rien n'a tenu).
  useLayoutEffect(() => {
    if (caretToRestore.current === null) return;
    field.current?.setSelectionRange(
      caretToRestore.current,
      caretToRestore.current,
    );
    caretToRestore.current = null;
  });
  const handleChange = (event: React.ChangeEvent<HTMLTextAreaElement>) => {
    const { value, selectionStart } = event.target;
    const kept = onChange(value, selectionStart);
    if (kept.text !== value) caretToRestore.current = kept.caret;
  };
  return (
    <main className="grid min-h-0 grid-rows-[minmax(0,1fr)_auto] gap-3 p-4">
      <textarea
        ref={field}
        aria-label="Texte du prompteur"
        aria-describedby={counterId}
        placeholder={INVITATION}
        value={text}
        onChange={handleChange}
        spellCheck={false}
        className="min-h-0 resize-none rounded-(--rayon-carte) border border-(--filet) bg-(--surface) p-3 text-base leading-relaxed text-(--texte) outline-none placeholder:text-(--texte-secondaire) focus-visible:border-(--focus)"
      />
      <div className="flex items-center justify-between gap-3">
        <div id={counterId} className="min-w-0 text-xs">
          <p
            className={
              isAtLimit ? "text-(--erreur)" : "text-(--texte-secondaire)"
            }
          >
            {NUMBER_FORMAT.format(length)} /{" "}
            {NUMBER_FORMAT.format(MAX_TEXT_CHARS)}
          </p>
          {isAtLimit && (
            <p role="status" className="text-(--erreur)">
              {LIMIT_MESSAGE}
            </p>
          )}
          {problem && (
            <p role="alert" className="text-(--erreur)">
              {problem}
            </p>
          )}
        </div>
        <Button
          type="button"
          disabled={!canRead}
          title={isEmpty ? INVITATION : undefined}
          onClick={onRead}
          className="h-(--cible) cursor-pointer px-6"
        >
          Lire
        </Button>
      </div>
    </main>
  );
}
