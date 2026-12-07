// La ligne « Micro » du panneau : une liste déroulante, « Micro par défaut de Windows » en tête.
// Elle n'a aucun état : elle montre le choix reçu du cœur et lui demande le changement par `onChoose`.
// Le micro n'est lu qu'au démarrage d'un enregistrement : pendant l'un d'eux, la ligne le dit.

import { useId } from "react";
import type { MicrophoneEntry } from "@/shared/lib/panel-api";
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

type MicSelectProps = {
  microphones: MicrophoneEntry[];
  /** L'identifiant du micro choisi ; `null` : le micro par défaut de Windows. */
  selectedId: string | null;
  isRecording: boolean;
  onChoose: (microphoneId: string | null) => void;
};

export function MicSelect({
  microphones,
  selectedId,
  isRecording,
  onChoose,
}: MicSelectProps) {
  const labelId = useId();
  const noteId = useId();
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
          {microphones.map((microphone) => (
            <SelectItem key={microphone.id} value={microphone.id}>
              {microphone.name}
            </SelectItem>
          ))}
        </SelectContent>
      </Select>
      {isRecording ? (
        <p
          id={noteId}
          className="text-xs leading-snug text-(--texte-secondaire)"
        >
          {NEXT_RECORDING_NOTE}
        </p>
      ) : null}
    </div>
  );
}
