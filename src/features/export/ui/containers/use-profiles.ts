// La liste des profils proposée et ses lignes : renommer et supprimer un profil personnel.

import { useCallback, useState } from "react";
import {
  deleteExportProfile,
  type ExportProfile,
  renameExportProfile,
  type SavedProfiles,
} from "@/shared/lib/export-api";
import type { FocusRequest } from "../composites/profile-list";
import type { RowEdit, RowEditing, RowMode } from "../composites/profile-row";

const RENAME_FAILURE = "Le profil n'a pas pu être renommé. Réessayez.";
const DELETE_FAILURE = "Le profil n'a pas pu être supprimé. Réessayez.";

/** Ce qui suit un changement de la liste. */
interface ListChange {
  /** Le profil à sélectionner, d'après celui qui l'était. */
  select: (current: string) => string;
  /** Le profil qui reçoit le clavier ; sans lui, le profil choisi. */
  focused?: string;
  notice: string;
}

// La liste lue à l'ouverture, puis celle rendue par chaque changement.
export function useProfiles(
  onSelect: (select: (current: string) => string) => void,
) {
  const [changed, setChanged] = useState<ExportProfile[]>();
  const [notice, setNotice] = useState("");
  const [focusRequest, setFocusRequest] = useState<FocusRequest>({ count: 0 });

  const keep = useCallback(
    (profiles: ExportProfile[], change: ListChange) => {
      setChanged(profiles);
      onSelect(change.select);
      setNotice(change.notice);
      setFocusRequest(({ count }) => ({
        count: count + 1,
        profileId: change.focused,
      }));
    },
    [onSelect],
  );

  return { changed, keep, notice, focusRequest };
}

type Keep = ReturnType<typeof useProfiles>["keep"];

function renamed(old: ExportProfile, saved: SavedProfiles): ListChange {
  const label = saved.profiles.find((one) => one.id === saved.selected)?.label;
  return {
    select: (current) => (current === old.id ? saved.selected : current),
    focused: saved.selected,
    notice: `Profil « ${old.label} » renommé « ${label} ».`,
  };
}

function deleted(
  old: ExportProfile,
  saved: SavedProfiles,
  onDeselected: () => void,
): ListChange {
  return {
    select: (current) => {
      if (current !== old.id) return current;
      // Les réglages ajustés étaient ceux du profil disparu.
      onDeselected();
      return saved.selected;
    },
    notice: `Profil « ${old.label} » supprimé.`,
  };
}

// Une seule ligne en renommage ou en confirmation ; son refus reste sous elle.
export function useProfileRows(
  keep: Keep,
  onDeselected: () => void,
): RowEditing {
  const [edit, setEdit] = useState<RowEdit | null>(null);
  const [isBusy, setIsBusy] = useState(false);
  const cancel = useCallback(() => setEdit(null), []);
  const start = (id: string, mode: RowMode) =>
    setEdit({ id, mode, problem: null });

  const run = (
    id: string,
    request: Promise<SavedProfiles>,
    change: (saved: SavedProfiles) => ListChange,
    fallback: string,
  ) => {
    setIsBusy(true);
    request
      .then((saved) => {
        cancel();
        keep(saved.profiles, change(saved));
      })
      .catch((failure) => {
        console.error("choix du profil : profil non modifié", failure);
        const problem = typeof failure === "string" ? failure : fallback;
        // Annulée entre-temps, la ligne reste au repos.
        setEdit((now) => (now?.id === id ? { ...now, problem } : now));
      })
      .finally(() => setIsBusy(false));
  };

  return {
    edit,
    isBusy,
    start,
    cancel,
    rename: (profile, name) =>
      run(
        profile.id,
        renameExportProfile({ profile: profile.id, name }),
        (saved) => renamed(profile, saved),
        RENAME_FAILURE,
      ),
    remove: (profile) =>
      run(
        profile.id,
        deleteExportProfile(profile.id),
        (saved) => deleted(profile, saved, onDeselected),
        DELETE_FAILURE,
      ),
  };
}
