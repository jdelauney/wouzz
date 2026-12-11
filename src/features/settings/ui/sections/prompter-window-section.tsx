// La section « Fenêtre et repère » de la rubrique « Prompteur » : estompage du haut et du bas, ligne de
// repère (visible, position), miroir, et opacité de la fenêtre (curseur de 20 à 100 % par pas de 5, comme
// l'opacité du fond des sous-titres). Présentation seule.

import { NumberField } from "@/features/settings/ui/composites/number-field";
import { SwitchField } from "@/features/settings/ui/composites/switch-field";
import { ValueSlider } from "@/features/settings/ui/composites/value-slider";
import { PrompterSectionBox } from "@/features/settings/ui/sections/prompter-section-box";
import {
  PROMPTER_RANGES,
  type PrompterAppearance,
} from "@/shared/lib/prompter-preferences-api";

/** L'opacité de la fenêtre est réglée en pour cent (20 à 100, pas de 5) et gardée de 0,2 à 1. */
const OPACITY_PERCENT_RANGE = { min: 20, max: 100, step: 5 };
const PERCENT = 100;

type PrompterWindowSectionProps = {
  value: PrompterAppearance;
  onChange: (next: PrompterAppearance) => void;
};

export function PrompterWindowSection({
  value,
  onChange,
}: PrompterWindowSectionProps) {
  return (
    <PrompterSectionBox title="Fenêtre et repère">
      <ValueSlider
        label="Opacité de la fenêtre"
        value={Math.round(value.windowOpacity * PERCENT)}
        {...OPACITY_PERCENT_RANGE}
        unit="%"
        onChange={(percent) =>
          onChange({ ...value, windowOpacity: percent / PERCENT })
        }
        onCommit={() => undefined}
      />
      <NumberField
        label="Estompage haut"
        value={value.mask.top}
        {...PROMPTER_RANGES.percent}
        unit="%"
        onCommit={(top) => onChange({ ...value, mask: { ...value.mask, top } })}
      />
      <NumberField
        label="Estompage bas"
        value={value.mask.bottom}
        {...PROMPTER_RANGES.percent}
        unit="%"
        onCommit={(bottom) =>
          onChange({ ...value, mask: { ...value.mask, bottom } })
        }
      />
      <SwitchField
        label="Ligne de repère"
        checked={value.cueLine.visible}
        onChange={(visible) =>
          onChange({ ...value, cueLine: { ...value.cueLine, visible } })
        }
      />
      <NumberField
        label="Position du repère"
        value={value.cueLine.position}
        {...PROMPTER_RANGES.percent}
        unit="% de la hauteur"
        onCommit={(position) =>
          onChange({ ...value, cueLine: { ...value.cueLine, position } })
        }
      />
      <SwitchField
        label="Miroir"
        checked={value.mirror}
        onChange={(mirror) => onChange({ ...value, mirror })}
      />
    </PrompterSectionBox>
  );
}
