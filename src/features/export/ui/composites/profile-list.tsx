import { useEffect, useRef } from "react";
import type { ExportProfile } from "@/shared/lib/export-api";
import { ProfileRow, type RowEditing } from "./profile-row";
import type { WeightLimitField } from "./weight-limit-input";

/** Où remettre le clavier après une action sur les profils. */
export interface FocusRequest {
  /** Change à chaque demande. */
  count: number;
  /** Le profil visé ; sans lui, le profil choisi. */
  profileId?: string;
}

interface ProfileListProps {
  profiles: ExportProfile[];
  selectedId: string;
  onSelect: (id: string) => void;
  editing: RowEditing;
  focusRequest: FocusRequest;
  /** Les réglages sont ouverts : la liste rétrécit et garde le profil choisi en vue. */
  isShrunk: boolean;
  maximumField: WeightLimitField;
}

// Les profils, une ligne chacun. Des boutons d'option natifs : les flèches changent de profil et Entrée
// envoie le formulaire. Le choix se voit au bouton coché, au contour et au fond, pas seulement à la
// couleur. Une longue liste défile.
export function ProfileList({
  profiles,
  selectedId,
  onSelect,
  editing,
  focusRequest,
  isShrunk,
  maximumField,
}: ProfileListProps) {
  const listRef = useRef<HTMLFieldSetElement>(null);
  // La fenêtre s'ouvre pour ce choix : le clavier part du profil présélectionné.
  useEffect(() => {
    const radios = listRef.current?.querySelectorAll<HTMLInputElement>(
      'input[name="profile"]',
    );
    const { profileId } = focusRequest;
    Array.from(radios ?? [])
      .find((radio) => (profileId ? radio.value === profileId : radio.checked))
      ?.focus();
  }, [focusRequest]);
  useEffect(() => {
    if (!isShrunk) return;
    const checked = listRef.current?.querySelector("input:checked");
    // La ligne entière, champ en Mo compris, plutôt que le seul bouton d'option.
    const row = checked?.closest("label")?.parentElement;
    row?.scrollIntoView?.({ block: "nearest" });
  }, [isShrunk]);
  return (
    <fieldset ref={listRef} className="flex flex-col gap-1 p-0.5">
      <legend className="sr-only">Profil</legend>
      {profiles.map((profile) => (
        <ProfileRow
          key={profile.id}
          profile={profile}
          isSelected={profile.id === selectedId}
          onSelect={onSelect}
          editing={editing}
          maximumField={maximumField}
        />
      ))}
    </fieldset>
  );
}
