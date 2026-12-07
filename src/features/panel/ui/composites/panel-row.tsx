// Une ligne du panneau : un libellé, une aide éventuelle et un interrupteur. Elle n'a aucun état :
// l'interrupteur montre `isChecked` et demande le changement par `onToggle`.

import { useId } from "react";
import { Switch } from "@/shared/ui/switch";

type PanelRowProps = {
  label: string;
  help?: string;
  isChecked: boolean;
  onToggle: () => void;
};

export function PanelRow({ label, help, isChecked, onToggle }: PanelRowProps) {
  const labelId = useId();
  const helpId = useId();
  return (
    <div className="flex flex-col gap-1">
      <div className="flex min-h-(--cible) items-center justify-between gap-3 px-3">
        <span id={labelId} className="text-sm">
          {label}
        </span>
        <Switch
          aria-labelledby={labelId}
          aria-describedby={help ? helpId : undefined}
          checked={isChecked}
          onCheckedChange={onToggle}
        />
      </div>
      {help ? (
        <p
          id={helpId}
          className="px-3 text-xs leading-snug text-(--texte-secondaire)"
        >
          {help}
        </p>
      ) : null}
    </div>
  );
}
