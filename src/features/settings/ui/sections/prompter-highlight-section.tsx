// La section « Surligneur » de la rubrique « Prompteur » : activé, portée, remplissage, contraste
// automatique. Montrée seulement en mot par mot et en karaoké (en mode ligne, les calques distinguent le lu
// du à venir et le surligneur n'a aucun effet) ; en karaoké il est imposé : l'interrupteur est coché et
// grisé. Même logique que « prompter ». Présentation seule.

import { ColorField } from "@/features/settings/ui/composites/color-field";
import {
  SelectField,
  type SelectOption,
} from "@/features/settings/ui/composites/select-field";
import { SwitchField } from "@/features/settings/ui/composites/switch-field";
import { PrompterSectionBox } from "@/features/settings/ui/sections/prompter-section-box";
import type { PrompterPlayback } from "@/shared/lib/prompter-preferences-api";

const SCOPES: readonly SelectOption<PrompterPlayback["highlight"]["scope"]>[] =
  [
    { value: "word", label: "Le mot courant" },
    { value: "line", label: "Le bloc courant" },
  ];

/** Couleur du texte sur le remplissage quand le contraste automatique est coupé (celle de « prompter »). */
const MANUAL_TEXT_ON_FILL = "#111111";
const AUTO_TEXT_ON_FILL = "auto";

type PrompterHighlightSectionProps = {
  value: PrompterPlayback;
  onChange: (next: PrompterPlayback) => void;
};

export function PrompterHighlightSection({
  value,
  onChange,
}: PrompterHighlightSectionProps) {
  if (value.granularity === "line") return null;
  const highlight = value.highlight;
  const isKaraoke = value.granularity === "karaoke";
  const set = (next: Partial<typeof highlight>) =>
    onChange({ ...value, highlight: { ...highlight, ...next } });
  return (
    <PrompterSectionBox title="Surligneur">
      <SwitchField
        label="Activé"
        checked={isKaraoke ? true : highlight.enabled}
        isDisabled={isKaraoke}
        hint={isKaraoke ? "Imposé par le mode karaoké" : undefined}
        onChange={(enabled) => set({ enabled })}
      />
      <SelectField
        label="Portée"
        value={highlight.scope}
        options={SCOPES}
        onChange={(scope) => set({ scope })}
      />
      <ColorField
        label="Remplissage"
        value={highlight.fill}
        onCommit={(fill) => set({ fill })}
      />
      <SwitchField
        label="Contraste auto"
        checked={highlight.textOnFill === AUTO_TEXT_ON_FILL}
        onChange={(isAuto) =>
          set({ textOnFill: isAuto ? AUTO_TEXT_ON_FILL : MANUAL_TEXT_ON_FILL })
        }
      />
    </PrompterSectionBox>
  );
}
