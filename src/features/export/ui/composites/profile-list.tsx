import { useEffect, useRef } from "react";
import type { ExportProfile } from "@/shared/lib/export-api";

interface ProfileListProps {
  profiles: ExportProfile[];
  selectedId: string;
  onSelect: (id: string) => void;
}

// Une ligne par profil : son nom, son usage et ce qu'il change. Des boutons d'option natifs : les
// flèches changent de profil et Entrée envoie le formulaire. Le choix se voit au bouton coché, au
// contour et au fond, pas seulement à la couleur. Le profil présélectionné reçoit le focus.
export function ProfileList({
  profiles,
  selectedId,
  onSelect,
}: ProfileListProps) {
  const checkedRef = useRef<HTMLInputElement>(null);
  // La fenêtre s'ouvre pour ce choix : le clavier part du profil présélectionné, une seule fois.
  useEffect(() => checkedRef.current?.focus(), []);
  return (
    <fieldset className="flex flex-col gap-1">
      <legend className="sr-only">Profil</legend>
      {profiles.map((profile) => (
        <label
          key={profile.id}
          className="flex cursor-pointer items-start gap-3 rounded-(--rayon-controle) border border-transparent px-3 py-1.5 hover:bg-(--surface-relevee) has-checked:border-(--contour) has-checked:bg-(--accent-doux) has-focus-visible:outline-2 has-focus-visible:outline-(--focus)"
        >
          <input
            type="radio"
            name="profile"
            value={profile.id}
            checked={profile.id === selectedId}
            ref={profile.id === selectedId ? checkedRef : undefined}
            onChange={() => onSelect(profile.id)}
            aria-labelledby={`profile-${profile.id}`}
            aria-describedby={`profile-${profile.id}-detail`}
            className="mt-1 size-4 shrink-0 accent-(--accent) outline-none"
          />
          <span className="min-w-0">
            <span
              id={`profile-${profile.id}`}
              className="block text-base leading-tight font-semibold"
            >
              {profile.label}
            </span>
            <span
              id={`profile-${profile.id}-detail`}
              className="block text-sm leading-snug"
            >
              {profile.usage}
              <span className="block text-(--texte-secondaire)">
                {profile.effect}
              </span>
            </span>
          </span>
        </label>
      ))}
    </fieldset>
  );
}
