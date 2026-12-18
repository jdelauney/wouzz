// La rubrique « Bulle caméra » : la caméra utilisée parmi celles qui sont branchées (« Caméra par défaut de
// Windows » en tête), la forme de la bulle (rond, carré, rectangle ou portrait, avec sa proportion), son ombre,
// son contour (épaisseur de 0 à 12 px, couleur), l'arrondi des coins (de 0 à 100 %, grisé pour le rond), et
// « Rétablir » qui ramène la bulle ronde, sans ombre, au liseré graphite de 3 px, arrondi à 44 %, et la
// caméra par défaut. La caméra est désignée par son nom : le cœur la garde, la bulle la retrouve
// parmi celles que sa page voit. Une caméra choisie puis débranchée garde son nom, marqué « absente », et
// la bulle prendra la caméra par défaut.
// Présentation seule : les valeurs et les callbacks viennent du container.

import { useId } from "react";
import {
  type Choice,
  ChoiceRadios,
} from "@/features/settings/ui/composites/choice-radios";
import { ColorSwatches } from "@/features/settings/ui/composites/color-swatches";
import { ValueSlider } from "@/features/settings/ui/composites/value-slider";
import type {
  BubbleShape,
  PaletteEntry,
  PortraitRatio,
  SettingId,
  SettingValue,
} from "@/shared/lib/settings-api";
import { Button } from "@/shared/ui/button";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/shared/ui/select";
import { Switch } from "@/shared/ui/switch";

const BUTTON_CLASSES = "h-(--cible) cursor-pointer px-4 text-sm";
const DEFAULT_LABEL = "Caméra par défaut de Windows";
// Radix refuse une valeur vide pour un élément : le défaut a sa valeur de liste, traduite en `null` pour le cœur.
const DEFAULT_VALUE = "__default__";
const NO_CAMERA = "Aucune caméra trouvée";
const MISSING_NOTE =
  "Introuvable : la bulle utilisera la caméra par défaut de Windows.";
const SHAPES: readonly Choice[] = [
  { id: "round", label: "Rond" },
  { id: "rounded_square", label: "Carré" },
  { id: "rectangle", label: "Rectangle" },
  { id: "portrait", label: "Portrait" },
];
const PORTRAIT_RATIOS: readonly Choice[] = [
  { id: "4_5", label: "4:5" },
  { id: "3_4", label: "3:4" },
  { id: "9_16", label: "9:16" },
];

// Bornes du contour : celles du cœur (`BORDER_WIDTH_RANGE`), qui les revérifie.
const BORDER_RANGE = { min: 0, max: 12 };
// Bornes de l'arrondi : celles du cœur (`CORNER_PERCENT_RANGE`).
const CORNER_RANGE = { min: 0, max: 100 };

type CameraSectionProps = {
  /** Les caméras branchées ; vide tant qu'elles ne sont pas lues ou si aucune n'est branchée. */
  cameras: string[];
  /** La liste a été lue : avant, une liste vide n'est pas « aucune caméra ». */
  isLoaded: boolean;
  /** Le nom de la caméra choisie ; `null` : la caméra par défaut de Windows. */
  chosen: string | null;
  shape: BubbleShape;
  portraitRatio: PortraitRatio;
  shadow: boolean;
  /** Épaisseur du contour en px ; 0 : aucun. */
  borderWidth: number;
  borderColor: string;
  /** Les pastilles du contour, Graphite comprise, telles que le cœur les envoie. */
  borderPalette: readonly PaletteEntry[];
  /** Arrondi des coins en % : 0 coins droits, 100 côtés courts en demi-cercle. */
  cornerPercent: number;
  onChooseCamera: (name: string | null) => void;
  onChange: (setting: SettingId, value: SettingValue) => void;
  onCommit: () => void;
  onReset: () => void;
};

type CameraSelectProps = Pick<
  CameraSectionProps,
  "cameras" | "chosen" | "onChooseCamera"
>;

function CameraSelect({ cameras, chosen, onChooseCamera }: CameraSelectProps) {
  const labelId = useId();
  // Choisie mais absente de la liste : sans cette ligne, la valeur choisie s'afficherait vide.
  const isMissing = chosen !== null && !cameras.includes(chosen);
  return (
    <div className="grid grid-cols-[8rem_minmax(0,1fr)] items-center gap-4">
      <span id={labelId} className="text-sm text-(--texte)">
        Caméra
      </span>
      <Select
        value={chosen ?? DEFAULT_VALUE}
        onValueChange={(value) =>
          onChooseCamera(value === DEFAULT_VALUE ? null : value)
        }
      >
        <SelectTrigger aria-labelledby={labelId}>
          <SelectValue />
        </SelectTrigger>
        <SelectContent>
          <SelectItem value={DEFAULT_VALUE}>{DEFAULT_LABEL}</SelectItem>
          {isMissing ? (
            <SelectItem value={chosen}>{chosen} (absente)</SelectItem>
          ) : null}
          {cameras.map((name) => (
            <SelectItem key={name} value={name}>
              {name}
            </SelectItem>
          ))}
        </SelectContent>
      </Select>
    </div>
  );
}

function ShadowSwitch({
  isChecked,
  onToggle,
}: {
  isChecked: boolean;
  onToggle: (isOn: boolean) => void;
}) {
  const labelId = useId();
  return (
    <div className="grid grid-cols-[8rem_minmax(0,1fr)] items-center gap-4">
      <span id={labelId} className="text-sm text-(--texte)">
        Ombre
      </span>
      <Switch
        aria-labelledby={labelId}
        checked={isChecked}
        onCheckedChange={onToggle}
      />
    </div>
  );
}

