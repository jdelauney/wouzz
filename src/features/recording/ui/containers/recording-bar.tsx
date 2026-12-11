import { useEffect, useState } from "react";
import {
  type AnnotationColorChoice,
  chooseAnnotationColor,
  fetchAnnotationColor,
  listenPauseState,
  listenRecordingStarted,
  listenSystemSoundState,
  listenVoiceState,
  notifyWindowReady,
  type PauseState,
  requestPauseRecording,
  requestResumeRecording,
  requestStopRecording,
} from "@/shared/lib/recording-api";
import { useShortcutLabel } from "@/shared/lib/use-shortcut-label";
import { RecordingPill } from "../composites/recording-pill";

const TICK_MILLISECONDS = 250;
/** Avant la réponse du cœur : le raccourci d'origine de « Enregistrer ou arrêter ». */
const RECORD_SHORTCUT_ORIGIN = "Ctrl + Maj + R";

/**
 * Secondes écoulées depuis `startedAt` (millisecondes depuis 1970), remises à jour en continu, sauf
 * en pause : le chrono reste alors à `frozenSeconds`.
 */
function useElapsedSeconds(
  startedAt: number | null,
  frozenSeconds: number | null,
): number {
  const [now, setNow] = useState(() => Date.now());
  useEffect(() => {
    if (startedAt === null || frozenSeconds !== null) return;
    setNow(Date.now());
    const timer = setInterval(() => setNow(Date.now()), TICK_MILLISECONDS);
    return () => clearInterval(timer);
  }, [startedAt, frozenSeconds]);
  if (frozenSeconds !== null) return frozenSeconds;
  return startedAt === null ? 0 : (now - startedAt) / 1000;
}

// Orchestration : attend le départ de la capture (envoyé par le cœur), fait tourner le chrono et
// demande l'arrêt au cœur. Fenêtre de contrôle : protégée de la capture, jamais dans la vidéo.
export function RecordingBar() {
  const [startedAt, setStartedAt] = useState<number | null>(null);
  const [isStopping, setIsStopping] = useState(false);
  // Avec voix tant que le cœur ne dit pas le contraire (il le dit juste après le départ).
  const [hasVoice, setHasVoice] = useState(true);
  // Sans le son du PC tant que le cœur ne dit pas le contraire.
  const [hasSystemSound, setHasSystemSound] = useState(false);
  // Durée enregistrée au moment de la pause ; `null` tant que l'enregistrement tourne.
  const [frozenSeconds, setFrozenSeconds] = useState<number | null>(null);
  const elapsedSeconds = useElapsedSeconds(startedAt, frozenSeconds);
  // Le raccourci réglé dans « Raccourcis », pas celui d'origine.
  const stopShortcut = useShortcutLabel("record", RECORD_SHORTCUT_ORIGIN);

  // La couleur courante des annotations, lue à l'ouverture de la barre ; sans réponse, pas de pastille.
  const [annotationColor, setAnnotationColor] =
    useState<AnnotationColorChoice | null>(null);

  useEffect(() => {
    let isCancelled = false;
    fetchAnnotationColor()
      .then((color) => {
        if (!isCancelled) setAnnotationColor(color);
      })
      .catch((error) => {
        console.error("barre d'enregistrement : couleur illisible", error);
      });
    return () => {
      isCancelled = true;
    };
  }, []);

  useEffect(() => {
    let isCancelled = false;
    let unlisteners: Array<() => void> = [];
    // Les écouteurs se posent avant de prévenir le cœur : il ne montre la barre (et n'envoie le
    // départ ni l'état de la voix) qu'ensuite, donc rien n'est manqué.
    Promise.all([
      listenRecordingStarted(setStartedAt),
      listenVoiceState(setHasVoice),
      listenSystemSoundState(setHasSystemSound),
      // Pause : le chrono se fige. Reprise : il repart de la durée enregistrée, que le cœur donne.
      listenPauseState(({ isPaused, recordedMilliseconds }: PauseState) => {
        if (isPaused) {
          setFrozenSeconds(recordedMilliseconds / 1000);
          return;
        }
        setStartedAt(Date.now() - recordedMilliseconds);
        setFrozenSeconds(null);
      }),
    ])
      .then((stopListeners) => {
        if (isCancelled) {
          for (const stopListening of stopListeners) stopListening();
          return;
        }
        unlisteners = stopListeners;
        return notifyWindowReady();
      })
      .catch((error) => {
        console.error("barre d'enregistrement : démarrage impossible", error);
      });
    return () => {
      isCancelled = true;
      for (const stopListening of unlisteners) stopListening();
    };
  }, []);

  const sendOrReport = (request: () => Promise<void>, action: string) => {
    request().catch((error) => {
      console.error(`barre d'enregistrement : ${action} impossible`, error);
    });
  };

  const stop = () => {
    setIsStopping(true);
    requestStopRecording().catch((error) => {
      console.error("barre d'enregistrement : arrêt impossible", error);
      setIsStopping(false);
    });
  };

  // La pastille ne change qu'une fois le choix accepté et gardé par le cœur : un refus la laisse telle quelle.
  const chooseColor = async (colorId: string) => {
    await chooseAnnotationColor(colorId);
    setAnnotationColor((choice) => {
      const chosen = choice?.palette.find((color) => color.id === colorId);
      return choice && chosen ? { ...choice, current: chosen } : choice;
    });
  };

  // Avant le départ, rien à montrer : la pilule apparaît (avec son animation) quand le cœur
  // montre la fenêtre.
  if (startedAt === null) return null;

  return (
    <main className="flex h-screen w-screen items-start justify-center pt-3">
      <RecordingPill
        elapsedSeconds={elapsedSeconds}
        hasVoice={hasVoice}
        hasSystemSound={hasSystemSound}
        isPaused={frozenSeconds !== null}
        isStopping={isStopping}
        stopShortcut={stopShortcut}
        annotationColor={annotationColor}
        onChooseAnnotationColor={chooseColor}
        onPause={() => sendOrReport(requestPauseRecording, "pause")}
        onResume={() => sendOrReport(requestResumeRecording, "reprise")}
        onStop={stop}
      />
    </main>
  );
}
