import { Glyph } from "../elements/glyph";

const KEY_CLASSES =
  "inline-block min-w-6 rounded-(--rayon-controle) border border-b-2 border-(--contour) bg-(--surface-relevee) px-1 text-center font-mono text-[0.8125rem] leading-[1.45] font-medium whitespace-nowrap text-(--texte)";

interface StartReminderProps {
  /** Le raccourci réglé pour « Enregistrer ou arrêter », écrit en clair (lu par le container). */
  recordShortcut: string;
}

// Le rappel exact de la spec, sous un filet : où démarrer un enregistrement, avec le raccourci réglé.
export function StartReminder({ recordShortcut }: StartReminderProps) {
  const keys = recordShortcut.split(" + ");
  return (
    <p className="m-0 mt-2 flex items-start gap-3 border-t border-(--filet) pt-4 text-sm leading-normal">
      <Glyph name="wouzz" className="mt-0.5 size-5 text-(--accent)" />
      <span>
        Démarrez un enregistrement depuis l'icône près de l'horloge, ou avec{" "}
        <span className="whitespace-nowrap">
          {keys.map((key, index) => (
            <span key={key}>
              {index > 0 && " + "}
              <kbd className={KEY_CLASSES}>{key}</kbd>
            </span>
          ))}
        </span>
      </span>
    </p>
  );
}
