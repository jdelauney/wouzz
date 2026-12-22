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

const SAVE_FAILURE =
  "Le profil n'a pas pu être enregistré. Réessayez, ou exportez sans enregistrer.";
const UPDATE_FAILURE =
  "Le profil n'a pas pu être mis à jour. Réessayez, ou exportez sans l'enregistrer.";

function isSame(a: ProfileSettings, b: ProfileSettings) {
  return (
    a.definition === b.definition &&
    a.quality === b.quality &&
    a.sound === b.sound
  );
}

// Les réglages en cours, et ce qu'il faut en envoyer.
function useDraft(profile: ExportProfile | undefined) {
  const [isOpen, setIsOpen] = useState(false);
  // `null` : rien d'ajusté, on montre les valeurs du profil choisi.
  const [draft, setDraft] = useState<ProfileSettings | null>(null);
  const settings = draft ?? profile?.settings;
  const isChanged = Boolean(
    draft && profile && !isSame(draft, profile.settings),
  );

  return {
    isOpen,
    isChanged,
    settings,
    setDraft,
    /** Les réglages à exporter à la place de ceux du profil ; rien s'ils sont inchangés. */
    adjusted: isOpen && isChanged ? (draft ?? undefined) : undefined,
    toggle: useCallback(() => {
      setIsOpen((current) => !current);
      setDraft(null);
    }, []),
    close: useCallback(() => {
      setIsOpen(false);
      setDraft(null);
    }, []),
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

export function useProfileEditor(
  profile: ExportProfile | undefined,
  onSaved: (saved: SavedProfiles) => void,
  onUpdated: (saved: SavedProfiles) => void,
) {
  const draft = useDraft(profile);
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
    if (!profile || !settings) return;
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
    if (!profile || !settings) return;
    updating.send(
      () => updateExportProfile({ profile: profile.id, settings }),
      (saved) => {
        close();
        onUpdated(saved);
      },
    );
  };

  return {
    ...draft,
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
