// Le panneau de l'icône : le préréglage actif en tête, l'interrupteur des effets, « Enregistrer » ou
// « Arrêter », « Pause » pendant un enregistrement, « Afficher la frappe », « Son du PC »,
// « Sous-titres », « Micro », « Bulle caméra », « Réglages » puis « Quitter » en bas. Tout se pilote au clavier : Tab suit
// l'ordre de lecture, Espace ou Entrée active (boutons et interrupteurs natifs).
// Aucun état métier ici : le cœur envoie un instantané à chaque changement (raccourci, barre,
// menu ou panneau) et la page l'affiche ; chaque geste est une demande au cœur. La page mesure
// son contenu et demande sa hauteur au cœur : le panneau n'a pas de hauteur fixe.
// Fenêtre de contrôle : le cœur la protège de la capture avant de la montrer, et la ferme lui-même
// quand elle perd le focus ou au second clic sur l'icône ; Échap la ferme d'ici.

import { type RefObject, useEffect, useRef, useState } from "react";
import { MIC_LABEL_ID } from "@/features/panel/ui/composites/mic-select";
import { MicLevel } from "@/features/panel/ui/containers/mic-level";
import { PanelToggles } from "@/features/panel/ui/sections/panel-toggles";
import {
  chooseMicrophone,
  closePanel,
  fetchPanelPreset,
  fetchPanelSnapshot,
  listenPanelState,
  type PanelAction,
  type PanelSnapshot,
  quitFromPanel,
  resizePanel,
  sendPanelAction,
} from "@/shared/lib/panel-api";
import { notifyWindowReady } from "@/shared/lib/recording-api";
import { Button } from "@/shared/ui/button";
import "@/features/recording/ui/recording.css";

function logFailure(what: string) {
  return (error: unknown) =>
    console.error(`panneau de l'icône : ${what}`, error);
}

function request(action: PanelAction) {
  sendPanelAction(action).catch(logFailure(`action « ${action} » impossible`));
}

function requestMicrophone(microphoneId: string | null) {
  chooseMicrophone(microphoneId).catch(logFailure("choix du micro impossible"));
}

function openSettings() {
  request("open_settings");
}

function quitWouzz() {
  quitFromPanel().catch(logFailure("« Quitter » impossible"));
}

/** Le préréglage actif, lu une fois à l'ouverture. */
function usePanelPreset() {
  const [preset, setPreset] = useState<string | null>(null);

  useEffect(() => {
    let isCancelled = false;
    fetchPanelPreset()
      .then((name) => {
        if (!isCancelled) setPreset(name);
      })
      .catch(logFailure("préréglage introuvable"));
    return () => {
      isCancelled = true;
    };
  }, []);

  return preset;
}

/** L'instantané : lu à l'ouverture, puis suit les événements du cœur. */
function usePanelSnapshot() {
  const [snapshot, setSnapshot] = useState<PanelSnapshot | null>(null);

  useEffect(() => {
    let isCancelled = false;
    let stopListening: (() => void) | undefined;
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

  return snapshot;
}

/** Prévient le cœur quand le contenu est là, et ferme le panneau à Échap. */
function usePanelWindow(isReady: boolean) {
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
}

/** Demande au cœur la hauteur du contenu chaque fois qu'elle change : le panneau se cale dessus. */
function useFitHeight(ref: RefObject<HTMLElement | null>, isReady: boolean) {
  useEffect(() => {
    const element = ref.current;
    if (!isReady || !element) return;
    const observer = new ResizeObserver(() => {
      resizePanel(Math.ceil(element.getBoundingClientRect().height)).catch(
        logFailure("hauteur impossible"),
      );
    });
    observer.observe(element);
    return () => observer.disconnect();
  }, [ref, isReady]);
}

export function Panel() {
  const preset = usePanelPreset();
  const snapshot = usePanelSnapshot();
  const isReady = preset !== null && snapshot !== null;
  const ref = useRef<HTMLElement>(null);
  usePanelWindow(isReady);
  useFitHeight(ref, isReady);
  if (preset === null || snapshot === null) return null;

  return (
    <main ref={ref} className="w-screen p-2">
      <section
        aria-label="Panneau de Wouzz"
        className="flex flex-col justify-start gap-3 rounded-(--rayon-carte) bg-(--surface) p-4 text-(--texte) [box-shadow:var(--ombre-flottante)]"
      >
        <div className="flex flex-col gap-1">
          <p className="text-sm text-(--texte-secondaire)">Préréglage</p>
          <p className="text-lg leading-tight font-semibold">{preset}</p>
        </div>
        <PanelToggles
          snapshot={snapshot}
          onAction={request}
          onChooseMicrophone={requestMicrophone}
          micGauge={<MicLevel labelId={MIC_LABEL_ID} />}
        />
        <Button
          type="button"
          variant="ghost"
          className="h-(--cible) cursor-pointer justify-start px-3 text-sm"
          onClick={openSettings}
        >
          Réglages
        </Button>
        <Button
          type="button"
          variant="ghost"
          className="h-(--cible) cursor-pointer justify-start px-3 text-sm"
          onClick={quitWouzz}
        >
          Quitter
        </Button>
      </section>
    </main>
  );
}
