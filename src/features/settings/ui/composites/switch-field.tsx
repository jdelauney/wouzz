// Un interrupteur libellé des Réglages (ligne de repère, miroir, surligneur…). Grisé quand un autre choix
// impose la valeur ; le texte d'aide dit alors pourquoi. Présentation seule.

import { useId } from "react";
import { Switch } from "@/shared/ui/switch";

type SwitchFieldProps = {
  label: string;
  checked: boolean;
  /** Grisé quand un autre réglage impose la valeur. */
  isDisabled?: boolean;
  /** Explication sous le libellé (pourquoi c'est grisé). */
  hint?: string;
  onChange: (checked: boolean) => void;
};

export function SwitchField({
  label,
  checked,
  isDisabled,
  hint,
  onChange,
}: SwitchFieldProps) {
  const labelId = useId();
  return (
    <div className="grid grid-cols-[8rem_minmax(0,1fr)] items-center gap-4">
      <span id={labelId} className="text-sm text-(--texte)">
        {label}
      </span>
      <div className="flex items-center gap-3">
        <Switch
          aria-labelledby={labelId}
          checked={checked}
          disabled={isDisabled}
          onCheckedChange={onChange}
        />
        {hint && (
          <span className="text-xs text-(--texte-secondaire)">{hint}</span>
        )}
      </div>
    </div>
  );
}
