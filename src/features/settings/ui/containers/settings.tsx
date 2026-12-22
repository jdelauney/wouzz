// La fenêtre Réglages : une barre latérale à treize rubriques (« Préréglages » en tête), la rubrique ouverte à droite, une ligne
// d'état « Wouzz est actif » en bas. Les réglages de chaque rubrique arrivent avec les tâches
// suivantes (T53 à T56) ; les huit rubriques sont réglables : « Anneau », « Effets de clic »,
// « Affichage des touches », « Projecteur », « Zoom », « Annotations », « Bulle caméra » (caméra et forme),
// « Sous-titres », « Prompteur » (préférences partagées avec la fenêtre du prompteur)
// et « Enregistrement » (dossier des vidéos) ; « Raccourcis » (US-018) attribue un raccourci à chaque action ;
// « À propos » (US-041) montre la version installée et vérifie les mises à jour.
// Chaque valeur du curseur est envoyée au cœur (l'effet suit en direct) ; le fichier n'est écrit qu'à la
// fin du geste (relâchement, clic sur une pastille, « Rétablir »).
// Pendant un enregistrement, la page ne propose aucun réglage : « Arrêtez l'enregistrement pour
// régler les effets » (le cœur ferme aussi les Réglages quand un enregistrement démarre).
// Fenêtre de contrôle : le cœur la protège de la capture avant de la montrer ; Échap la ferme.

