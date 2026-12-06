import { useEffect, useState } from "react";
import {
  answerMicWarning,
  fetchMicWarningKind,
  type MicWarningKind,
  notifyWindowReady,
  openMicrophoneSettings,
} from "@/shared/lib/recording-api";
import { MicWarningDialog } from "../composites/mic-warning-dialog";

// Orchestration : demande au cœur quel avertissement montrer, le prévient quand le contenu est prêt
// (il montre alors la fenêtre), puis transmet la réponse du créateur. Échap vaut « Annuler ».
// Fenêtre de contrôle : le cœur la protège de la capture avant de la montrer.
export function MicWarning() {
  const [kind, setKind] = useState<MicWarningKind | null>(null);
  const [isAnswering, setIsAnswering] = useState(false);

  useEffect(() => {
    let isCancelled = false;
    fetchMicWarningKind()
      .then((fetched) => {
        if (!isCancelled) setKind(fetched);
      })
      .catch((error) => {
        console.error("avertissement du micro : texte introuvable", error);
      });
    return () => {
      isCancelled = true;
    };
  }, []);

  // Le cœur montre la fenêtre une fois le texte affiché : jamais de fenêtre vide.
  useEffect(() => {
    if (kind === null) return;
    notifyWindowReady().catch((error) => {
      console.error(
        "avertissement du micro : le cœur n'a pas été prévenu",
        error,
      );
    });
  }, [kind]);

  const answer = (send: () => Promise<void>) => {
    setIsAnswering(true);
    send().catch((error) => {
      console.error("avertissement du micro : réponse impossible", error);
      setIsAnswering(false);
    });
  };
  const cancel = () => answer(() => answerMicWarning("cancel"));

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape" && !isAnswering) cancel();
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  });

  if (kind === null) return null;

  return (
    <main className="grid h-screen w-screen place-items-center">
      <MicWarningDialog
        kind={kind}
        isAnswering={isAnswering}
        onRecordWithoutVoice={() =>
          answer(() => answerMicWarning("record-without-voice"))
        }
        onOpenSettings={() => answer(openMicrophoneSettings)}
        onCancel={cancel}
      />
    </main>
  );
}
