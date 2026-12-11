// Une liste déroulante libellée des Réglages (choix fermé : alignement, granularité, fusion…), avec la
// liste accessible de `radix-ui` (flèches, Entrée, Échap). Présentation seule : valeur et callback viennent
// de la section.

import { useId } from "react";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/shared/ui/select";

export type SelectOption<T extends string> = { value: T; label: string };

type SelectFieldProps<T extends string> = {
  label: string;
  value: T;
  options: readonly SelectOption<T>[];
  onChange: (value: T) => void;
};

export function SelectField<T extends string>({
  label,
  value,
  options,
  onChange,
}: SelectFieldProps<T>) {
  const labelId = useId();
  return (
    <div className="grid grid-cols-[8rem_minmax(0,1fr)] items-center gap-4">
      <span id={labelId} className="text-sm text-(--texte)">
        {label}
      </span>
      <Select value={value} onValueChange={(next) => onChange(next as T)}>
        <SelectTrigger aria-labelledby={labelId} className="max-w-72">
          <SelectValue />
        </SelectTrigger>
        <SelectContent>
          {options.map((option) => (
            <SelectItem key={option.value} value={option.value}>
              {option.label}
            </SelectItem>
          ))}
        </SelectContent>
      </Select>
    </div>
  );
}
