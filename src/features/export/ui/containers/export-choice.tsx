// La fenêtre « export-choice » : le profil d'export et, quand elle existe, la version sous-titrée ; sans
// outil d'export, l'annonce de son téléchargement puis son avancement.
// Fenêtre de contrôle : le cœur la protège de la capture avant de la montrer (jamais dans une vidéo).
// Échap vaut « Annuler » : rien n'est exporté.

import { useCallback, useEffect, useState } from "react";
import {
  answerExportChoice,
  type ExportChoice,
  type ExportChoiceState,
  type ExportSource,
  type ExportToolState,
  fetchExportChoice,
  listenExportToolState,
  openExportToolSources,
  startExportToolDownload,
} from "@/shared/lib/export-api";
import { notifyWindowReady } from "@/shared/lib/recording-api";
import { ExportChoiceDialog } from "../composites/export-choice-dialog";
import { ExportToolDialog } from "../composites/export-tool-dialog";

const SEARCH_NOTICE_DELAY = 300;
const UNKNOWN_FAILURE =
  "Le choix n'a pas pu être envoyé. Fermez la fenêtre, puis réessayez.";

function logFailure(what: string) {
  return (error: unknown) => console.error(`choix du profil : ${what}`, error);
}

// Lit les profils auprès du cœur, puis le prévient : il montre la fenêtre une fois la liste affichée.
function useChoiceState(onLoaded: (state: ExportChoiceState) => void) {
  const [state, setState] = useState<ExportChoiceState | null>(null);

  useEffect(() => {
    let isCancelled = false;
    fetchExportChoice()
      .then((fetched) => {
        if (isCancelled || fetched === null) return;
        onLoaded(fetched);
        setState(fetched);
      })
      .catch(logFailure("profils introuvables"));
    return () => {
      isCancelled = true;
    };
  }, [onLoaded]);

  useEffect(() => {
    if (state === null) return;
    notifyWindowReady().catch(logFailure("le cœur n'a pas été prévenu"));
  }, [state]);

  return state;
}

// L'étape de l'outil : écoutée dès l'ouverture, avant tout clic, pour ne manquer aucun changement.
// L'état lu avec les profils sert de départ.
function useToolState(initial: ExportToolState | null) {
  const [tool, setTool] = useState<ExportToolState | null>(null);

  useEffect(() => {
    let isCancelled = false;
    let stopListening: (() => void) | undefined;
    listenExportToolState(setTool)
      .then((stop) => {
        if (isCancelled) return stop();
        stopListening = stop;
      })
      .catch(logFailure("étapes du téléchargement illisibles"));
    return () => {
      isCancelled = true;
      stopListening?.();
    };
  }, []);

  return tool ?? initial;
}

// Les actions propres à l'annonce de l'outil ; un lien qui ne s'ouvre pas le dit dans la carte.
function useToolActions() {
  const [sourcesError, setSourcesError] = useState<string | null>(null);

  const download = useCallback(() => {
    startExportToolDownload().catch(logFailure("lancement impossible"));
  }, []);

  const openSources = useCallback(() => {
    setSourcesError(null);
    openExportToolSources().catch((failure) => {
      logFailure("sources non ouvertes")(failure);
      setSourcesError(typeof failure === "string" ? failure : null);
    });
  }, []);

  return { sourcesError, download, openSources };
}

// Envoie la réponse une seule fois ; refusée, elle laisse la fenêtre ouverte avec le message du cœur.
function useChoiceAnswer() {
  const [isAnswering, setIsAnswering] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const answer = useCallback((choice: ExportChoice | null) => {
    setIsAnswering(true);
    answerExportChoice(choice).catch((failure) => {
      logFailure("réponse impossible")(failure);
      setError(typeof failure === "string" ? failure : UNKNOWN_FAILURE);
      setIsAnswering(false);
    });
  }, []);

  return { isAnswering, error, answer };
}

// Vrai seulement quand `isActive` dure : une attente très courte ne fait rien clignoter.
function useLasting(isActive: boolean, delay: number) {
  const [isLasting, setIsLasting] = useState(false);

  useEffect(() => {
    if (!isActive) return;
    const timer = setTimeout(() => setIsLasting(true), delay);
    return () => {
      clearTimeout(timer);
      setIsLasting(false);
    };
  }, [isActive, delay]);

  return isLasting;
}

export function ExportChoiceWindow() {
  const [profile, setProfile] = useState("");
  const [source, setSource] = useState<ExportSource>("original");
  const state = useChoiceState(
    useCallback((loaded) => setProfile(loaded.selected), []),
  );
  const { isAnswering, error, answer } = useChoiceAnswer();
  const tool = useToolState(state?.tool ?? null);
  const toolActions = useToolActions();
  // Après « Exporter », le cœur cherche l'outil ; un « Annuler » n'a rien à annoncer.
  const [isSent, setIsSent] = useState(false);
  const isSearchShown = useLasting(isSent && isAnswering, SEARCH_NOTICE_DELAY);

  // « Annuler » reste possible après « Exporter » : pendant la recherche de l'outil, puis son étape.
  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") answer(null);
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [answer]);

  if (state === null) return null;

  if (tool !== null) {
    return (
      <main className="grid h-screen w-screen place-items-center">
        <ExportToolDialog
          tool={tool}
          sourcesError={toolActions.sourcesError}
          onDownload={toolActions.download}
          onOpenSources={toolActions.openSources}
          onCancel={() => answer(null)}
        />
      </main>
    );
  }

  return (
    <main className="grid h-screen w-screen place-items-center">
      <ExportChoiceDialog
        profiles={state.profiles}
        selectedId={profile}
        onSelectProfile={setProfile}
        source={source}
        hasSubtitled={state.hasSubtitled}
        onSelectSource={setSource}
        isAnswering={isAnswering}
        isSearchShown={isSearchShown}
        error={error}
        onExport={() => {
          setIsSent(true);
          answer({ profile, source });
        }}
        onCancel={() => answer(null)}
      />
    </main>
  );
}
