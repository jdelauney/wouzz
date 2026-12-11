// La section « Calques » (lecture par ligne : zone lue, bandeau de lecture, zone à venir) ou « Couleurs des
// mots » (mot par mot et karaoké), selon la granularité : l'autre jeu de réglages n'a aucun effet visible,
// il n'est donc pas montré (même logique que « prompter »). Présentation seule.

import { ColorField } from "@/features/settings/ui/composites/color-field";
import { NumberField } from "@/features/settings/ui/composites/number-field";
import {
  SelectField,
  type SelectOption,
} from "@/features/settings/ui/composites/select-field";
import { PrompterSectionBox } from "@/features/settings/ui/sections/prompter-section-box";
import {
  type BlendMode,
  type LayerStyle,
  PROMPTER_RANGES,
  type PrompterPlayback,
} from "@/shared/lib/prompter-preferences-api";

const BLEND_MODES: readonly SelectOption<BlendMode>[] = [
  { value: "normal", label: "Normal" },
  { value: "multiply", label: "Produit" },
  { value: "screen", label: "Superposition" },
  { value: "overlay", label: "Incrustation" },
  { value: "difference", label: "Différence" },
  { value: "luminosity", label: "Luminosité" },
];

type LayerFieldsProps<T extends LayerStyle> = {
  title: string;
  value: T;
  onChange: (next: T) => void;
  children?: React.ReactNode;
};

function LayerFields<T extends LayerStyle>({
  title,
  value,
  onChange,
  children,
}: LayerFieldsProps<T>) {
  return (
    <fieldset className="flex flex-col gap-2 rounded-(--rayon-controle) border border-(--filet) p-3">
      <legend className="px-1 text-sm text-(--texte-secondaire)">
        {title}
      </legend>
      <ColorField
        label="Couleur"
        value={value.color}
        onCommit={(color) => onChange({ ...value, color })}
      />
      <NumberField
        label="Opacité"
        value={value.opacity}
        {...PROMPTER_RANGES.opacity}
        onCommit={(opacity) => onChange({ ...value, opacity })}
      />
      {children}
      <SelectField
        label="Fusion"
        value={value.blendMode}
        options={BLEND_MODES}
        onChange={(blendMode) => onChange({ ...value, blendMode })}
      />
    </fieldset>
  );
}

type PrompterLayersSectionProps = {
  value: PrompterPlayback;
  onChange: (next: PrompterPlayback) => void;
};

function Layers({ value, onChange }: PrompterLayersSectionProps) {
  const layers = value.verticalLayers;
  const setLayers = (next: Partial<typeof layers>) =>
    onChange({ ...value, verticalLayers: { ...layers, ...next } });
  return (
    <PrompterSectionBox title="Calques">
      <LayerFields
        title="Zone lue"
        value={layers.read}
        onChange={(read) => setLayers({ read })}
      />
      <LayerFields
        title="Bandeau de lecture"
        value={layers.band}
        onChange={(band) => setLayers({ band })}
      >
        <NumberField
          label="Hauteur"
          value={layers.band.height}
          {...PROMPTER_RANGES.bandHeight}
          unit="% de la hauteur"
          onCommit={(height) => setLayers({ band: { ...layers.band, height } })}
        />
      </LayerFields>
      <LayerFields
        title="Zone à venir"
        value={layers.ahead}
        onChange={(ahead) => setLayers({ ahead })}
      />
    </PrompterSectionBox>
  );
}

function TokenColors({ value, onChange }: PrompterLayersSectionProps) {
  const colors = value.tokenColors;
  const setColor = (key: keyof typeof colors, next: string) =>
    onChange({ ...value, tokenColors: { ...colors, [key]: next } });
  return (
    <PrompterSectionBox title="Couleurs des mots">
      <ColorField
        label="Mots lus"
        value={colors.spoken}
        onCommit={(next) => setColor("spoken", next)}
      />
      <ColorField
        label="Mot courant"
        value={colors.current}
        onCommit={(next) => setColor("current", next)}
      />
      <ColorField
        label="Mots à venir"
        value={colors.ahead}
        onCommit={(next) => setColor("ahead", next)}
      />
    </PrompterSectionBox>
  );
}

export function PrompterLayersSection(props: PrompterLayersSectionProps) {
  return props.value.granularity === "line" ? (
    <Layers {...props} />
  ) : (
    <TokenColors {...props} />
  );
}
