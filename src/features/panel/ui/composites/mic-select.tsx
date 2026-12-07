// La ligne « Micro » du panneau : une liste déroulante, « Micro par défaut de Windows » en tête, et sous
// elle une jauge du niveau du micro choisi. Elle n'a aucun état métier : elle montre le choix reçu du
// cœur et lui demande le changement par `onChoose`.
// Le micro n'est lu qu'au démarrage d'un enregistrement : pendant l'un d'eux, la ligne le dit, et la
// jauge disparaît (le cœur la coupe : le micro est alors pris par l'enregistrement).
// Sans micro branché, la ligne dit « Aucun micro trouvé » ; un micro choisi puis débranché garde son
// nom, marqué « absent », et la voix ira au micro par défaut.

import { useEffect, useId, useState } from "react";
import { listenMicLevel, type MicrophoneEntry } from "@/shared/lib/panel-api";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/shared/ui/select";

const DEFAULT_LABEL = "Micro par défaut de Windows";
// Radix refuse une valeur vide pour un élément : le défaut a sa valeur de liste, traduite en `null` pour le cœur.
const DEFAULT_VALUE = "__default__";
const NEXT_RECORDING_NOTE = "au prochain enregistrement";
const NO_MICROPHONE = "Aucun micro trouvé";
const MISSING_NOTE =
  "Introuvable : le micro par défaut de Windows sera utilisé.";

type MicSelectProps = {
  microphones: MicrophoneEntry[];
  /** La liste a été lue : avant, une liste vide n'est pas « aucun micro ». */
  isLoaded: boolean;
  /** L'identifiant du micro choisi ; `null` : le micro par défaut de Windows. */
  selectedId: string | null;
  /** Le nom du micro choisi, gardé même s'il est débranché. */
  selectedName: string | null;
  /** Le micro choisi n'est plus branché. */
  isMissing: boolean;
  isRecording: boolean;
  onChoose: (microphoneId: string | null) => void;
};

/** Le niveau du micro (0 à 1), reçu par un événement léger du cœur tant que le panneau est ouvert. */
function useMicLevel(): number {
  const [level, setLevel] = useState(0);
  useEffect(() => {
    let isCancelled = false;
    let stopListening: (() => void) | undefined;
    listenMicLevel((next) => {
      if (!isCancelled) setLevel(next);
    })
      .then((stop) => {
        if (isCancelled) return stop();
        stopListening = stop;
      })
      .catch((error) =>
        console.error("panneau de l'icône : niveau du micro illisible", error),
      );
    return () => {
      isCancelled = true;
      stopListening?.();
    };
  }, []);
  return level;
}

/** La jauge : seule cette partie se redessine 20 fois par seconde. */
function MicLevelGauge({ labelId }: { labelId: string }) {
  const level = useMicLevel();
  const percent = Math.round(level * 100);
  return (
    // biome-ignore lint/a11y/useSemanticElements: jauge stylée de la charte, que `<meter>` natif ne permet pas
    <div
      role="meter"
      aria-labelledby={labelId}
      aria-valuemin={0}
      aria-valuemax={100}
      aria-valuenow={percent}
      aria-valuetext={
        percent > 5
          ? "Le micro capte votre voix"
          : "Le micro n'entend rien pour l'instant"
      }
      className="relative h-1.5 overflow-hidden rounded-full bg-(--surface-relevee)"
    >
      <span
        className="absolute inset-0 origin-left bg-(--accent) transition-transform duration-75 ease-linear"
        style={{ transform: `scaleX(${level})` }}
      />
    </div>
  );
}

export function MicSelect({
  microphones,
  isLoaded,
  selectedId,
  selectedName,
  isMissing,
  isRecording,
  onChoose,
}: MicSelectProps) {
  const labelId = useId();
  const noteId = useId();
  const hasNoMicrophone = isLoaded && microphones.length === 0;
  if (hasNoMicrophone) {
    return (
      <div className="flex flex-col gap-1 px-3">
        <span className="text-sm">Micro</span>
        <p className="text-sm text-(--texte-secondaire)">{NO_MICROPHONE}</p>
      </div>
    );
  }
  return (
    <div className="flex flex-col gap-1 px-3">
      <span id={labelId} className="text-sm">
        Micro
      </span>
      <Select
        value={selectedId ?? DEFAULT_VALUE}
        onValueChange={(value) =>
          onChoose(value === DEFAULT_VALUE ? null : value)
        }
      >
        <SelectTrigger
          aria-labelledby={labelId}
          aria-describedby={isRecording ? noteId : undefined}
        >
          <SelectValue />
        </SelectTrigger>
        <SelectContent>
          <SelectItem value={DEFAULT_VALUE}>{DEFAULT_LABEL}</SelectItem>
          {isMissing && selectedId !== null ? (
            // Absent de la liste : sans cette ligne, la valeur choisie s'afficherait vide.
            <SelectItem value={selectedId}>
              {selectedName ?? selectedId} (absent)
            </SelectItem>
          ) : null}
          {microphones.map((microphone) => (
            <SelectItem key={microphone.id} value={microphone.id}>
              {microphone.name}
            </SelectItem>
          ))}
        </SelectContent>
      </Select>
      {isMissing ? (
        <p className="text-xs leading-snug text-(--texte-secondaire)">
          {MISSING_NOTE}
        </p>
      ) : null}
      {isRecording ? (
        <p
          id={noteId}
          className="text-xs leading-snug text-(--texte-secondaire)"
        >
          {NEXT_RECORDING_NOTE}
        </p>
      ) : (
        <MicLevelGauge labelId={labelId} />
      )}
    </div>
  );
}
