// La fenêtre « export-choice » : le profil d'export et, quand elle existe, la version sous-titrée ; sans
// outil d'export, l'annonce de son téléchargement puis son avancement.
// Fenêtre de contrôle : le cœur la protège de la capture avant de la montrer (jamais dans une vidéo).
// Échap vaut « Annuler » : rien n'est exporté.

import { useCallback, useEffect, useState } from "react";
import type {
  ExportProfile,
  ExportSource,
  SavedProfiles,
} from "@/shared/lib/export-api";
import { ExportChoiceDialog } from "../composites/export-choice-dialog";
import { ExportToolDialog } from "../composites/export-tool-dialog";
import type { RowEditing } from "../composites/profile-row";
import { ProfileSettings } from "../composites/profile-settings";
import {
  useChoiceAnswer,
  useChoiceState,
  useLasting,
  useToolActions,
  useToolState,
} from "./use-choice-window";
import { useProfileEditor } from "./use-profile-editor";
import { useProfileRows, useProfiles } from "./use-profiles";
import { useWeightLimit, type WeightLimitState } from "./use-weight-limit";

const SEARCH_NOTICE_DELAY = 300;

/** Le profil enregistré ou mis à jour devient le profil choisi, et reçoit le clavier. */
function keptSelection(
  saved: SavedProfiles,
  done: "enregistré" | "mis à jour",
) {
  const label = saved.profiles.find((one) => one.id === saved.selected)?.label;
  return {
    select: () => saved.selected,
    notice: `Profil « ${label} » ${done}.`,
  };
}

// Échap annule d'abord le renommage ou la confirmation en cours ; sinon il vaut « Annuler », qui reste
// possible après « Exporter » : pendant la recherche de l'outil, puis son étape.
function useEscape(rows: RowEditing, onClose: () => void) {
  const isEditing = rows.edit !== null;
  const { cancel } = rows;

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key !== "Escape") return;
      if (isEditing) cancel();
      else onClose();
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [isEditing, cancel, onClose]);
}

interface PersonalizationProps {
  selected: ExportProfile | undefined;
  editor: ReturnType<typeof useProfileEditor>;
  limit: WeightLimitState;
}

// Les réglages ouverts par « Personnaliser ».
function Personalization({ selected, editor, limit }: PersonalizationProps) {
  if (!editor.isOpen || !editor.settings) return null;
  const limitField = limit.isMaximum ? "in-list" : limit.field;
  return (
    <ProfileSettings
      settings={editor.settings}
      onChange={editor.setDraft}
      name={editor.name}
      onNameChange={editor.changeName}
      nameError={editor.nameError}
      isSaving={editor.isSaving}
      onSave={editor.save}
      weightLimit={limit.isLimited ? limitField : undefined}
      update={
        selected && editor.canUpdate
          ? {
              profileName: selected.label,
              error: editor.updateError,
              isBusy: editor.isUpdating,
              onUpdate: editor.update,
            }
          : undefined
      }
    />
  );
}

// Le profil choisi, la liste après ses changements, ses réglages et sa limite de poids.
function useProfileChoice() {
  const [profile, setProfile] = useState("");
  const list = useProfiles(setProfile);
  const state = useChoiceState(
    useCallback((loaded) => setProfile(loaded.selected), []),
  );
  const profiles = list.changed ?? state?.profiles ?? [];
  const selected = profiles.find((one) => one.id === profile);
  const limit = useWeightLimit(selected, state?.lastLimit);
  const editor = useProfileEditor(
    selected,
    (saved) => list.keep(saved.profiles, keptSelection(saved, "enregistré")),
    {
      limit,
      onUpdated: (saved) =>
        list.keep(saved.profiles, keptSelection(saved, "mis à jour")),
    },
  );
  // Un autre profil repart de ses propres valeurs.
  const select = (id: string) => {
    if (id === profile) return;
    setProfile(id);
    editor.reset();
  };
  const rows = useProfileRows(list.keep, editor.reset);

  return {
    state,
    list,
    profiles,
    profile,
    select,
    selected,
    limit,
    editor,
    rows,
  };
}

export function ExportChoiceWindow() {
  const [source, setSource] = useState<ExportSource>("original");
  const choice = useProfileChoice();
  const { state, editor, limit, rows, profile } = choice;
  const { isAnswering, error, answer } = useChoiceAnswer();
  const tool = useToolState(state?.tool ?? null);
  const toolActions = useToolActions();
  // Après « Exporter », le cœur cherche l'outil ; un « Annuler » n'a rien à annoncer.
  const [isSent, setIsSent] = useState(false);
  const isSearchShown = useLasting(isSent && isAnswering, SEARCH_NOTICE_DELAY);

  useEscape(
    rows,
    useCallback(() => answer(null), [answer]),
  );

  const exportChoice = () => {
    rows.cancel();
    // Une limite refusée : l'export ne part pas.
    if (!limit.check()) return;
    setIsSent(true);
    const settings = editor.adjusted;
    answer({ profile, source, ...(settings && { settings }) });
  };

  if (state === null) return null;

  if (tool !== null) {
    return (
      <main className="grid h-screen w-screen place-items-center">
        <ExportToolDialog
          tool={tool}
          sourcesError={toolActions.sourcesError}
          onDownload={toolActions.download}
          onOpenSources={toolActions.openSources}
          onCancel={() => answer(null)}
        />
      </main>
    );
  }

  return (
    <main className="grid h-screen w-screen place-items-center">
      <ExportChoiceDialog
        profiles={choice.profiles}
        selectedId={profile}
        onSelectProfile={choice.select}
        editing={rows}
        maximumField={limit.maximumField}
        focusRequest={choice.list.focusRequest}
        notice={choice.list.notice}
        isPersonalizing={editor.isOpen}
        onTogglePersonalize={editor.toggle}
        personalization={
          editor.isOpen && (
            <Personalization
              selected={choice.selected}
              editor={editor}
              limit={limit}
            />
          )
        }
        source={source}
        hasSubtitled={state.hasSubtitled}
        onSelectSource={setSource}
        isAnswering={isAnswering}
        isSearchShown={isSearchShown}
        error={error}
        onExport={exportChoice}
        onCancel={() => answer(null)}
      />
    </main>
  );
}
