// L'état de « Personnaliser » : les réglages ajustés, le nom saisi, l'enregistrement d'un profil et la
// mise à jour d'un profil personnel.

import { useCallback, useState } from "react";
import {
  type ExportProfile,
  type ProfileSettings,
  type SavedProfiles,
  saveExportProfile,
  updateExportProfile,
} from "@/shared/lib/export-api";
import type { WeightLimitState } from "./use-weight-limit";

const SAVE_FAILURE =
  "Le profil n'a pas pu être enregistré. Réessayez, ou exportez sans enregistrer.";
const UPDATE_FAILURE =
  "Le profil n'a pas pu être mis à jour. Réessayez, ou exportez sans l'enregistrer.";

function isSame(a: ProfileSettings, b: ProfileSettings) {
  return (
    a.definition === b.definition &&
    a.quality === b.quality &&
    a.sound === b.sound &&
    a.max_megabytes === b.max_megabytes
  );
}

// Les réglages en cours, et ce qu'il faut en envoyer.
function useDraft(profile: ExportProfile | undefined, limit: WeightLimitState) {
  const [isOpen, setIsOpen] = useState(false);
  // `null` : rien d'ajusté, on montre les valeurs du profil choisi.
  const [draft, setDraft] = useState<ProfileSettings | null>(null);
  const base = draft ?? profile?.settings;
  const settings = base && limit.apply(base);
  const isChanged = Boolean(
    settings && profile && !isSame(settings, profile.settings),
  );
  // « Taille maximale » n'a pas de limite à elle : la saisie part toujours.
  const isSent = limit.isMaximum || (isOpen && isChanged);
  const reset = () => {
    setDraft(null);
    limit.reset();
  };

  return {
    isOpen,
    isChanged,
    settings,
    setDraft,
    reset,
    /** Les réglages à exporter à la place de ceux du profil ; rien s'ils sont inchangés. */
    adjusted: isSent ? settings : undefined,
    toggle: () => {
      setIsOpen((current) => !current);
      reset();
    },
    /** Sans remise à zéro : ce qui est saisi reste. */
    open: () => setIsOpen(true),
    close: () => {
      setIsOpen(false);
      reset();
    },
  };
}

// Un envoi à la fois vers le cœur ; son refus reste affiché, la saisie aussi.
function useRequest(fallback: string) {
  const [isBusy, setIsBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const clear = useCallback(() => setError(null), []);

  const send = (
    request: () => Promise<SavedProfiles>,
    onDone: (saved: SavedProfiles) => void,
  ) => {
    if (isBusy) return;
    setIsBusy(true);
    setError(null);
    request()
      .then(onDone)
      .catch((failure) => {
        console.error("choix du profil : profil non enregistré", failure);
        setError(typeof failure === "string" ? failure : fallback);
      })
      .finally(() => setIsBusy(false));
  };

  return { isBusy, error, clear, send };
}

interface EditorContext {
  limit: WeightLimitState;
  onUpdated: (saved: SavedProfiles) => void;
}

export function useProfileEditor(
  profile: ExportProfile | undefined,
  onSaved: (saved: SavedProfiles) => void,
  { limit, onUpdated }: EditorContext,
) {
  const draft = useDraft(profile, limit);
  const [name, setName] = useState("");
  const saving = useRequest(SAVE_FAILURE);
  const updating = useRequest(UPDATE_FAILURE);
  const { settings, close } = draft;

  const changeName = (next: string) => {
    setName(next);
    saving.clear();
  };

  // Un autre réglage ou un autre profil efface le refus de la mise à jour précédente.
  const setDraft = (next: ProfileSettings | null) => {
    draft.setDraft(next);
    updating.clear();
  };

  const save = () => {
    if (!profile || !settings || !limit.check()) return;
    saving.send(
      () => saveExportProfile({ profile: profile.id, name, settings }),
      (saved) => {
        close();
        setName("");
        onSaved(saved);
      },
    );
  };

  const update = () => {
    if (!profile || !settings || !limit.check()) return;
    updating.send(
      () => updateExportProfile({ profile: profile.id, settings }),
      (saved) => {
        close();
        onUpdated(saved);
      },
    );
  };

  // Un autre profil repart de ses valeurs, sans le refus du précédent.
  const reset = () => {
    draft.reset();
    saving.clear();
    updating.clear();
  };

  return {
    ...draft,
    reset,
    setDraft,
    name,
    changeName,
    nameError: saving.error,
    isSaving: saving.isBusy,
    save,
    /** Seul un profil personnel dont les réglages ont changé se met à jour. */
    canUpdate: Boolean(profile?.isPersonal && draft.isChanged),
    update,
    updateError: updating.error,
    isUpdating: updating.isBusy,
  };
}
