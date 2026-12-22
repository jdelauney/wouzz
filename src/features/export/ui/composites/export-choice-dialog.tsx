import type { FormEvent } from "react";
import type { ExportProfile, ExportSource } from "@/shared/lib/export-api";
import { Button } from "@/shared/ui/button";
import "@/features/recording/ui/recording.css";
import { ProfileList } from "./profile-list";

const SOURCES: { id: ExportSource; label: string }[] = [
  { id: "original", label: "Vidéo d'origine" },
  { id: "subtitled", label: "Version sous-titrée" },
];

const BUTTON_CLASSES = "h-(--cible) cursor-pointer px-4 text-sm";

interface ExportChoiceDialogProps {
  profiles: ExportProfile[];
  selectedId: string;
  onSelectProfile: (id: string) => void;
  source: ExportSource;
  /** La vidéo et sa version sous-titrée existent : on choisit laquelle exporter. */
  hasSubtitled: boolean;
  onSelectSource: (source: ExportSource) => void;
  /** Réponse envoyée : « Exporter » attend pour ne pas partir deux fois ; « Annuler » reste possible. */
  isAnswering: boolean;
  /** La recherche de l'outil d'export dure assez pour être annoncée. */
  isSearchShown: boolean;
  /** Le refus du cœur, sinon `null`. */
  error: string | null;
  onExport: () => void;
  onCancel: () => void;
}

// Présentation seule : « titre, profils, vidéo, boutons à droite ». Entrée exporte (formulaire) ; Échap
// vaut « Annuler » (géré par l'écran qui l'emploie).
export function ExportChoiceDialog(props: ExportChoiceDialogProps) {
  const { isAnswering, error } = props;
  const submit = (event: FormEvent) => {
    event.preventDefault();
    if (!isAnswering) props.onExport();
  };
  return (
    <form
      role="dialog"
      aria-labelledby="export-choice-title"
      onSubmit={submit}
      className="flex w-130 max-w-full flex-col gap-3 rounded-(--rayon-carte) bg-(--surface) p-5 text-(--texte) [animation:bar-enter_var(--duree-moyenne)_var(--courbe-entree)] [box-shadow:var(--ombre-flottante)]"
    >
      <h1
        id="export-choice-title"
        className="text-lg leading-tight font-semibold"
      >
        Exporter la vidéo
      </h1>
      <ProfileList
        profiles={props.profiles}
        selectedId={props.selectedId}
        onSelect={props.onSelectProfile}
      />
      {props.hasSubtitled && (
        <SourceChoice source={props.source} onSelect={props.onSelectSource} />
      )}
      {error !== null && (
        <p role="alert" className="text-sm font-medium text-(--erreur)">
          {error}
        </p>
      )}
      <div className="flex flex-wrap items-center justify-end gap-2">
        {/* Toujours présente, pour que les lecteurs d'écran annoncent le texte qui y arrive. */}
        <p role="status" className="mr-auto text-sm text-(--texte-secondaire)">
          {props.isSearchShown ? "Recherche de l'outil d'export…" : ""}
        </p>
        <Button
          type="button"
          variant="ghost"
          onClick={props.onCancel}
          className={BUTTON_CLASSES}
        >
          Annuler
        </Button>
        <Button type="submit" disabled={isAnswering} className={BUTTON_CLASSES}>
          Exporter
        </Button>
      </div>
    </form>
  );
}

interface SourceChoiceProps {
  source: ExportSource;
  onSelect: (source: ExportSource) => void;
}

function SourceChoice({ source, onSelect }: SourceChoiceProps) {
  return (
    <fieldset className="flex flex-wrap gap-x-5 border-t border-(--filet) pt-3">
      <legend className="sr-only">Vidéo à exporter</legend>
      {SOURCES.map((choice) => (
        <label
          key={choice.id}
          className="flex min-h-(--cible) cursor-pointer items-center gap-2 text-sm"
        >
          <input
            type="radio"
            name="source"
            value={choice.id}
            checked={choice.id === source}
            onChange={() => onSelect(choice.id)}
            className="size-4 accent-(--accent) focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-(--focus)"
          />
          {choice.label}
        </label>
      ))}
    </fieldset>
  );
}
