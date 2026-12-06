import { useEffect, useRef } from "react";
import type { FinishedVideo } from "@/shared/lib/finish-api";
import { FinishButton } from "../elements/finish-button";
import { FinishGlyph } from "../elements/finish-glyph";
import "../recording.css";
import {
  ActionError,
  FinalizingNotice,
  FinishDetails,
  MissingNotice,
} from "./finish-status";
import { FinishTitleBar } from "./finish-title-bar";
import { type NameFeedback, RenameField } from "./rename-field";

interface FinishCardProps {
  video: FinishedVideo;
  /** Un message du cœur à montrer sous les boutons (une action a échoué). */
  message: string | null;
  /** Une action est en cours : les boutons attendent pour qu'elle ne parte qu'une fois. */
  isBusy: boolean;
  /** Le retour du cœur au dernier renommage (refus, ou « renommée »). */
  nameFeedback: NameFeedback | null;
  /** Demande le renommage ; `true` s'il a réussi. */
  onRename: (name: string) => Promise<boolean>;
  onOpen: () => void;
  onReveal: () => void;
  onOpenFolder: () => void;
  onClose: () => void;
}

// Présentation seule : la fenêtre de fin de la maquette « Nommer d'abord ». Trois états : en
// finalisation (champ et boutons inactifs), prête (le nom est sélectionné), vidéo introuvable.
export function FinishCard({
  video,
  message,
  isBusy,
  nameFeedback,
  onRename,
  onOpen,
  onReveal,
  onOpenFolder,
  onClose,
}: FinishCardProps) {
  const mainActionRef = useRef<HTMLButtonElement>(null);
  const nameRef = useRef<HTMLInputElement>(null);
  const isFinalizing = video.state === "finalizing";
  const isMissing = video.state === "missing";

  // Vidéo prête : le focus est dans le nom, sélectionné (la première touche le remplace). Vidéo
  // introuvable : le focus va au seul bouton qui reste.
  useEffect(() => {
    if (isFinalizing) return;
    if (isMissing) {
      mainActionRef.current?.focus();
      return;
    }
    nameRef.current?.focus();
    nameRef.current?.select();
  }, [isFinalizing, isMissing]);

  // Après un renommage réussi, le focus passe sur « Ouvrir ».
  useEffect(() => {
    if (nameFeedback?.kind === "renamed") mainActionRef.current?.focus();
  }, [nameFeedback]);

  return (
    <section
      aria-labelledby="finish-title"
      aria-busy={isFinalizing}
      className="@container w-full rounded-(--rayon-carte) bg-(--surface) text-base text-(--texte) [animation:bar-enter_var(--duree-moyenne)_var(--courbe-entree)] [box-shadow:var(--ombre-flottante)]"
    >
      <FinishTitleBar onClose={onClose} />
      <div className="px-5 pt-5 pb-4">
        <RenameField
          key={video.name}
          name={video.name}
          fileName={video.fileName}
          isDisabled={isFinalizing || isMissing}
          isBusy={isBusy}
          feedback={nameFeedback}
          inputRef={nameRef}
          onRename={onRename}
        />
        {isFinalizing && <FinalizingNotice duration={video.duration} />}
        {video.state === "ready" && <FinishDetails duration={video.duration} />}
        {isMissing && <MissingNotice fileName={video.fileName} />}
        <div className="mt-5 flex flex-wrap gap-2 border-t border-(--filet) pt-5">
          {isMissing ? (
            <FinishButton
              ref={mainActionRef}
              variant="primary"
              disabled={isBusy}
              onClick={onOpenFolder}
            >
              <FinishGlyph name="folder" className="size-[1.125rem]" />
              Ouvrir le dossier Vidéos\Wouzz
            </FinishButton>
          ) : (
            <>
              <FinishButton
                ref={mainActionRef}
                variant="primary"
                disabled={isFinalizing || isBusy}
                onClick={onOpen}
              >
                <FinishGlyph name="play" className="size-[1.125rem]" />
                Ouvrir
              </FinishButton>
              <FinishButton
                variant="secondary"
                disabled={isFinalizing || isBusy}
                onClick={onReveal}
              >
                <FinishGlyph name="folder" className="size-[1.125rem]" />
                Afficher dans le dossier
              </FinishButton>
            </>
          )}
        </div>
        {message !== null && !isMissing && <ActionError message={message} />}
        <div className="mt-3 flex items-center justify-end gap-2">
          <FinishButton variant="quiet" onClick={onClose}>
            Fermer
            <kbd className="rounded-(--rayon-controle) border border-(--contour) bg-(--surface-relevee) px-1 font-mono text-[0.8125rem] leading-snug">
              Échap
            </kbd>
          </FinishButton>
        </div>
      </div>
    </section>
  );
}
