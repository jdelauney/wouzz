// La fenêtre « captions-prompt » : propose de générer les sous-titres d'une vidéo qui n'en a pas, avant
// de créer sa version sous-titrée. Fenêtre de contrôle : le cœur la protège de la capture avant de la
// montrer (jamais dans la vidéo). Échap vaut « Annuler » : rien n'est créé.

import { useEffect, useState } from "react";
import {
  answerCaptionsPrompt,
  type CaptionsPromptState,
  fetchCaptionsPromptState,
} from "@/shared/lib/captions-prompt-api";
import { notifyWindowReady } from "@/shared/lib/recording-api";
import { CaptionsPromptDialog } from "../composites/captions-prompt-dialog";

function logFailure(what: string) {
  return (error: unknown) =>
    console.error(`proposition des sous-titres : ${what}`, error);
}

export function CaptionsPromptWindow() {
  const [state, setState] = useState<CaptionsPromptState | null>(null);
  const [isAnswering, setIsAnswering] = useState(false);

  useEffect(() => {
    let isCancelled = false;
    fetchCaptionsPromptState()
      .then((fetched) => {
        if (!isCancelled) setState(fetched);
      })
      .catch(logFailure("texte introuvable"));
    return () => {
      isCancelled = true;
    };
  }, []);

  // Le cœur montre la fenêtre une fois son texte affiché : jamais de fenêtre vide.
  useEffect(() => {
    if (state === null) return;
    notifyWindowReady().catch(logFailure("le cœur n'a pas été prévenu"));
  }, [state]);

  const answer = (generate: boolean) => {
    setIsAnswering(true);
    answerCaptionsPrompt(generate).catch((error) => {
      logFailure("réponse impossible")(error);
      setIsAnswering(false);
    });
  };

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape" && !isAnswering) answer(false);
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  });

  if (state === null) return null;

  return (
    <main className="grid h-screen w-screen place-items-center">
      <CaptionsPromptDialog
        hasPcSound={state.hasPcSound}
        isAnswering={isAnswering}
        onGenerate={() => answer(true)}
        onCancel={() => answer(false)}
      />
    </main>
  );
}
