// La ligne « Micro » du panneau : une liste déroulante, « Micro par défaut de Windows » en tête, et sous
// elle une jauge du niveau du micro choisi. Elle n'a aucun état métier : elle montre le choix reçu du
// cœur et lui demande le changement par `onChoose`.
// Le micro n'est lu qu'au démarrage d'un enregistrement : pendant l'un d'eux, la ligne le dit, et la
// jauge disparaît (le cœur la coupe : le micro est alors pris par l'enregistrement).
// Sans micro branché, la ligne dit « Aucun micro trouvé » ; un micro choisi puis débranché garde son
// nom, marqué « absent », et la voix ira au micro par défaut.

import { type ReactNode, useId } from "react";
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
const NO_MICROPHONE = "Aucun micro trouvé";
const MISSING_NOTE =
  "Introuvable : le micro par défaut de Windows sera utilisé.";
/** Le libellé « Micro » : la jauge (passée en emplacement par le container) le nomme par cet identifiant. */
export const MIC_LABEL_ID = "panel-mic-label";

type MicSelectProps = {
  /** La jauge du niveau, fournie par le container ; affichée seulement hors enregistrement. */
  gauge: ReactNode;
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

type MicOptionsProps = Pick<
  MicSelectProps,
  "microphones" | "isMissing" | "selectedId" | "selectedName"
>;

/** Sans micro branché : la ligne le dit, sans liste ni jauge. */
function NoMicrophoneField() {
  return (
    <div className="flex flex-col gap-1 px-3">
      <span className="text-sm">Micro</span>
      <p className="text-sm text-(--texte-secondaire)">{NO_MICROPHONE}</p>
    </div>
  );
}

/** Les choix de la liste : le défaut de Windows, le micro choisi s'il est absent, puis les micros branchés. */
function MicOptions({
  microphones,
  isMissing,
  selectedId,
  selectedName,
}: MicOptionsProps) {
  return (
    <>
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
    </>
  );
}

type MicDropdownProps = {
  labelId: string;
  /** La note « au prochain enregistrement », reliée à la liste pendant un enregistrement. */
  describedBy: string | undefined;
  options: MicOptionsProps;
  onChoose: (microphoneId: string | null) => void;
};

/** La liste déroulante du micro, nommée par son libellé visible. */
function MicDropdown({
  labelId,
  describedBy,
  options,
  onChoose,
}: MicDropdownProps) {
  return (
    <Select
      value={options.selectedId ?? DEFAULT_VALUE}
      onValueChange={(value) =>
        onChoose(value === DEFAULT_VALUE ? null : value)
      }
    >
      <SelectTrigger aria-labelledby={labelId} aria-describedby={describedBy}>
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <MicOptions {...options} />
      </SelectContent>
    </Select>
  );
}

/** Une note sous la liste, en texte secondaire. */
function MicNote({ id, children }: { id?: string; children: string }) {
  return (
    <p id={id} className="text-xs leading-snug text-(--texte-secondaire)">
      {children}
    </p>
  );
}

export function MicSelect(props: MicSelectProps) {
  const labelId = MIC_LABEL_ID;
  const noteId = useId();
  const hasNoMicrophone = props.isLoaded && props.microphones.length === 0;
  if (hasNoMicrophone) return <NoMicrophoneField />;
  return (
    <div className="flex flex-col gap-1 px-3">
      <span id={labelId} className="text-sm">
        Micro
      </span>
      <MicDropdown
        labelId={labelId}
        describedBy={props.isRecording ? noteId : undefined}
        options={{
          microphones: props.microphones,
          isMissing: props.isMissing,
          selectedId: props.selectedId,
          selectedName: props.selectedName,
        }}
        onChoose={props.onChoose}
      />
      {props.isMissing ? <MicNote>{MISSING_NOTE}</MicNote> : null}
      {props.isRecording ? (
        <MicNote id={noteId}>{NEXT_RECORDING_NOTE}</MicNote>
      ) : (
        props.gauge
      )}
    </div>
  );
}
