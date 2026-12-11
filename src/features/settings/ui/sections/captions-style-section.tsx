// La rubrique « Sous-titres » : police (liste), taille (champ combiné : liste de valeurs et saisie en px), couleur du texte et du fond
// (pastilles de la palette, plus « Noir » pour le fond), opacité du fond (curseur de 0 à 100 % par pas
// de 5) et un aperçu d'une réplique dans le style courant. Les valeurs sont celles que le cœur accepte
// (`caption_style.rs`), qui les revérifie. L'aperçu emploie les polices Windows du même nom que
// l'incrustation. Présentation seule : le style et les callbacks viennent du container.

import { useId } from "react";
import { ColorSwatches } from "@/features/settings/ui/composites/color-swatches";
import { ValueSlider } from "@/features/settings/ui/composites/value-slider";
import {
  CAPTION_SIZE_RANGE,
  type CaptionFont,
  type CaptionStyle,
  type PaletteEntry,
} from "@/shared/lib/settings-api";
import { NumberCombobox } from "@/shared/ui/number-combobox";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/shared/ui/select";

const FONTS: readonly CaptionFont[] = [
  "Segoe UI",
  "Arial",
  "Calibri",
  "Verdana",
  "Georgia",
  "Consolas",
];
/** Les tailles proposées dans la liste (px pour 1080 px de haut) ; d'autres valeurs se tapent. */
const SIZE_OPTIONS: readonly number[] = [
  24, 32, 42, 48, 54, 60, 68, 76, 83, 96, 120,
];
const OPACITY_RANGE = { min: 0, max: 100, step: 5 };
/** Le fond d'origine, absent de la palette : le gris 16 de l'incrustation (`CaptionBackground::Black`). */
const BLACK: PaletteEntry = { id: "noir", label: "Noir", hex: "#101010" };
const SAMPLE_TEXT = "Voici une réplique de sous-titre";
/** Échelle de l'aperçu : 54 px de vidéo (taille d'origine) donnent 20 px à l'écran. */
const PREVIEW_SCALE = 20 / 54;
/** Plafond du texte de l'aperçu, pour qu'il reste dans sa zone même à 120 px. */
const PREVIEW_MAX_PX = 40;

type CaptionsStyleSectionProps = {
  style: CaptionStyle;
  palette: readonly PaletteEntry[];
  /** Un choix de liste, de bouton ou de pastille : le style est gardé aussitôt. */
  onChange: (next: CaptionStyle) => void;
  /** Un cran du curseur : l'aperçu suit, sans écrire le fichier. */
  onPreview: (next: CaptionStyle) => void;
  /** Le curseur est relâché : le style en cours est gardé. */
  onCommit: () => void;
};

function hexOf(palette: readonly PaletteEntry[], id: string): string {
  return palette.find((entry) => entry.id === id)?.hex ?? "#ffffff";
}

/** « #rrggbb » et un pourcentage d'opacité en `rgba(...)` pour le fond de l'aperçu. */
function withOpacity(hex: string, percent: number): string {
  const [red, green, blue] = [1, 3, 5].map((start) =>
    Number.parseInt(hex.slice(start, start + 2), 16),
  );
  return `rgba(${red}, ${green}, ${blue}, ${percent / 100})`;
}

type PreviewProps = {
  style: CaptionStyle;
  palette: readonly PaletteEntry[];
};

function CaptionPreview({ style, palette }: PreviewProps) {
  const background = [BLACK, ...palette];
  return (
    <div className="grid grid-cols-[8rem_minmax(0,1fr)] items-center gap-4">
      <span className="text-sm text-(--texte)">Aperçu</span>
      <div
        data-testid="caption-preview"
        className="flex min-h-24 items-center justify-center rounded-(--rayon-controle) border border-(--contour) bg-(--surface-relevee) p-3"
      >
        <p
          className="max-w-full rounded px-3 py-1 text-center"
          style={{
            fontFamily: `"${style.font}", sans-serif`,
            fontSize: Math.min(
              PREVIEW_MAX_PX,
              Math.round(style.size * PREVIEW_SCALE),
            ),
            color: hexOf(palette, style.text_color),
            backgroundColor: withOpacity(
              hexOf(background, style.background),
              style.background_opacity,
            ),
          }}
        >
          {SAMPLE_TEXT}
        </p>
      </div>
    </div>
  );
}

function FontSelect({
  value,
  onSelect,
}: {
  value: CaptionFont;
  onSelect: (font: CaptionFont) => void;
}) {
  const labelId = useId();
  return (
    <div className="grid grid-cols-[8rem_minmax(0,1fr)] items-center gap-4">
      <span id={labelId} className="text-sm text-(--texte)">
        Police
      </span>
      <Select
        value={value}
        onValueChange={(font) => onSelect(font as CaptionFont)}
      >
        <SelectTrigger aria-labelledby={labelId}>
          <SelectValue />
        </SelectTrigger>
        <SelectContent>
          {FONTS.map((font) => (
            <SelectItem key={font} value={font}>
              <span style={{ fontFamily: `"${font}", sans-serif` }}>
                {font}
              </span>
            </SelectItem>
          ))}
        </SelectContent>
      </Select>
    </div>
  );
}

function SizeField({
  value,
  onSelect,
}: {
  value: number;
  onSelect: (size: number) => void;
}) {
  return (
    <div className="grid grid-cols-[8rem_minmax(0,1fr)] items-start gap-4">
      <span aria-hidden="true" className="pt-2.5 text-sm text-(--texte)">
        Taille
      </span>
      <NumberCombobox
        label="Taille"
        value={value}
        options={SIZE_OPTIONS}
        {...CAPTION_SIZE_RANGE}
        unit="px"
        onCommit={onSelect}
      />
    </div>
  );
}

export function CaptionsStyleSection({
  style,
  palette,
  onChange,
  onPreview,
  onCommit,
}: CaptionsStyleSectionProps) {
  return (
    <div className="flex flex-col gap-2">
      <CaptionPreview style={style} palette={palette} />
      <FontSelect
        value={style.font}
        onSelect={(font) => onChange({ ...style, font })}
      />
      <SizeField
        value={style.size}
        onSelect={(size) => onChange({ ...style, size })}
      />
      <ColorSwatches
        label="Couleur du texte"
        palette={palette}
        selectedId={style.text_color}
        onSelect={(text_color) => onChange({ ...style, text_color })}
      />
      <ColorSwatches
        label="Couleur du fond"
        palette={[BLACK, ...palette]}
        selectedId={style.background}
        onSelect={(background) => onChange({ ...style, background })}
      />
      <ValueSlider
        label="Opacité du fond"
        value={style.background_opacity}
        {...OPACITY_RANGE}
        unit="%"
        onChange={(background_opacity) =>
          onPreview({ ...style, background_opacity })
        }
        onCommit={onCommit}
      />
      <p className="text-xs text-(--texte-secondaire)">
        Le style s'applique aux prochaines vidéos sous-titrées, quel que soit le
        préréglage.
      </p>
    </div>
  );
}
