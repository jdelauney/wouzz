// La rubrique « Bulle caméra » avec ses données : les caméras branchées (lues par le cœur à l'ouverture de
// la rubrique seulement) et la caméra choisie. La forme passe par les réglages d'apparence ; la caméra
// est un nom, que le cœur garde aussitôt (la bulle ouverte la rouvre).

import { useCallback, useEffect, useRef, useState } from "react";
import { CameraSection } from "@/features/settings/ui/sections/camera-section";
import {
  type CameraAppearance,
  chooseCamera,
  fetchBubbleSize,
  fetchCameraChoices,
  listenBubbleSize,
  type PaletteEntry,
  type SettingId,
  type SettingValue,
  setBubbleSize,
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

const DEFAULT_SIZE = 200;

/** La taille de la bulle : lue à l'ouverture, suivie quand la molette ou l'écran la change ; la jauge rend la taille réelle du cœur. */
function useBubbleSize() {
  const [size, setSize] = useState(DEFAULT_SIZE);
  // Gestes de la jauge en vol : pendant ce temps, les événements du cœur (en retard sur le curseur) sont ignorés,
  // sinon le curseur sauterait en arrière ; la dernière réponse donne la taille réelle.
  const pending = useRef(0);
  useEffect(() => {
    let isActive = true;
    fetchBubbleSize()
      .then((value) => isActive && setSize(value))
      .catch((error: unknown) =>
        console.error("réglages : taille de la bulle illisible", error),
      );
    const stopping = listenBubbleSize((value) => {
      if (pending.current === 0) setSize(value);
    });
    return () => {
      isActive = false;
      stopping.then((stop) => stop());
    };
  }, []);
  const change = useCallback((next: number) => {
    setSize(next);
    pending.current += 1;
    setBubbleSize(next)
      .then((real) => {
        if (pending.current === 1) setSize(real);
      })
      .catch((error: unknown) => {
        console.error("réglages : taille de la bulle refusée", error);
        // La jauge ne reste pas sur la valeur refusée : elle revient à la taille réelle.
        if (pending.current === 1) {
          fetchBubbleSize()
            .then(setSize)
            .catch((reason: unknown) =>
              console.error("réglages : taille de la bulle illisible", reason),
            );
        }
      })
      .finally(() => {
        pending.current -= 1;
      });
  }, []);
  return { size, change };
}

export function CameraPane({
  camera,
  borderPalette,
  onChange,
  onCommit,
  onReset,
}: CameraPaneProps) {
  const choices = useCameraChoices();
  const bubbleSize = useBubbleSize();
  return (
    <>
      <CameraSection
        cameras={choices.cameras}
        isLoaded={choices.isLoaded}
        chosen={choices.chosen}
        shape={camera.shape}
        portraitRatio={camera.portrait_ratio}
        shadow={camera.shadow}
        stickToEdge={camera.stick_to_edge}
        borderWidth={camera.border_width}
        borderColor={camera.border_color}
        cornerPercent={camera.corner_percent}
        borderPalette={borderPalette}
        size={bubbleSize.size}
        onSizeChange={bubbleSize.change}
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