type CameraFieldProps = Pick<
  CameraSectionProps,
  "cameras" | "isLoaded" | "chosen" | "onChooseCamera"
>;

/** La caméra choisie, avec le message quand aucune caméra n'est branchée ou quand la choisie est absente. */
function CameraField({
  cameras,
  isLoaded,
  chosen,
  onChooseCamera,
}: CameraFieldProps) {
  const hasNoCamera = isLoaded && cameras.length === 0 && chosen === null;
  const isMissing = chosen !== null && isLoaded && !cameras.includes(chosen);
  return (
    <>
      {hasNoCamera ? (
        <p className="text-sm text-(--texte-secondaire)">{NO_CAMERA}</p>
      ) : (
        <CameraSelect
          cameras={cameras}
          chosen={chosen}
          onChooseCamera={onChooseCamera}
        />
      )}
      {isMissing ? (
        <p className="text-xs text-(--texte-secondaire)">{MISSING_NOTE}</p>
      ) : null}
    </>
  );
}

type LookFieldsProps = Pick<
  CameraSectionProps,
  "shape" | "portraitRatio" | "shadow" | "onChange" | "onCommit"
>;

/** La forme, la proportion du portrait (seulement avec « Portrait ») et l'ombre : chaque choix s'enregistre aussitôt. */
function LookFields({
  shape,
  portraitRatio,
  shadow,
  onChange,
  onCommit,
}: LookFieldsProps) {
  return (
    <>
      <ChoiceRadios
        label="Forme"
        choices={SHAPES}
        selectedId={shape}
        onSelect={(id) => {
          onChange("camera_shape", id);
          onCommit();
        }}
      />
      {shape === "portrait" ? (
        <ChoiceRadios
          label="Proportion"
          choices={PORTRAIT_RATIOS}
          selectedId={portraitRatio}
          onSelect={(id) => {
            onChange("camera_portrait_ratio", id);
            onCommit();
          }}
        />
      ) : null}
      <ShadowSwitch
        isChecked={shadow}
        onToggle={(isOn) => {
          onChange("camera_shadow", isOn ? 1 : 0);
          onCommit();
        }}
      />
    </>
  );
}

type CornerFieldProps = Pick<
  CameraSectionProps,
  "shape" | "cornerPercent" | "onChange" | "onCommit"
>;

/** L'arrondi des coins ; grisé quand la bulle est ronde (le disque n'a pas de coins). */
function CornerField({
  shape,
  cornerPercent,
  onChange,
  onCommit,
}: CornerFieldProps) {
  return (
    <ValueSlider
      label="Arrondi"
      value={cornerPercent}
      {...CORNER_RANGE}
      unit="%"
      isDisabled={shape === "round"}
      onChange={(value) => onChange("camera_corner", value)}
      onCommit={onCommit}
    />
  );
}

type BorderFieldsProps = Pick<
  CameraSectionProps,
  "borderWidth" | "borderColor" | "borderPalette" | "onChange" | "onCommit"
>;

/** Le contour : son épaisseur (« Aucun » à 0) et sa couleur ; chaque geste s'applique aussitôt, puis s'enregistre. */
function BorderFields({
  borderWidth,
  borderColor,
  borderPalette,
  onChange,
  onCommit,
}: BorderFieldsProps) {
  return (
    <>
      <ValueSlider
        label="Contour"
        value={borderWidth}
        {...BORDER_RANGE}
        unit="px"
        format={(value) => (value === 0 ? "Aucun" : `${value} px`)}
        onChange={(value) => onChange("camera_border_width", value)}
        onCommit={onCommit}
      />
      <ColorSwatches
        label="Couleur du contour"
        palette={borderPalette}
        selectedId={borderColor}
        onSelect={(id) => {
          onChange("camera_border_color", id);
          onCommit();
        }}
      />
    </>
  );
}

/** « Rétablir » : ramène la bulle à sa forme et à sa caméra d'origine. */
function ResetButton({ onReset }: Pick<CameraSectionProps, "onReset">) {
  return (
    <div className="mt-4">
      <Button
        type="button"
        variant="outline"
        onClick={onReset}
        className={BUTTON_CLASSES}
      >
        Rétablir
      </Button>
    </div>
  );
}

export function CameraSection({
  cameras,
  isLoaded,
  chosen,
  shape,
  portraitRatio,
  shadow,
  borderWidth,
  borderColor,
  borderPalette,
  cornerPercent,
  onChooseCamera,
  onChange,
  onCommit,
  onReset,
}: CameraSectionProps) {
  return (
    <div className="flex flex-col gap-2">
      <CameraField
        cameras={cameras}
        isLoaded={isLoaded}
        chosen={chosen}
        onChooseCamera={onChooseCamera}
      />
      <LookFields
        shape={shape}
        portraitRatio={portraitRatio}
        shadow={shadow}
        onChange={onChange}
        onCommit={onCommit}
      />
      <CornerField
        shape={shape}
        cornerPercent={cornerPercent}
        onChange={onChange}
        onCommit={onCommit}
      />
      <BorderFields
        borderWidth={borderWidth}
        borderColor={borderColor}
        borderPalette={borderPalette}
        onChange={onChange}
        onCommit={onCommit}
      />
      <ResetButton onReset={onReset} />
    </div>
  );
}
