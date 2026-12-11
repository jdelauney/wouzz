// La vue « Écrire » du prompteur : la grande zone de texte, le compteur de caractères et le bouton
// « Lire ». Rien ne se décide ici : le texte arrive prêt, chaque geste remonte par un rappel.
// Le texte est affiché comme du texte (jamais interprété comme du balisage).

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
  onChange: (text: string) => void;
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
  return (
    <main className="grid min-h-0 grid-rows-[minmax(0,1fr)_auto] gap-3 p-4">
      <textarea
        aria-label="Texte du prompteur"
        placeholder={INVITATION}
        value={text}
        onChange={(event) => onChange(event.target.value)}
        spellCheck={false}
        className="min-h-0 resize-none rounded-(--rayon-carte) border border-(--filet) bg-(--surface) p-3 text-base leading-relaxed text-(--texte) outline-none placeholder:text-(--texte-secondaire) focus-visible:border-(--focus)"
      />
      <div className="flex items-center justify-between gap-3">
        <div className="min-w-0 text-xs">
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
