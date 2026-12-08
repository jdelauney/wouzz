import type { ReactNode } from "react";
import type { TextProblemReason } from "@/shared/lib/captions-api";
import { Button } from "@/shared/ui/button";
import { PhraseRow } from "../composites/phrase-row";
import { MAX_LINE_CHARS } from "../containers/caption-text-check";
import "@/features/recording/ui/recording.css";

/** Une phrase de la liste, prête à afficher. */
export interface EditorRowView {
  id: number;
  time: string;
  draft: string;
  problem: TextProblemReason | null;
}

/** Ce que dit le pied de la fenêtre : un état, ou un message qui dit quoi faire. */
export type EditorFooterMessage =
  | { kind: "info"; text: string }
  | { kind: "error"; text: string };

interface CaptionsEditorCardProps {
  rows: EditorRowView[];
  message: EditorFooterMessage | null;
  /** « Enregistrer » est inactif : rien n'a changé (dit dans le pied) ou l'enregistrement est en cours. */
  isSaveDisabled: boolean;
  /** Un enregistrement est en cours : la saisie, « Remplacer partout » et « Revenir au texte d'origine » sont inactifs. */
  isSaving: boolean;
  /** Le lecteur de la vidéo, entre la barre de titre et la liste. */
  player: ReactNode;
  /** La vidéo ne s'ouvre pas : « Écouter » est inactif. */
  isListenDisabled: boolean;
  onChange: (id: number, text: string) => void;
  onListen: (id: number) => void;
  /** La barre « Remplacer », entre la liste et le pied. */
  replaceBar: ReactNode;
  /** « Revenir au texte d'origine » : demande confirmation (la boîte est dans `dialog`). */
  onRevert: () => void;
  onSave: () => void;
  onClose: () => void;
  /** La boîte « Vos corrections ne sont pas enregistrées » : posée par-dessus la fenêtre quand elle est ouverte. */
  dialog: ReactNode;
}

const BUTTON_CLASSES = "h-(--cible) cursor-pointer px-4 text-sm";

// Présentation seule : la fenêtre « Corriger les sous-titres » : titre, lecteur, liste des phrases (une ligne par
// phrase : heure, texte), pied avec l'état et « Enregistrer » / « Fermer ». Sans bordure de Windows : la
// barre de titre déplace la fenêtre. Quand la boîte de fermeture est ouverte, le reste est inerte.
export function CaptionsEditorCard({
  rows,
  message,
  isSaveDisabled,
  isSaving,
  player,
  isListenDisabled,
  onChange,
  onListen,
  replaceBar,
  onRevert,
  onSave,
  onClose,
  dialog,
}: CaptionsEditorCardProps) {
  return (
    <div className="relative h-screen w-screen overflow-hidden rounded-(--rayon-carte) border border-(--contour) bg-(--surface) text-base text-(--texte)">
      <section
        aria-labelledby="captions-editor-title"
        inert={dialog !== null}
        className="flex h-full flex-col"
      >
        <header
          data-tauri-drag-region
          className="flex h-11 shrink-0 items-center border-b border-(--filet) pl-4"
        >
          <h1
            id="captions-editor-title"
            className="pointer-events-none flex-1 text-sm text-(--texte-secondaire)"
          >
            Wouzz · Corriger les sous-titres
          </h1>
          <button
            type="button"
            aria-label="Fermer l'éditeur des sous-titres (Échap)"
            onClick={onClose}
            className="grid h-11 w-12 cursor-pointer place-items-center rounded-tr-(--rayon-carte) text-(--texte) transition-colors duration-(--duree-rapide) ease-(--courbe-entree) hover:bg-(--surface-relevee) active:bg-(--filet) focus-visible:outline-offset-[-3px]"
          >
            <svg
              width="16"
              height="16"
              viewBox="0 0 16 16"
              fill="none"
              aria-hidden="true"
            >
              <path
                d="M3.5 3.5l9 9M12.5 3.5l-9 9"
                stroke="currentColor"
                strokeWidth="1.5"
                strokeLinecap="round"
              />
            </svg>
          </button>
        </header>
        {player}
        <PhraseList
          rows={rows}
          isListenDisabled={isListenDisabled}
          isEditDisabled={isSaving}
          onChange={onChange}
          onListen={onListen}
        />
        {replaceBar}
        <footer className="shrink-0 border-t border-(--filet) px-5 py-3">
          <FooterMessage message={message} />
          <div className="mt-2 flex items-center justify-between gap-2">
            <Button
              type="button"
              variant="ghost"
              disabled={isSaving}
              onClick={onRevert}
              className={BUTTON_CLASSES}
            >
              Revenir au texte d'origine
            </Button>
            <div className="flex items-center gap-2">
              <Button
                type="button"
                variant="ghost"
                onClick={onClose}
                className={BUTTON_CLASSES}
              >
                Fermer
              </Button>
              <Button
                type="button"
                disabled={isSaveDisabled}
                onClick={onSave}
                className={BUTTON_CLASSES}
              >
                Enregistrer
              </Button>
            </div>
          </div>
        </footer>
      </section>
      {dialog}
    </div>
  );
}

interface PhraseListProps {
  rows: EditorRowView[];
  isListenDisabled: boolean;
  isEditDisabled: boolean;
  onChange: (id: number, text: string) => void;
  onListen: (id: number) => void;
}

function PhraseList({
  rows,
  isListenDisabled,
  isEditDisabled,
  onChange,
  onListen,
}: PhraseListProps) {
  return (
    <div className="min-h-0 flex-1 overflow-y-auto px-5 py-4">
      <p className="mb-4 text-sm text-(--texte-secondaire)">
        Deux lignes de {MAX_LINE_CHARS} caractères au plus par phrase. Vider une
        phrase la retire des sous-titres. Les heures ne changent pas.
      </p>
      {rows.length === 0 ? (
        <p className="text-sm text-(--texte-secondaire)">
          Il ne reste aucune phrase : le fichier de sous-titres est vide.
        </p>
      ) : (
        <ol
          aria-label="Phrases des sous-titres"
          className="flex flex-col gap-3"
        >
          {rows.map((row) => (
            <PhraseRow
              key={row.id}
              id={row.id}
              time={row.time}
              draft={row.draft}
              problem={row.problem}
              isListenDisabled={isListenDisabled}
              isEditDisabled={isEditDisabled}
              onChange={onChange}
              onListen={onListen}
            />
          ))}
        </ol>
      )}
    </div>
  );
}

function FooterMessage({ message }: { message: EditorFooterMessage | null }) {
  // Une zone annoncée toujours présente : un message qui apparaît est lu par les lecteurs d'écran.
  return (
    <p
      role="status"
      aria-live="polite"
      className={`min-h-5 text-sm ${message?.kind === "error" ? "font-medium text-(--erreur)" : "text-(--texte-secondaire)"}`}
    >
      {message?.text}
    </p>
  );
}
