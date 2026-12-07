// Un curseur borné et sa valeur lue à droite en chasse fixe (« 42 px », « 60 % »). Le glissement
// change la valeur à chaque cran (l'effet suit en direct) ; le relâchement dit que le geste est fini.
// Présentation seule : la valeur et ses deux callbacks viennent de la section.

import { Slider } from "@/shared/ui/slider";

type ValueSliderProps = {
  label: string;
  value: number;
  min: number;
  max: number;
  unit: string;
  onChange: (value: number) => void;
  onCommit: () => void;
};

export function ValueSlider({
  label,
  value,
  min,
  max,
  unit,
  onChange,
  onCommit,
}: ValueSliderProps) {
  const valueText = `${value} ${unit}`;
  return (
    <div className="grid grid-cols-[8rem_minmax(0,1fr)_4.5rem] items-center gap-4">
      <span className="text-sm text-(--texte)" aria-hidden="true">
        {label}
      </span>
      <Slider
        label={label}
        valueText={valueText}
        min={min}
        max={max}
        step={1}
        value={[value]}
        onValueChange={([next]) => onChange(next)}
        onValueCommit={onCommit}
      />
      <output className="text-right font-mono text-sm text-(--texte) tabular-nums">
        {valueText}
      </output>
    </div>
  );
}
