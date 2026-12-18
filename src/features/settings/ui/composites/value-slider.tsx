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
  /** Pas du curseur ; 1 par défaut. */
  step?: number;
  /** Écriture de la valeur (« 2,5 s ») ; sinon « valeur unité ». */
  format?: (value: number) => string;
  /** Grisé : la valeur se lit mais ne se change pas. */
  isDisabled?: boolean;
  onChange: (value: number) => void;
  onCommit: () => void;
};

export function ValueSlider({
  label,
  value,
  min,
  max,
  unit,
  step = 1,
  format,
  isDisabled = false,
  onChange,
  onCommit,
}: ValueSliderProps) {
  const valueText = format ? format(value) : `${value} ${unit}`;
  // Grisé : le libellé et la valeur prennent la couleur du texte désactivé, comme les interrupteurs du panneau.
  const textColor = isDisabled ? "text-(--desactive-texte)" : "text-(--texte)";
  return (
    <div className="grid grid-cols-[8rem_minmax(0,1fr)_4.5rem] items-center gap-4">
      <span className={`text-sm ${textColor}`} aria-hidden="true">
        {label}
      </span>
      <Slider
        label={label}
        valueText={valueText}
        min={min}
        max={max}
        step={step}
        value={[value]}
        disabled={isDisabled}
        onValueChange={([next]) => onChange(next)}
        onValueCommit={onCommit}
      />
      <output
        className={`text-right font-mono text-sm tabular-nums ${textColor}`}
      >
        {valueText}
      </output>
    </div>
  );
}
