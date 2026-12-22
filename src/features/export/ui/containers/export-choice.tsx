// La fenêtre « export-choice » : le profil d'export et, quand elle existe, la version sous-titrée.
// Fenêtre de contrôle : le cœur la protège de la capture avant de la montrer (jamais dans une vidéo).
// Échap vaut « Annuler » : rien n'est exporté.

import { useCallback, useEffect, useState } from "react";
import {
  answerExportChoice,
  type ExportChoice,
  type ExportChoiceState,
  type ExportSource,
  fetchExportChoice,
} from "@/shared/lib/export-api";
import { notifyWindowReady } from "@/shared/lib/recording-api";
import { ExportChoiceDialog } from "../composites/export-choice-dialog";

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

export function ExportChoiceWindow() {
  const [profile, setProfile] = useState("");
  const [source, setSource] = useState<ExportSource>("original");
  const state = useChoiceState(
    useCallback((loaded) => setProfile(loaded.selected), []),
  );
  const { isAnswering, error, answer } = useChoiceAnswer();

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape" && !isAnswering) answer(null);
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [answer, isAnswering]);

  if (state === null) return null;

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
        error={error}
        onExport={() => answer({ profile, source })}
        onCancel={() => answer(null)}
      />
    </main>
  );
}
