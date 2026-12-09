import { type FormEvent, useRef, useState } from "react";
import { Button } from "@/shared/ui/button";
import "@/features/recording/ui/recording.css";

interface ReplaceBarProps {
  /** Un « Remplacer » est en cours : le bouton attend pour ne partir qu'une fois. */
  isReplacing: boolean;
  /** Un enregistrement est en cours : « Remplacer partout » attend qu'il finisse. */
  isSaving: boolean;
  /** Demande le remplacement (le cœur fait foi) ; le texte cherché peut être vide, le cœur le dit. */
  onReplace: (search: string, replacement: string) => void;
}

const FIELD_CLASS =
  "h-(--cible) min-w-0 rounded-(--rayon-controle) border border-(--contour) bg-(--fond) px-3 text-base text-(--texte) transition-[border-color] duration-(--duree-rapide) ease-(--courbe-entree) selection:bg-(--accent-doux) selection:text-(--texte) hover:border-(--texte-secondaire) focus-visible:border-(--focus)";

const LABEL_CLASS = "mb-1 block text-sm text-(--texte-secondaire)";

// La barre « Remplacer » : le texte cherché, son remplaçant (vide pour le retirer), puis le bouton.
// Le texte cherché vide ramène le focus sur son champ ; le message vient du cœur, comme tout refus.
export function ReplaceBar({
  isReplacing,
  isSaving,
  onReplace,
}: ReplaceBarProps) {
  const [search, setSearch] = useState("");
  const [replacement, setReplacement] = useState("");
  const searchRef = useRef<HTMLInputElement>(null);

  const submit = (event: FormEvent) => {
    event.preventDefault();
    if (search === "") searchRef.current?.focus();
    onReplace(search, replacement);
  };

  return (
    <form
      aria-label="Remplacer dans toutes les phrases"
      onSubmit={submit}
      className="grid shrink-0 grid-cols-[minmax(0,1fr)_minmax(0,1fr)_auto] items-end gap-3 border-t border-(--filet) px-5 py-3"
    >
      <div>
        <label htmlFor="replace-search" className={LABEL_CLASS}>
          Chercher
        </label>
        <input
          id="replace-search"
          ref={searchRef}
          type="text"
          value={search}
          spellCheck={false}
          autoComplete="off"
          maxLength={84}
          onChange={(event) => setSearch(event.target.value)}
          className={`${FIELD_CLASS} w-full`}
        />
      </div>
      <div>
        <label htmlFor="replace-with" className={LABEL_CLASS}>
          Remplacer par
        </label>
        <input
          id="replace-with"
          type="text"
          value={replacement}
          spellCheck={false}
          autoComplete="off"
          maxLength={84}
          onChange={(event) => setReplacement(event.target.value)}
          className={`${FIELD_CLASS} w-full`}
        />
      </div>
      <Button
        type="submit"
        variant="outline"
        disabled={isReplacing || isSaving}
        className="h-(--cible) cursor-pointer px-4 text-sm"
      >
        Remplacer partout
      </Button>
    </form>
  );
}
