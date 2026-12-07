// La fenêtre Réglages : une barre latérale à huit rubriques, la rubrique ouverte à droite, une ligne
// d'état « Wouzz est actif » en bas. Les réglages de chaque rubrique arrivent avec les tâches
// suivantes (T53 à T56) ; les huit rubriques sont réglables : « Anneau », « Effets de clic »,
// « Affichage des touches », « Projecteur », « Zoom », « Annotations », « Bulle caméra » (caméra et forme)
// et « Enregistrement » (dossier des vidéos).
// Chaque valeur du curseur est envoyée au cœur (l'effet suit en direct) ; le fichier n'est écrit qu'à la
// fin du geste (relâchement, clic sur une pastille, « Rétablir »).
// Pendant un enregistrement, la page ne propose aucun réglage : « Arrêtez l'enregistrement pour
// régler les effets » (le cœur ferme aussi les Réglages quand un enregistrement démarre).
// Fenêtre de contrôle : le cœur la protège de la capture avant de la montrer ; Échap la ferme.

import { useEffect, useState } from "react";
import { CATEGORIES, type CategoryId } from "@/features/settings/ui/categories";
import { SettingsSidebar } from "@/features/settings/ui/composites/settings-sidebar";
import { SettingsTitleBar } from "@/features/settings/ui/composites/settings-title-bar";
import { CameraPane } from "@/features/settings/ui/containers/camera-pane";
import { RecordingPane } from "@/features/settings/ui/containers/recording-pane";
import { useAppearance } from "@/features/settings/ui/containers/use-appearance";
import { AnnotationsSection } from "@/features/settings/ui/sections/annotations-section";
import { ClicksSection } from "@/features/settings/ui/sections/clicks-section";
import { KeysSection } from "@/features/settings/ui/sections/keys-section";
import { RingSection } from "@/features/settings/ui/sections/ring-section";
import { SpotlightSection } from "@/features/settings/ui/sections/spotlight-section";
import { ZoomSection } from "@/features/settings/ui/sections/zoom-section";
import { notifyWindowReady } from "@/shared/lib/recording-api";
import {
  closeSettings,
  fetchSettingsState,
  listenSettingsState,
  type SettingsState,
} from "@/shared/lib/settings-api";
import "@/features/recording/ui/recording.css";

const RECORDING_MESSAGE = "Arrêtez l'enregistrement pour régler les effets";
const STATUS_LINE = "Wouzz est actif";

function logFailure(what: string) {
  return (error: unknown) => console.error(`réglages : ${what}`, error);
}

function close() {
  closeSettings().catch(logFailure("fermeture impossible"));
}

/** L'état : lu à l'ouverture, puis suit les événements du cœur. */
function useSettingsState() {
  const [state, setState] = useState<SettingsState | null>(null);

  useEffect(() => {
    let isCancelled = false;
    let stopListening: (() => void) | undefined;
    // L'écoute d'abord, la lecture ensuite : aucun changement ne passe entre les deux.
    listenSettingsState((next) => {
      if (!isCancelled) setState(next);
    })
      .then((stop) => {
        if (isCancelled) return stop();
        stopListening = stop;
        return fetchSettingsState().then((first) => {
          if (!isCancelled) setState((current) => current ?? first);
        });
      })
      .catch(logFailure("état introuvable"));
    return () => {
      isCancelled = true;
      stopListening?.();
    };
  }, []);

  return state;
}

/** Prévient le cœur quand le contenu est là (il montre alors la fenêtre), et ferme à Échap. */
function useSettingsWindow(isReady: boolean) {
  useEffect(() => {
    if (!isReady) return;
    notifyWindowReady().catch(logFailure("le cœur n'a pas été prévenu"));
  }, [isReady]);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") close();
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, []);
}

export function Settings() {
  const state = useSettingsState();
  const appearance = useAppearance();
  const [selectedId, setSelectedId] = useState<CategoryId>(CATEGORIES[0].id);
  useSettingsWindow(state !== null);
  if (state === null) return null;

  const selected =
    CATEGORIES.find((category) => category.id === selectedId) ?? CATEGORIES[0];
  return (
    <div
      role="dialog"
      aria-modal="true"
      aria-label="Réglages"
      className="grid h-screen w-screen grid-rows-[auto_minmax(0,1fr)_auto] overflow-hidden rounded-(--rayon-carte) border border-(--filet) bg-(--fond) text-(--texte)"
    >
      <SettingsTitleBar onClose={close} />
      <div className="grid min-h-0 grid-cols-[14rem_minmax(0,1fr)]">
        <SettingsSidebar
          categories={CATEGORIES}
          selectedId={selected.id}
          onSelect={setSelectedId}
        />
        <main className="overflow-y-auto p-6">
          {state.isRecording ? (
            <p role="status" className="text-sm text-(--texte-secondaire)">
              {RECORDING_MESSAGE}
            </p>
          ) : (
            <>
              <h1 className="mb-6 text-lg font-semibold">{selected.title}</h1>
              {selected.id === "ring" && appearance.view && (
                <RingSection
                  ring={appearance.view.appearance.ring}
                  palette={appearance.view.palette}
                  onChange={appearance.change}
                  onCommit={appearance.commit}
                  onReset={() => appearance.reset("ring")}
                />
              )}
              {selected.id === "clicks" && appearance.view && (
                <ClicksSection
                  clicks={appearance.view.appearance.clicks}
                  palette={appearance.view.palette}
                  onChange={appearance.change}
                  onCommit={appearance.commit}
                  onReset={() => appearance.reset("clicks")}
                />
              )}
              {selected.id === "keys" && appearance.view && (
                <KeysSection
                  keys={appearance.view.appearance.keys}
                  onChange={appearance.change}
                  onCommit={appearance.commit}
                  onReset={() => appearance.reset("keys")}
                />
              )}
              {selected.id === "spotlight" && appearance.view && (
                <SpotlightSection
                  spotlight={appearance.view.appearance.spotlight}
                  onChange={appearance.change}
                  onCommit={appearance.commit}
                  onReset={() => appearance.reset("spotlight")}
                />
              )}
              {selected.id === "zoom" && appearance.view && (
                <ZoomSection
                  zoom={appearance.view.appearance.zoom}
                  onChange={appearance.change}
                  onCommit={appearance.commit}
                  onReset={() => appearance.reset("zoom")}
                />
              )}
              {selected.id === "annotations" && appearance.view && (
                <AnnotationsSection
                  annotations={appearance.view.appearance.annotations}
                  palette={appearance.view.palette}
                  onChange={appearance.change}
                  onCommit={appearance.commit}
                  onReset={() => appearance.reset("annotations")}
                />
              )}
              {selected.id === "camera" && appearance.view && (
                <CameraPane
                  camera={appearance.view.appearance.camera}
                  onChange={appearance.change}
                  onCommit={appearance.commit}
                  onReset={() => appearance.reset("camera")}
                />
              )}
              {selected.id === "recording" && (
                <RecordingPane onReset={() => appearance.reset("recording")} />
              )}
              {appearance.problem && (
                <p role="alert" className="mt-4 text-sm text-(--erreur)">
                  {appearance.problem}
                </p>
              )}
            </>
          )}
        </main>
      </div>
      <footer className="flex h-9 items-center gap-2 border-t border-(--filet) bg-(--surface) px-4 text-xs text-(--texte-secondaire)">
        <span
          aria-hidden="true"
          className="size-2 rounded-full bg-(--succes)"
        />
        <span>{STATUS_LINE}</span>
      </footer>
    </div>
  );
}
