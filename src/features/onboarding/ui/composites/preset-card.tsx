import { Glyph, type GlyphName } from "../elements/glyph";

interface PresetLine {
  icon: GlyphName;
  name: string;
  detail: string;
  /** Le détail est une valeur technique (format de la vidéo) : chasse fixe. */
  isTechnical?: boolean;
}

// Ce que « Tutoriel » active, ligne par ligne : le nom à gauche, le détail à droite.
const TUTORIAL_LINES: PresetLine[] = [
  { icon: "ring", name: "Anneau", detail: "autour du curseur" },
  { icon: "click", name: "Effets de clic", detail: "gauche et droit" },
  {
    icon: "keyboard",
    name: "Affichage des touches",
    detail: "raccourcis à l'écran",
  },
  { icon: "microphone", name: "Micro", detail: "votre voix" },
  {
    icon: "video",
    name: "Vidéo",
    detail: "MP4 · 1080p · 30 i/s",
    isTechnical: true,
  },
];

// La carte du préréglage « Tutoriel », seul choix de cette version, déjà coché. Le contour de focus
// apparaît quand le choix (le bouton radio caché) reçoit le focus au clavier.
export function PresetCard() {
  return (
    <fieldset className="m-0 mt-1 min-w-0 border-0 p-0">
      <legend className="sr-only">Préréglage de départ</legend>
      <label className="relative grid cursor-pointer gap-3 rounded-(--rayon-carte) border border-(--accent) bg-(--accent-doux) px-5 pt-4 pb-3 transition-transform duration-(--duree-rapide) ease-(--courbe-entree) active:scale-[0.995] has-[input:focus-visible]:outline-2 has-[input:focus-visible]:outline-offset-2 has-[input:focus-visible]:outline-(--focus)">
        <input
          type="radio"
          name="preset"
          value="tutorial"
          defaultChecked
          className="sr-only"
        />
        <span className="flex items-center justify-between gap-3">
          <span className="text-xl leading-snug font-semibold">Tutoriel</span>
          <span className="inline-flex items-center gap-1 text-sm leading-none font-medium text-(--texte)">
            <span
              aria-hidden="true"
              className="grid size-5 place-items-center rounded-full bg-(--accent) text-(--texte-sur-accent)"
            >
              <Glyph name="check" className="size-3.5 stroke-[2.5]" />
            </span>
            Choisi
          </span>
        </span>
        <ul
          aria-label="Ce que le préréglage active"
          className="m-0 grid list-none p-0"
        >
          {TUTORIAL_LINES.map((line) => (
            <li
              key={line.name}
              className="grid min-h-10 grid-cols-[auto_1fr_auto] items-center gap-3 border-t border-(--filet)"
            >
              <Glyph
                name={line.icon}
                className="size-4 text-(--texte-secondaire)"
              />
              <span className="font-medium">{line.name}</span>
              <span
                className={`text-right text-(--texte-secondaire) ${line.isTechnical ? "font-mono text-[0.8125rem]" : "text-sm"}`}
              >
                {line.detail}
              </span>
            </li>
          ))}
        </ul>
      </label>
    </fieldset>
  );
}