import { type ReactNode, useEffect, useState } from "react";
import {
  CATEGORIES,
  type Category,
  type CategoryId,
} from "@/features/settings/ui/categories";
import { SettingsSidebar } from "@/features/settings/ui/composites/settings-sidebar";
import { SettingsTitleBar } from "@/features/settings/ui/composites/settings-title-bar";
import { AboutPane } from "@/features/settings/ui/containers/about-pane";
import { CameraPane } from "@/features/settings/ui/containers/camera-pane";
import { CaptionsPane } from "@/features/settings/ui/containers/captions-pane";
import { flushPendingWrites } from "@/features/settings/ui/containers/pending-writes";
import { PresetsPane } from "@/features/settings/ui/containers/presets-pane";
import { PrompterPane } from "@/features/settings/ui/containers/prompter-pane";
import { RecordingPane } from "@/features/settings/ui/containers/recording-pane";
import { ShortcutsPane } from "@/features/settings/ui/containers/shortcuts-pane";
import { useAppearance } from "@/features/settings/ui/containers/use-appearance";
import { AnnotationsSection } from "@/features/settings/ui/sections/annotations-section";
import { ClicksSection } from "@/features/settings/ui/sections/clicks-section";
import { KeysSection } from "@/features/settings/ui/sections/keys-section";
import { RingSection } from "@/features/settings/ui/sections/ring-section";
import { SpotlightSection } from "@/features/settings/ui/sections/spotlight-section";
import { ZoomSection } from "@/features/settings/ui/sections/zoom-section";
import { notifyWindowReady } from "@/shared/lib/recording-api";
import {
  type AppearanceView,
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

/** Ferme les Réglages, après avoir envoyé ce qu'une rubrique garde encore en attente. */
function close() {
  const closeNow = () =>
    closeSettings().catch(logFailure("fermeture impossible"));
  const pending = flushPendingWrites();
  if (pending) pending.finally(closeNow);
  else closeNow();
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

type AppearanceApi = ReturnType<typeof useAppearance>;

/** Le rendu d'une rubrique : rien tant que les réglages ne sont pas lus (sauf « Enregistrement »). */
type PaneRender = (
  view: AppearanceView | null,
  api: AppearanceApi,
) => ReactNode;

/** Chaque rubrique et son rendu : une table, plutôt qu'une suite de conditions sur l'identifiant. */
const PANES: Record<CategoryId, PaneRender> = {
  presets: () => <PresetsPane />,
  ring: (view, api) =>
    view && (
      <RingSection
        ring={view.appearance.ring}
        palette={view.palette}
        onChange={api.change}
        onCommit={api.commit}
        onReset={() => api.reset("ring")}
      />
    ),
  clicks: (view, api) =>
    view && (
      <ClicksSection
        clicks={view.appearance.clicks}
        palette={view.palette}
        onChange={api.change}
        onCommit={api.commit}
        onReset={() => api.reset("clicks")}
      />
    ),
  keys: (view, api) =>
    view && (
      <KeysSection
        keys={view.appearance.keys}
        onChange={api.change}
        onCommit={api.commit}
        onReset={() => api.reset("keys")}
      />
    ),
  spotlight: (view, api) =>
    view && (
      <SpotlightSection
        spotlight={view.appearance.spotlight}
        onChange={api.change}
        onCommit={api.commit}
        onReset={() => api.reset("spotlight")}
      />
    ),
  zoom: (view, api) =>
    view && (
      <ZoomSection
        zoom={view.appearance.zoom}
        onChange={api.change}
        onCommit={api.commit}
        onReset={() => api.reset("zoom")}
      />
    ),
  annotations: (view, api) =>
    view && (
      <AnnotationsSection
        annotations={view.appearance.annotations}
        palette={view.palette}
        onChange={api.change}
        onCommit={api.commit}
        onReset={() => api.reset("annotations")}
      />
    ),
  camera: (view, api) =>
    view && (
      <CameraPane
        camera={view.appearance.camera}
        borderPalette={view.border_palette}
        onChange={api.change}
        onCommit={api.commit}
        onReset={() => api.reset("camera")}
      />
    ),
  captions: (view) => view && <CaptionsPane palette={view.palette} />,
  prompter: () => <PrompterPane />,
  recording: (_view, api) => (
    <RecordingPane onReset={() => api.reset("recording")} />
  ),
  shortcuts: () => <ShortcutsPane />,
  about: () => <AboutPane />,
};

type PaneContentProps = {
  category: Category;
  isRecording: boolean;
  appearance: AppearanceApi;
};

/** Le titre de la rubrique ouverte et ses réglages, ou le message quand un enregistrement est en cours. */
function PaneContent({ category, isRecording, appearance }: PaneContentProps) {
  if (isRecording) {
    return (
      <p role="status" className="text-sm text-(--texte-secondaire)">
        {RECORDING_MESSAGE}
      </p>
    );
  }
  return (
    <>
      <h1 className="mb-6 text-lg font-semibold">{category.title}</h1>
      {PANES[category.id](appearance.view, appearance)}
      {appearance.problem && (
        <p role="alert" className="mt-4 text-sm text-(--erreur)">
          {appearance.problem}
        </p>
      )}
    </>
  );
}

type SettingsBodyProps = {
  selectedId: CategoryId;
  isRecording: boolean;
  appearance: AppearanceApi;
  onSelect: (id: CategoryId) => void;
};

/** La barre latérale et la rubrique ouverte à droite. */
function SettingsBody({
  selectedId,
  isRecording,
  appearance,
  onSelect,
}: SettingsBodyProps) {
  const selected =
    CATEGORIES.find((category) => category.id === selectedId) ?? CATEGORIES[0];
  return (
    <div className="grid min-h-0 grid-cols-[14rem_minmax(0,1fr)] grid-rows-[minmax(0,1fr)]">
      <SettingsSidebar
        categories={CATEGORIES}
        selectedId={selected.id}
        onSelect={onSelect}
      />
      <main className="overflow-y-auto p-6">
        <PaneContent
          category={selected}
          isRecording={isRecording}
          appearance={appearance}
        />
      </main>
    </div>
  );
}

/** La ligne d'état en bas : Wouzz est actif. */
function SettingsFooter() {
  return (
    <footer className="flex h-9 items-center gap-2 border-t border-(--filet) bg-(--surface) px-4 text-xs text-(--texte-secondaire)">
      <span aria-hidden="true" className="size-2 rounded-full bg-(--succes)" />
      <span>{STATUS_LINE}</span>
    </footer>
  );
}

export function Settings() {
  const state = useSettingsState();
  const appearance = useAppearance();
  const [selectedId, setSelectedId] = useState<CategoryId>(CATEGORIES[0].id);
  useSettingsWindow(state !== null);
  if (state === null) return null;

  return (
    <div
      role="dialog"
      aria-modal="true"
      aria-label="Réglages"
      className="grid h-screen w-screen grid-rows-[auto_minmax(0,1fr)_auto] overflow-hidden rounded-(--rayon-carte) border border-(--filet) bg-(--fond) text-(--texte)"
    >
      <SettingsTitleBar onClose={close} />
      <SettingsBody
        selectedId={selectedId}
        isRecording={state.isRecording}
        appearance={appearance}
        onSelect={setSelectedId}
      />
      <SettingsFooter />
    </div>
  );
}
