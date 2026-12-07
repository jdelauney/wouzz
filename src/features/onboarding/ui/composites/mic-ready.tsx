import { MicGauge } from "@/shared/ui/mic-gauge";
import { Glyph } from "../elements/glyph";

interface MicReadyProps {
  /** Le nom du micro par défaut de Windows ; vide si Windows ne le donne pas. */
  name: string;
  level: number;
}

const GAUGE_LABEL_ID = "mic-gauge-label";

// Micro trouvé : son nom, « Trouvé », la consigne et la jauge qui bouge quand le créateur parle.
export function MicReady({ name, level }: MicReadyProps) {
  return (
    <div className="grid gap-3 rounded-(--rayon-carte) border border-(--filet) bg-(--surface) px-5 pt-4 pb-5">
      <div className="flex items-center gap-3">
        <Glyph name="microphone" />
        <span className="grid min-w-0 flex-1">
          <strong className="truncate font-semibold">
            {name || "Micro par défaut de Windows"}
          </strong>
          {name && (
            <span className="text-sm text-(--texte-secondaire)">
              Micro par défaut de Windows
            </span>
          )}
        </span>
        <span className="inline-flex items-center gap-1 text-sm leading-none font-medium whitespace-nowrap text-(--succes)">
          <Glyph name="check" className="size-4" />
          Trouvé
        </span>
      </div>
      <p id={GAUGE_LABEL_ID} className="m-0 text-sm">
        Dites « Bonjour » : la jauge bouge quand le micro vous entend.
      </p>
      <MicGauge level={level} labelId={GAUGE_LABEL_ID} />
      <div
        aria-hidden="true"
        className="-mt-2 flex justify-between font-mono text-xs text-(--texte-secondaire)"
      >
        <span>silence</span>
        <span>voix forte</span>
      </div>
    </div>
  );
}
