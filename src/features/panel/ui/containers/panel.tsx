// Le panneau de l'icône : le préréglage actif en tête, l'interrupteur des effets, « Enregistrer » ou
// « Arrêter », « Pause » pendant un enregistrement, « Afficher la frappe », « Son du PC »,
// « Sous-titres », « Bulle caméra », « Quitter Wouzz » en bas. Tout se pilote au clavier : Tab suit
// l'ordre de lecture, Espace ou Entrée active (boutons et interrupteurs natifs).
// Aucun état métier ici : le cœur envoie un instantané à chaque changement (raccourci, barre,
// menu ou panneau) et la page l'affiche ; chaque geste est une demande au cœur.
// Fenêtre de contrôle : le cœur la protège de la capture avant de la montrer, et la ferme lui-même
// quand elle perd le focus ou au second clic sur l'icône ; Échap la ferme d'ici.

import { useEffect, useState } from "react";
import { PanelRow } from "@/features/panel/ui/composites/panel-row";
import {
  closePanel,
  fetchPanelPreset,
  fetchPanelSnapshot,
  listenPanelState,
  type PanelAction,
  type PanelSnapshot,
  quitFromPanel,
  sendPanelAction,
} from "@/shared/lib/panel-api";
import { notifyWindowReady } from "@/shared/lib/recording-api";
import { Button } from "@/shared/ui/button";
import "@/features/recording/ui/recording.css";

// Wouzz masque les champs de mot de passe qu'il reconnaît, pas ceux d'un terminal ou d'un bureau
// à distance : le créateur doit le savoir avant d'afficher la frappe.
const TYPING_WARNING =
  "Décochez avant un mot de passe hors navigateur (terminal, bureau à distance, VM)";

const ACTION_BUTTON =
  "h-(--cible) w-full cursor-pointer justify-center px-3 text-sm";

function logFailure(what: string) {
  return (error: unknown) =>
    console.error(`panneau de l'icône : ${what}`, error);
}

function request(action: PanelAction) {
  sendPanelAction(action).catch(logFailure(`action « ${action} » impossible`));
}

/** Le préréglage et l'instantané : le second est lu à l'ouverture, puis suit les événements du cœur. */
function usePanelData() {
  const [preset, setPreset] = useState<string | null>(null);
  const [snapshot, setSnapshot] = useState<PanelSnapshot | null>(null);

  useEffect(() => {
    let isCancelled = false;
    let stopListening: (() => void) | undefined;
    fetchPanelPreset()
      .then((name) => {
        if (!isCancelled) setPreset(name);
      })
      .catch(logFailure("préréglage introuvable"));
    // L'écoute d'abord, la lecture ensuite : aucun changement ne passe entre les deux.
    listenPanelState((next) => {
      if (!isCancelled) setSnapshot(next);
    })
      .then((stop) => {
        if (isCancelled) return stop();
        stopListening = stop;
        return fetchPanelSnapshot().then((first) => {
          if (!isCancelled) setSnapshot((current) => current ?? first);
        });
      })
      .catch(logFailure("état introuvable"));
    return () => {
      isCancelled = true;
      stopListening?.();
    };
  }, []);

  return { preset, snapshot };
}

/** « Enregistrer » ou « Arrêter » ; « Pause » ou « Reprendre » seulement pendant un enregistrement. */
function RecordingButtons({ snapshot }: { snapshot: PanelSnapshot }) {
  return (
    <div className="flex flex-col gap-2">
      <Button
        type="button"
        className={`${ACTION_BUTTON} bg-(--accent) text-(--texte-sur-accent) hover:bg-(--accent-survol) active:bg-(--accent-actif)`}
        onClick={() => request("toggle_recording")}
      >
        {snapshot.isRecording ? "Arrêter" : "Enregistrer"}
      </Button>
      {snapshot.isRecording ? (
        <Button
          type="button"
          variant="outline"
          className={ACTION_BUTTON}
          onClick={() => request("toggle_pause")}
        >
          {snapshot.isPaused ? "Reprendre" : "Pause"}
        </Button>
      ) : null}
    </div>
  );
}

export function Panel() {
  const { preset, snapshot } = usePanelData();
  const isReady = preset !== null && snapshot !== null;

  // La fenêtre est préchargée cachée : le cœur est prévenu dès que le contenu est là.
  useEffect(() => {
    if (!isReady) return;
    notifyWindowReady().catch(logFailure("le cœur n'a pas été prévenu"));
  }, [isReady]);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape")
        closePanel().catch(logFailure("fermeture impossible"));
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, []);

  if (preset === null || snapshot === null) return null;

  return (
    <main className="h-screen w-screen p-2">
      <section
        aria-label="Panneau de Wouzz"
        className="flex h-full flex-col justify-between rounded-(--rayon-carte) bg-(--surface) p-4 text-(--texte) [box-shadow:var(--ombre-flottante)]"
      >
        <div className="flex flex-col gap-1">
          <p className="text-sm text-(--texte-secondaire)">Préréglage</p>
          <p className="text-lg leading-tight font-semibold">{preset}</p>
        </div>
        <div className="flex flex-col gap-1">
          <PanelRow
            label="Effets"
            isChecked={snapshot.effectsActive}
            onToggle={() => request("toggle_effects")}
          />
          <PanelRow
            label="Afficher la frappe"
            help={TYPING_WARNING}
            isChecked={snapshot.typingEnabled}
            onToggle={() => request("toggle_typing")}
          />
          <PanelRow
            label={
              snapshot.isRecording
                ? "Son du PC (au prochain enregistrement)"
                : "Son du PC"
            }
            isChecked={snapshot.systemSoundEnabled}
            onToggle={() => request("toggle_system_sound")}
          />
          <PanelRow
            label="Sous-titres"
            isChecked={snapshot.captionsEnabled}
            onToggle={() => request("toggle_captions")}
          />
          <PanelRow
            label="Bulle caméra"
            isChecked={snapshot.cameraChecked}
            onToggle={() => request("toggle_camera_bubble")}
          />
        </div>
        <RecordingButtons snapshot={snapshot} />
        <Button
          type="button"
          variant="ghost"
          className="h-(--cible) cursor-pointer justify-start px-3 text-sm"
          onClick={() =>
            quitFromPanel().catch(logFailure("« Quitter » impossible"))
          }
        >
          Quitter Wouzz
        </Button>
      </section>
    </main>
  );
}
