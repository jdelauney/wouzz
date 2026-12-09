// La rubrique « Raccourcis » : une ligne par action de Wouzz avec son raccourci dans une capsule. Un clic sur
// la capsule demande « Pressez votre raccourci… » ; un refus du cœur reste sous la ligne de l'action.
// Sous « Annoter (maintenir) », les six formes en lecture seule, avec leur chiffre (noms pris dans la
// rubrique Annotations). Les noms et les raccourcis viennent du cœur et s'affichent comme du texte.
// Présentation seule : l'état de la capture et les callbacks viennent du container.

import { Fragment } from "react";
import { SHAPES } from "@/features/settings/ui/composites/shape-choices";
import type { ShortcutActionId, ShortcutRow } from "@/shared/lib/shortcuts-api";
import { Button } from "@/shared/ui/button";

const WAITING_TEXT = "Pressez votre raccourci…";
const CAPSULE_CLASSES =
  "h-(--cible) min-w-40 cursor-pointer justify-center rounded-full px-4 font-mono text-[0.8125rem]";
const ROW_CLASSES =
  "flex min-h-(--cible) flex-wrap items-center justify-between gap-3 rounded-(--rayon-controle) bg-(--surface) px-3 py-1 text-sm";

export type ShortcutProblem = { action: ShortcutActionId; message: string };

type ShortcutsSectionProps = {
  rows: ShortcutRow[];
  /** L'action dont la capsule attend le raccourci, s'il y en a une. */
  capturing: ShortcutActionId | null;
  problem: ShortcutProblem | null;
  onStart: (action: ShortcutActionId) => void;
  onRestore: (action: ShortcutActionId) => void;
};

function ShortcutLine({
  row,
  isCapturing,
  problem,
  onStart,
  onRestore,
}: {
  row: ShortcutRow;
  isCapturing: boolean;
  problem: string | null;
  onStart: () => void;
  onRestore: () => void;
}) {
  return (
    <li className="flex flex-col gap-1">
      <div className={ROW_CLASSES}>
        <span>{row.title}</span>
        <div className="flex items-center gap-2">
          <Button
            type="button"
            variant="outline"
            onClick={onStart}
            aria-label={
              isCapturing
                ? `${WAITING_TEXT} (${row.title})`
                : `Enregistrer un raccourci : ${row.title}, actuellement ${row.label}`
            }
            aria-describedby={problem ? `${row.action}-problem` : undefined}
            className={`${CAPSULE_CLASSES} ${isCapturing ? "border-(--accent) text-(--accent)" : ""}`}
          >
            {isCapturing ? WAITING_TEXT : row.label}
          </Button>
          <Button
            type="button"
            variant="ghost"
            onClick={onRestore}
            disabled={row.isDefault || isCapturing}
            aria-label={`Rétablir le raccourci d'origine : ${row.title}`}
            className="h-(--cible) cursor-pointer rounded-full px-3 text-[0.8125rem]"
          >
            Rétablir
          </Button>
        </div>
      </div>
      {problem && (
        <p
          id={`${row.action}-problem`}
          role="alert"
          className="px-3 text-sm text-(--erreur)"
        >
          {problem}
        </p>
      )}
    </li>
  );
}

/** Les six formes d'annotation, en lecture seule : leur chiffre est celui de la touche (rangée du haut ou pavé). */
function ShapeKeyLines() {
  return (
    <li className="flex flex-col gap-1 px-3 text-sm text-(--texte)">
      <ul className="m-0 flex list-none flex-col gap-0.5 p-0">
        {SHAPES.map((shape, index) => (
          <li key={shape.id}>{`Forme : ${shape.label} — ${index + 1}`}</li>
        ))}
      </ul>
      <p className="text-xs text-(--texte-secondaire)">
        Pendant le maintien d'Annoter, chiffre de la rangée du haut ou du pavé.
      </p>
    </li>
  );
}

/** Ce qu'une capture accepte, et comment l'annuler. */
function CaptureHint() {
  return (
    <p className="text-xs text-(--texte-secondaire)">
      Ctrl ou Alt, avec une lettre, un chiffre, une touche F ou une touche
      Début, Fin, Page préc., Page suiv., Inser ; ou une touche F5 à F11 seule.
      Échap annule.
    </p>
  );
}

export function ShortcutsSection({
  rows,
  capturing,
  problem,
  onStart,
  onRestore,
}: ShortcutsSectionProps) {
  return (
    <div className="flex flex-col gap-3">
      <ul className="m-0 flex list-none flex-col gap-2 p-0">
        {rows.map((row) => (
          <Fragment key={row.action}>
            <ShortcutLine
              row={row}
              isCapturing={capturing === row.action}
              problem={problem?.action === row.action ? problem.message : null}
              onStart={() => onStart(row.action)}
              onRestore={() => onRestore(row.action)}
            />
            {row.action === "annotate" && <ShapeKeyLines />}
          </Fragment>
        ))}
      </ul>
      <CaptureHint />
    </div>
  );
}
