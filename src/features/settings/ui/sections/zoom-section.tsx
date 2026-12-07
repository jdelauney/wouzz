// La rubrique « Zoom » : grossissement de départ du prochain zoom (curseur par demi, valeur à droite,
// « 2,5× »), et « Rétablir » qui ramène le zoom du préréglage « Tutoriel ». Le cœur stocke des
// dixièmes (pas de nombre à virgule dans le fichier) et revérifie les bornes (`tools_appearance.rs`).
// Présentation seule : les valeurs et les callbacks viennent du container.

import { ValueSlider } from "@/features/settings/ui/composites/value-slider";
import type {
  SettingId,
  SettingValue,
  ZoomAppearance,
} from "@/shared/lib/settings-api";
import { Button } from "@/shared/ui/button";

const START_RANGE = { min: 15, max: 40 };
const START_STEP = 5;
const BUTTON_CLASSES = "h-(--cible) cursor-pointer px-4 text-sm";

/** « 2,5× » : le grossissement est réglé en dixièmes, lu en fois. */
function formatTimes(tenths: number): string {
  return `${(tenths / 10).toLocaleString("fr-FR")}×`;
}

type ZoomSectionProps = {
  zoom: ZoomAppearance;
  onChange: (setting: SettingId, value: SettingValue) => void;
  onCommit: () => void;
  onReset: () => void;
};

export function ZoomSection({
  zoom,
  onChange,
  onCommit,
  onReset,
}: ZoomSectionProps) {
  return (
    <div className="flex flex-col gap-2">
      <ValueSlider
        label="Grossissement de départ"
        value={zoom.start_tenths}
        {...START_RANGE}
        step={START_STEP}
        unit="×"
        format={formatTimes}
        onChange={(value) => onChange("zoom_start", value)}
        onCommit={onCommit}
      />
      <p className="text-xs text-(--texte-secondaire)">
        Pris au prochain zoom ; la molette le change ensuite pendant le zoom.
      </p>
      <div className="mt-4">
        <Button
          type="button"
          variant="outline"
          onClick={onReset}
          className={BUTTON_CLASSES}
        >
          Rétablir
        </Button>
      </div>
    </div>
  );
}
