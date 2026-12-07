// Le panneau de l'icône : le préréglage actif en tête, « Quitter Wouzz » en bas. Les interrupteurs et
// les boutons d'enregistrement s'y ajoutent aux tâches suivantes.
// Fenêtre de contrôle : le cœur la protège de la capture avant de la montrer, et la ferme lui-même
// quand elle perd le focus ou au second clic sur l'icône ; Échap la ferme d'ici.

import { useEffect, useState } from "react";
import {
  closePanel,
  fetchPanelPreset,
  quitFromPanel,
} from "@/shared/lib/panel-api";
import { notifyWindowReady } from "@/shared/lib/recording-api";
import { Button } from "@/shared/ui/button";
import "@/features/recording/ui/recording.css";

function logFailure(what: string) {
  return (error: unknown) =>
    console.error(`panneau de l'icône : ${what}`, error);
}

export function Panel() {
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

  // La fenêtre est préchargée cachée : le cœur est prévenu dès que le contenu est là.
  useEffect(() => {
    if (preset === null) return;
    notifyWindowReady().catch(logFailure("le cœur n'a pas été prévenu"));
  }, [preset]);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape")
        closePanel().catch(logFailure("fermeture impossible"));
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, []);

  if (preset === null) return null;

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
