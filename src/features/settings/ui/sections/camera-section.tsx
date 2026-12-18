// La rubrique « Bulle caméra » : la caméra utilisée parmi celles qui sont branchées (« Caméra par défaut de
// Windows » en tête), la forme de la bulle (rond, carré, rectangle ou portrait, avec sa proportion), son ombre,
// « Coller au bord » (un raccourci de coin pose la bulle sans marge), sa taille (de 120 à 800 px, jauge « Taille » : elle n'est pas dans « Rétablir »), son contour (épaisseur de 0 à 12 px, couleur), l'arrondi des coins (de 0 à 100 %, grisé pour le rond), et
// « Rétablir » qui ramène la bulle ronde, sans ombre, « Coller au bord » décoché, au liseré graphite de 3 px, arrondi à 44 %, et la
// caméra par défaut. La caméra est désignée par son nom : le cœur la garde, la bulle la retrouve
// parmi celles que sa page voit. Une caméra choisie puis débranchée garde son nom, marqué « absente », et
// la bulle prendra la caméra par défaut.
// Présentation seule : les valeurs et les callbacks viennent du container.

import { useId } from "react";
import {
  type Choice,
  ChoiceRadios,
} from "@/features/settings/ui/composites/choice-radios";
import {
  BorderFields,
  CornerField,
  SizeField,
} from "@/features/settings/ui/sections/camera-frame-fields";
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
  /** Un raccourci de coin pose la bulle contre les bords, sans marge. */
  stickToEdge: boolean;
  /** Épaisseur du contour en px ; 0 : aucun. */
  borderWidth: number;
  borderColor: string;
  /** Les pastilles du contour, Graphite comprise, telles que le cœur les envoie. */
  borderPalette: readonly PaletteEntry[];
  /** Arrondi des coins en % : 0 coins droits, 100 côtés courts en demi-cercle. */
  cornerPercent: number;
  /** Taille de la bulle en px (de 120 à 800), réglée par la jauge « Taille ». */
  size: number;
  onChooseCamera: (name: string | null) => void;
  onSizeChange: (size: number) => void;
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

function SwitchField({
  label,
  isChecked,
  onToggle,
}: {
  label: string;
  isChecked: boolean;
  onToggle: (isOn: boolean) => void;
}) {
  const labelId = useId();
  return (
    <div className="grid grid-cols-[8rem_minmax(0,1fr)] items-center gap-4">
      <span id={labelId} className="text-sm text-(--texte)">
        {label}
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
  "shape" | "portraitRatio" | "shadow" | "stickToEdge" | "onChange" | "onCommit"
>;

/** La forme, la proportion du portrait (seulement avec « Portrait ») et l'ombre : chaque choix s'enregistre aussitôt. */
function LookFields({
  shape,
  portraitRatio,
  shadow,
  stickToEdge,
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
      <SwitchField
        label="Ombre"
        isChecked={shadow}
        onToggle={(isOn) => {
          onChange("camera_shadow", isOn ? 1 : 0);
          onCommit();
        }}
      />
      <SwitchField
        label="Coller au bord"
        isChecked={stickToEdge}
        onToggle={(isOn) => {
          onChange("camera_stick_to_edge", isOn ? 1 : 0);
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
  stickToEdge,
  borderWidth,
  borderColor,
  borderPalette,
  cornerPercent,
  size,
  onChooseCamera,
  onSizeChange,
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
        stickToEdge={stickToEdge}
        onChange={onChange}
        onCommit={onCommit}
      />
      <SizeField size={size} onChange={onSizeChange} />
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
