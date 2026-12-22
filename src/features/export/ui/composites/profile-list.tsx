import { useEffect, useId, useRef } from "react";
import type { ExportProfile } from "@/shared/lib/export-api";

interface ProfileListProps {
  profiles: ExportProfile[];
  selectedId: string;
  onSelect: (id: string) => void;
  /** Change quand le clavier doit revenir au profil choisi (profil enregistré). */
  focusRequest: number;
  /** Les réglages sont ouverts : la liste rétrécit et garde le profil choisi en vue. */
  isShrunk: boolean;
}

// Une ligne par profil : son nom, son usage et ce qu'il change. Des boutons d'option natifs : les
// flèches changent de profil et Entrée envoie le formulaire. Le choix se voit au bouton coché, au
// contour et au fond, pas seulement à la couleur. Une longue liste défile.
export function ProfileList({
  profiles,
  selectedId,
  onSelect,
  focusRequest,
  isShrunk,
}: ProfileListProps) {
  const checkedRef = useRef<HTMLInputElement>(null);
  // Un nom de profil peut contenir des espaces : il ne sert pas d'identifiant dans la page.
  const baseId = useId();
  // La fenêtre s'ouvre pour ce choix : le clavier part du profil présélectionné.
  // biome-ignore lint/correctness/useExhaustiveDependencies: chaque nouvelle demande redonne le focus
  useEffect(() => checkedRef.current?.focus(), [focusRequest]);
  useEffect(() => {
    if (isShrunk) checkedRef.current?.scrollIntoView?.({ block: "nearest" });
  }, [isShrunk]);
  return (
    <fieldset className="flex flex-col gap-1 p-0.5">
      <legend className="sr-only">Profil</legend>
      {profiles.map((profile, index) => (
        <label
          key={profile.id}
          className="flex shrink-0 cursor-pointer items-start gap-3 rounded-(--rayon-controle) border border-transparent px-3 py-1.5 hover:bg-(--surface-relevee) has-checked:border-(--contour) has-checked:bg-(--accent-doux) has-focus-visible:outline-2 has-focus-visible:outline-(--focus)"
        >
          <input
            type="radio"
            name="profile"
            value={profile.id}
            checked={profile.id === selectedId}
            ref={profile.id === selectedId ? checkedRef : undefined}
            onChange={() => onSelect(profile.id)}
            aria-labelledby={`${baseId}-${index}`}
            aria-describedby={`${baseId}-${index}-detail`}
            className="mt-1 size-4 shrink-0 accent-(--accent) focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-(--focus)"
          />
          <span className="min-w-0">
            <span
              id={`${baseId}-${index}`}
              className="block text-base leading-tight font-semibold wrap-anywhere"
            >
              {profile.label}
            </span>
            <span
              id={`${baseId}-${index}-detail`}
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
