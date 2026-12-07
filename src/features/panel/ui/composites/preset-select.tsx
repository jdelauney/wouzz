// La ligne « Préréglage » en tête du panneau : une liste déroulante qui montre les préréglages (« Tutoriel »
// d'abord) et marque l'actif, comme la liste du micro. Elle n'a aucun état métier : elle montre ce que le
// cœur envoie. Les noms sont affichés comme du texte, jamais interprétés.
// Le choix d'un préréglage (son application) viendra avec `onChoose` : sans lui, la liste se consulte seulement.

import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/shared/ui/select";

/** Le libellé « Préréglage » : la liste déroulante le nomme par cet identifiant. */
export const PRESET_LABEL_ID = "panel-preset-label";

type PresetSelectProps = {
  /** « Tutoriel » d'abord, puis les préréglages du créateur. */
  presets: readonly string[];
  active: string;
  onChoose?: (name: string) => void;
};

export function PresetSelect({ presets, active, onChoose }: PresetSelectProps) {
  return (
    <div className="flex flex-col gap-1">
      <span id={PRESET_LABEL_ID} className="text-sm text-(--texte-secondaire)">
        Préréglage
      </span>
      <Select value={active} onValueChange={onChoose}>
        <SelectTrigger aria-labelledby={PRESET_LABEL_ID}>
          <SelectValue />
        </SelectTrigger>
        <SelectContent>
          {presets.map((name) => (
            <SelectItem key={name} value={name}>
              {name}
            </SelectItem>
          ))}
        </SelectContent>
      </Select>
    </div>
  );
}
