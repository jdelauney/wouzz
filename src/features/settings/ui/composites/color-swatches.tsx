// La palette fixe de pastilles de couleur : une seule est choisie, au clic ou au clavier (flèches).
// Le choix est signalé par un contour et une coche, pas seulement par la couleur. Présentation seule.

import { Check } from "lucide-react";
import { RadioGroup } from "radix-ui";
import { useId } from "react";
import type { PaletteEntry } from "@/shared/lib/settings-api";

type ColorSwatchesProps = {
  label: string;
  palette: readonly PaletteEntry[];
  selectedId: string;
  onSelect: (id: string) => void;
};

export function ColorSwatches({
  label,
  palette,
  selectedId,
  onSelect,
}: ColorSwatchesProps) {
  // Un identifiant par palette : une rubrique peut en montrer deux (clic gauche, clic droit).
  const labelId = useId();
  return (
    <div className="grid grid-cols-[8rem_minmax(0,1fr)] items-center gap-4">
      <span id={labelId} className="text-sm text-(--texte)">
        {label}
      </span>
      <RadioGroup.Root
        aria-labelledby={labelId}
        value={selectedId}
        onValueChange={onSelect}
        orientation="horizontal"
        className="flex flex-wrap gap-2"
      >
        {palette.map((entry) => (
          <RadioGroup.Item
            key={entry.id}
            value={entry.id}
            aria-label={entry.label}
            title={entry.label}
            style={{ backgroundColor: entry.hex }}
            className="flex size-8 cursor-pointer items-center justify-center rounded-full border border-(--contour) outline-none focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-(--focus) data-[state=checked]:border-2 data-[state=checked]:border-(--texte)"
          >
            <RadioGroup.Indicator>
              <Check
                className="size-4 text-(--texte-sur-accent) mix-blend-difference"
                aria-hidden="true"
              />
            </RadioGroup.Indicator>
          </RadioGroup.Item>
        ))}
      </RadioGroup.Root>
    </div>
  );
}
