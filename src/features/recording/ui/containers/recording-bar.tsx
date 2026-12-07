import { useEffect, useState } from "react";
import {
  listenRecordingStarted,
  listenSystemSoundState,
  listenVoiceState,
  notifyWindowReady,
  requestStopRecording,
} from "@/shared/lib/recording-api";
import { RecordingPill } from "../composites/recording-pill";

const TICK_MILLISECONDS = 250;

/** Secondes écoulées depuis `startedAt` (millisecondes depuis 1970), remises à jour en continu. */
function useElapsedSeconds(startedAt: number | null): number {
  const [now, setNow] = useState(() => Date.now());
  useEffect(() => {
    if (startedAt === null) return;
    setNow(Date.now());
    const timer = setInterval(() => setNow(Date.now()), TICK_MILLISECONDS);
    return () => clearInterval(timer);
  }, [startedAt]);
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
  const elapsedSeconds = useElapsedSeconds(startedAt);

  useEffect(() => {
    let isCancelled = false;
    let unlisteners: Array<() => void> = [];
    // Les écouteurs se posent avant de prévenir le cœur : il ne montre la barre (et n'envoie le
    // départ ni l'état de la voix) qu'ensuite, donc rien n'est manqué.
    Promise.all([
      listenRecordingStarted(setStartedAt),
      listenVoiceState(setHasVoice),
      listenSystemSoundState(setHasSystemSound),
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

  const stop = () => {
    setIsStopping(true);
    requestStopRecording().catch((error) => {
      console.error("barre d'enregistrement : arrêt impossible", error);
      setIsStopping(false);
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
        isStopping={isStopping}
        onStop={stop}
      />
    </main>
  );
}
