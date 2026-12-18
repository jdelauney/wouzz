// La rubrique « Bulle caméra » avec ses données : les caméras branchées (lues par le cœur à l'ouverture de
// la rubrique seulement) et la caméra choisie. La forme passe par les réglages d'apparence ; la caméra
// est un nom, que le cœur garde aussitôt (la bulle ouverte la rouvre).

import { useCallback, useEffect, useState } from "react";
import { CameraSection } from "@/features/settings/ui/sections/camera-section";
import {
  type CameraAppearance,
  chooseCamera,
  fetchCameraChoices,
  type PaletteEntry,
  type SettingId,
  type SettingValue,
} from "@/shared/lib/settings-api";

const READ_FAILED = "Les caméras n'ont pas pu être lues.";
const CHOOSE_FAILED = "Cette caméra n'a pas pu être choisie.";

type CameraPaneProps = {
  camera: CameraAppearance;
  /** Les pastilles du contour : Graphite, puis la palette des Réglages. */
  borderPalette: readonly PaletteEntry[];
  onChange: (setting: SettingId, value: SettingValue) => void;
  onCommit: () => void;
  /** Rétablit la rubrique ; la promesse se tient quand le cœur a répondu. */
  onReset: () => Promise<void>;
};

function useCameraChoices() {
  const [cameras, setCameras] = useState<string[]>([]);
  const [chosen, setChosen] = useState<string | null>(null);
  const [isLoaded, setIsLoaded] = useState(false);
  const [problem, setProblem] = useState<string | null>(null);

  const read = useCallback(() => {
    return fetchCameraChoices()
      .then((choices) => {
        setCameras(choices.cameras);
        setChosen(choices.chosen);
        setIsLoaded(true);
      })
      .catch((error: unknown) => {
        console.error("réglages : caméras illisibles", error);
        setProblem(READ_FAILED);
      });
  }, []);

  useEffect(() => {
    read();
  }, [read]);

  const choose = useCallback(
    (name: string | null) => {
      setProblem(null);
      setChosen(name);
      chooseCamera(name).catch((error: unknown) => {
        console.error("réglages : caméra refusée", error);
        setProblem(CHOOSE_FAILED);
        read();
      });
    },
    [read],
  );

  return { cameras, chosen, isLoaded, problem, choose, read };
}

export function CameraPane({
  camera,
  borderPalette,
  onChange,
  onCommit,
  onReset,
}: CameraPaneProps) {
  const choices = useCameraChoices();
  return (
    <>
      <CameraSection
        cameras={choices.cameras}
        isLoaded={choices.isLoaded}
        chosen={choices.chosen}
        shape={camera.shape}
        portraitRatio={camera.portrait_ratio}
        shadow={camera.shadow}
        borderWidth={camera.border_width}
        borderColor={camera.border_color}
        cornerPercent={camera.corner_percent}
        borderPalette={borderPalette}
        onChooseCamera={choices.choose}
        onChange={onChange}
        onCommit={onCommit}
        onReset={() => onReset().then(choices.read)}
      />
      {choices.problem && (
        <p role="alert" className="mt-4 text-sm text-(--erreur)">
          {choices.problem}
        </p>
      )}
    </>
  );
}
