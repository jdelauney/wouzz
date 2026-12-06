import { Glyph } from "../elements/glyph";

const KEY_CLASSES =
  "inline-block min-w-6 rounded-(--rayon-controle) border border-b-2 border-(--contour) bg-(--surface-relevee) px-1 text-center font-mono text-[0.8125rem] leading-[1.45] font-medium whitespace-nowrap text-(--texte)";

// Le rappel exact de la spec, sous un filet : où démarrer un enregistrement.
export function StartReminder() {
  return (
    <p className="m-0 mt-2 flex items-start gap-3 border-t border-(--filet) pt-4 text-sm leading-normal">
      <Glyph name="wouzz" className="mt-0.5 size-5 text-(--accent)" />
      <span>
        Démarrez un enregistrement depuis l'icône près de l'horloge, ou avec{" "}
        <span className="whitespace-nowrap">
          <kbd className={KEY_CLASSES}>Ctrl</kbd> +{" "}
          <kbd className={KEY_CLASSES}>Maj</kbd> +{" "}
          <kbd className={KEY_CLASSES}>R</kbd>
        </span>
      </span>
    </p>
  );
}
