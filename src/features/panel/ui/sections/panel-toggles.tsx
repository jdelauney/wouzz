// Les interrupteurs et boutons du panneau, sous le préréglage, dans l'ordre de lecture : « Effets »,
// « Enregistrer » ou « Arrêter », « Son du PC », « Sous-titres », « Micro », puis « Pause » pendant un enregistrement.
// Les effets (« Anneau » à « Bulle caméra », « Afficher la frappe » sous « Affichage des touches ») suivent
// « Effets ». Présentation seule : chaque geste remonte par `onAction`, et le container l'envoie au cœur.

import type { ReactNode } from "react";
import { MicSelect } from "@/features/panel/ui/composites/mic-select";
import { PanelRow } from "@/features/panel/ui/composites/panel-row";
import {
  PauseButton,
  RecordButton,
} from "@/features/panel/ui/composites/recording-buttons";
import type { PanelAction, PanelSnapshot } from "@/shared/lib/panel-api";

// Wouzz masque les champs de mot de passe qu'il reconnaît, pas ceux d'un terminal ou d'un bureau
// à distance : le créateur doit le savoir avant d'afficher la frappe.
const TYPING_WARNING =
  "Coupez avant un mot de passe hors navigateur (terminal, bureau à distance, VM)";

// Groupe d'interrupteurs grisés par leur fieldset désactivé : libellé et aide prennent la couleur désactivée.
const GRISABLE_GROUP =
  "flex min-w-0 flex-col gap-1 [&:disabled_span]:text-(--desactive-texte) [&:disabled_p]:text-(--desactive-texte)";

type TogglesProps = {
  snapshot: PanelSnapshot;
  onAction: (action: PanelAction) => void;
};

type PanelTogglesProps = TogglesProps & {
  onChooseMicrophone: (microphoneId: string | null) => void;
  /** La jauge du micro, branchée par le container. */
  micGauge: ReactNode;
};

/** Le groupe sous le préréglage : l'effet, l'enregistrement, les autres interrupteurs, puis la pause. */
export function PanelToggles({
  snapshot,
  onAction,
  onChooseMicrophone,
  micGauge,
}: PanelTogglesProps) {
  return (
    <div className="flex flex-col gap-3">
      <div className="flex flex-col gap-1">
        <PanelRow
          label="Effets"
          isChecked={snapshot.effectsActive}
          onToggle={() => onAction("toggle_effects")}
        />
        <EffectToggles snapshot={snapshot} onAction={onAction} />
      </div>
      <RecordButton
        isRecording={snapshot.isRecording}
        onToggleRecording={() => onAction("toggle_recording")}
      />
      <OptionToggles snapshot={snapshot} onAction={onAction} />
      <MicSelect
        microphones={snapshot.microphones}
        isLoaded={snapshot.microphonesLoaded}
        selectedId={snapshot.microphoneId}
        selectedName={snapshot.microphoneName}
        isMissing={snapshot.microphoneMissing}
        isRecording={snapshot.isRecording}
        onChoose={onChooseMicrophone}
        gauge={micGauge}
      />
      {snapshot.isRecording ? (
        <PauseButton
          isPaused={snapshot.isPaused}
          onTogglePause={() => onAction("toggle_pause")}
        />
      ) : null}
    </div>
  );
}

/** Un interrupteur par effet, sous le général : grisés (désactivés) quand le général est coupé, sur leur position. */
function EffectToggles({ snapshot, onAction }: TogglesProps) {
  // (PanelRow n'a pas de propriété « disabled » : le fieldset désactive ses interrupteurs.)
  // « Afficher la frappe » n'est dans aucun fieldset désactivable : elle reste cliquable.
  return (
    <>
      <fieldset disabled={!snapshot.effectsActive} className={GRISABLE_GROUP}>
        <PanelRow
          label="Anneau"
          isChecked={snapshot.ringEnabled}
          onToggle={() => onAction("toggle_ring")}
        />
        <PanelRow
          label="Effets de clic"
          isChecked={snapshot.clickEffectsEnabled}
          onToggle={() => onAction("toggle_click_effects")}
        />
        <PanelRow
          label="Affichage des touches"
          isChecked={snapshot.keyDisplayEnabled}
          onToggle={() => onAction("toggle_key_display")}
        />
      </fieldset>
      <TypingToggle snapshot={snapshot} onAction={onAction} />
      <fieldset disabled={!snapshot.effectsActive} className={GRISABLE_GROUP}>
        <PanelRow
          label="Projecteur"
          isChecked={snapshot.spotlightEnabled}
          onToggle={() => onAction("toggle_spotlight")}
        />
        <CameraToggle snapshot={snapshot} onAction={onAction} />
      </fieldset>
    </>
  );
}

/** « Afficher la frappe », sous « Affichage des touches » : jamais grisée, même général ou touches coupés. */
function TypingToggle({ snapshot, onAction }: TogglesProps) {
  // Coupée, elle évite qu'un texte tapé réapparaisse quand le général ou les touches reviennent par raccourci.
  // Elle n'a d'effet que si les touches sont affichées.
  return (
    <PanelRow
      label="Afficher la frappe"
      help={TYPING_WARNING}
      isChecked={snapshot.typingEnabled}
      onToggle={() => onAction("toggle_typing")}
    />
  );
}

/** Les interrupteurs du son du PC et des sous-titres. */
function OptionToggles({ snapshot, onAction }: TogglesProps) {
  const soundLabel = snapshot.isRecording
    ? "Son du PC (au prochain enregistrement)"
    : "Son du PC";
  return (
    <div className="flex flex-col gap-1">
      <PanelRow
        label={soundLabel}
        isChecked={snapshot.systemSoundEnabled}
        onToggle={() => onAction("toggle_system_sound")}
      />
      <PanelRow
        label="Sous-titres"
        isChecked={snapshot.captionsEnabled}
        onToggle={() => onAction("toggle_captions")}
      />
    </div>
  );
}

/** La ligne « Bulle caméra » : grisée avec les autres effets, et aussi pendant son ouverture ou sa fermeture. */
function CameraToggle({ snapshot, onAction }: TogglesProps) {
  // Un second clic pendant l'ouverture n'y fait rien.
  // (PanelRow n'a pas de propriété « disabled » : le fieldset désactive son interrupteur.)
  return (
    <fieldset disabled={snapshot.cameraBusy} className="min-w-0">
      <PanelRow
        label="Bulle caméra"
        isChecked={snapshot.cameraEnabled}
        onToggle={() => onAction("toggle_camera_bubble")}
      />
    </fieldset>
  );
}
