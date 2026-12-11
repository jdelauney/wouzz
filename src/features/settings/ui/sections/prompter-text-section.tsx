// La section « Texte » de la rubrique « Prompteur » : police (champ libre avec suggestions), taille,
// interligne, lignes visibles, marges, couleurs du texte et du fond, alignement. Mêmes champs et bornes
// que « prompter » (`AppearancePanel`) ; le cœur les revérifie. Présentation seule.

import { ColorField } from "@/features/settings/ui/composites/color-field";
import { FontField } from "@/features/settings/ui/composites/font-field";
import { NumberField } from "@/features/settings/ui/composites/number-field";
import {
  SelectField,
  type SelectOption,
} from "@/features/settings/ui/composites/select-field";
import { PrompterSectionBox } from "@/features/settings/ui/sections/prompter-section-box";
import {
  PROMPTER_RANGES,
  type PrompterAppearance,
} from "@/shared/lib/prompter-preferences-api";

/** Les quatre polices de « prompter », puis celles de Windows (les mêmes que pour les sous-titres). */
const FONT_SUGGESTIONS = [
  "Inter",
  "Atkinson Hyperlegible",
  "Source Serif 4",
  "Roboto Mono",
  "Segoe UI",
  "Arial",
  "Calibri",
  "Verdana",
  "Georgia",
  "Consolas",
] as const;

const ALIGNMENTS: readonly SelectOption<PrompterAppearance["align"]>[] = [
  { value: "left", label: "À gauche" },
  { value: "center", label: "Centré" },
];

type PrompterTextSectionProps = {
  value: PrompterAppearance;
  onChange: (next: PrompterAppearance) => void;
};

export function PrompterTextSection({
  value,
  onChange,
}: PrompterTextSectionProps) {
  const set = <K extends keyof PrompterAppearance>(
    key: K,
    next: PrompterAppearance[K],
  ) => onChange({ ...value, [key]: next });
  return (
    <PrompterSectionBox title="Texte">
      <FontField
        label="Police"
        value={value.fontFamily}
        suggestions={FONT_SUGGESTIONS}
        onCommit={(next) => set("fontFamily", next)}
      />
      <NumberField
        label="Taille du texte"
        value={value.fontSize}
        {...PROMPTER_RANGES.fontSize}
        unit="px"
        onCommit={(next) => set("fontSize", next)}
      />
      <NumberField
        label="Interligne"
        value={value.lineHeight}
        {...PROMPTER_RANGES.lineHeight}
        onCommit={(next) => set("lineHeight", next)}
      />
      <NumberField
        label="Lignes visibles"
        value={value.maxLines}
        {...PROMPTER_RANGES.maxLines}
        isInteger
        onCommit={(next) => set("maxLines", next)}
      />
      <NumberField
        label="Marges"
        value={value.paddingX}
        {...PROMPTER_RANGES.paddingX}
        unit="px (gauche = droite)"
        onCommit={(next) => set("paddingX", next)}
      />
      <ColorField
        label="Couleur du texte"
        value={value.textColor}
        onCommit={(next) => set("textColor", next)}
      />
      <ColorField
        label="Couleur du fond"
        value={value.background}
        onCommit={(next) => set("background", next)}
      />
      <SelectField
        label="Alignement"
        value={value.align}
        options={ALIGNMENTS}
        onChange={(next) => set("align", next)}
      />
    </PrompterSectionBox>
  );
}
