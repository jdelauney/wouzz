// Un interrupteur libellé des Réglages (ligne de repère, miroir, surligneur…). Grisé quand un autre choix
// impose la valeur ; le texte d'aide dit alors pourquoi. Avec une description, le libellé tient sur sa
// longueur et la phrase passe dessous. Présentation seule.

import { useId } from "react";
import { Switch } from "@/shared/ui/switch";

type SwitchFieldProps = {
  label: string;
  checked: boolean;
  /** Grisé quand un autre réglage impose la valeur. */
  isDisabled?: boolean;
  /** Explication sous le libellé (pourquoi c'est grisé). */
  hint?: string;
  /** Phrase sous la ligne, lue avec l'interrupteur. */
  description?: string;
  onChange: (checked: boolean) => void;
};

export function SwitchField({
  label,
  checked,
  isDisabled,
  hint,
  description,
  onChange,
}: SwitchFieldProps) {
  const labelId = useId();
  const descriptionId = useId();
  const layout = description
    ? "flex items-center gap-4"
    : "grid grid-cols-[8rem_minmax(0,1fr)] items-center gap-4";
  return (
    <div className="flex flex-col gap-1">
      <div className={layout}>
        <span id={labelId} className="text-sm text-(--texte)">
          {label}
        </span>
        <div className="flex items-center gap-3">
          <Switch
            aria-labelledby={labelId}
            aria-describedby={description ? descriptionId : undefined}
            checked={checked}
            disabled={isDisabled}
            onCheckedChange={onChange}
          />
          {hint && (
            <span className="text-xs text-(--texte-secondaire)">{hint}</span>
          )}
        </div>
      </div>
      {description && (
        <p id={descriptionId} className="text-xs text-(--texte-secondaire)">
          {description}
        </p>
      )}
    </div>
  );
}
