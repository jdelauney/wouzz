// L'état de « Personnaliser » : les réglages ajustés, le nom saisi et l'enregistrement d'un profil.

import { useCallback, useState } from "react";
import {
  type ExportProfile,
  type ProfileSettings,
  type SavedProfiles,
  saveExportProfile,
} from "@/shared/lib/export-api";

const UNKNOWN_FAILURE =
  "Le profil n'a pas pu être enregistré. Réessayez, ou exportez sans enregistrer.";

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

  return {
    isOpen,
    settings,
    setDraft,
    /** Les réglages à exporter à la place de ceux du profil ; rien s'ils sont inchangés. */
    adjusted:
      isOpen && draft && profile && !isSame(draft, profile.settings)
        ? draft
        : undefined,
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

export function useProfileEditor(
  profile: ExportProfile | undefined,
  onSaved: (saved: SavedProfiles) => void,
) {
  const draft = useDraft(profile);
  const [name, setName] = useState("");
  const [nameError, setNameError] = useState<string | null>(null);
  const [isSaving, setIsSaving] = useState(false);
  const { settings, close } = draft;

  const changeName = (next: string) => {
    setName(next);
    setNameError(null);
  };

  const save = () => {
    if (!profile || !settings || isSaving) return;
    setIsSaving(true);
    setNameError(null);
    saveExportProfile({ profile: profile.id, name, settings })
      .then((saved) => {
        close();
        setName("");
        onSaved(saved);
      })
      .catch((failure) => {
        console.error("choix du profil : profil non enregistré", failure);
        setNameError(typeof failure === "string" ? failure : UNKNOWN_FAILURE);
      })
      .finally(() => setIsSaving(false));
  };

  return { ...draft, name, changeName, nameError, isSaving, save };
}
