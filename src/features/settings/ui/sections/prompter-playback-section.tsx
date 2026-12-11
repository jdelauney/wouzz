// La section « Lecture » de la rubrique « Prompteur » : vitesse, granularité (par ligne, mot par mot,
// karaoké), mouvement et compte à rebours. Mêmes champs et bornes que « prompter » (`PlaybackPanel`) ;
// le cœur les revérifie. Présentation seule.

import { NumberField } from "@/features/settings/ui/composites/number-field";
import {
  SelectField,
  type SelectOption,
} from "@/features/settings/ui/composites/select-field";
import { PrompterSectionBox } from "@/features/settings/ui/sections/prompter-section-box";
import {
  PROMPTER_RANGES,
  type PrompterPlayback,
} from "@/shared/lib/prompter-preferences-api";

const GRANULARITIES: readonly SelectOption<PrompterPlayback["granularity"]>[] =
  [
    { value: "line", label: "Ligne – calques" },
    { value: "word", label: "Mot par mot" },
    { value: "karaoke", label: "Karaoké" },
  ];

const MOTIONS: readonly SelectOption<PrompterPlayback["motion"]>[] = [
  { value: "scroll", label: "Translation fluide" },
  { value: "fade", label: "Fondu" },
];

type PrompterPlaybackSectionProps = {
  value: PrompterPlayback;
  onChange: (next: PrompterPlayback) => void;
};

export function PrompterPlaybackSection({
  value,
  onChange,
}: PrompterPlaybackSectionProps) {
  const set = <K extends keyof PrompterPlayback>(
    key: K,
    next: PrompterPlayback[K],
  ) => onChange({ ...value, [key]: next });
  return (
    <PrompterSectionBox title="Lecture">
      <NumberField
        label="Vitesse"
        value={value.wpm}
        {...PROMPTER_RANGES.wpm}
        unit="mots / minute"
        onCommit={(next) => set("wpm", next)}
      />
      <SelectField
        label="Granularité"
        value={value.granularity}
        options={GRANULARITIES}
        onChange={(next) => set("granularity", next)}
      />
      <SelectField
        label="Mouvement"
        value={value.motion}
        options={MOTIONS}
        onChange={(next) => set("motion", next)}
      />
      <NumberField
        label="Compte à rebours"
        value={value.countdownSec}
        {...PROMPTER_RANGES.countdownSec}
        isInteger
        unit="s (0 pour désactiver)"
        onCommit={(next) => set("countdownSec", next)}
      />
    </PrompterSectionBox>
  );
}
