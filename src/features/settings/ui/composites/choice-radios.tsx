// Un choix parmi quelques valeurs fermées (position du bandeau des touches), en boutons radio : flèches
// du clavier, une seule valeur choisie, signalée par le contour et le fond, pas seulement la couleur.
// Présentation seule : la valeur et le callback viennent de la section.

import { RadioGroup } from "radix-ui";
import { useId } from "react";

export type Choice = { id: string; label: string };

type ChoiceRadiosProps = {
  label: string;
  choices: readonly Choice[];
  selectedId: string;
  onSelect: (id: string) => void;
};

export function ChoiceRadios({
  label,
  choices,
  selectedId,
  onSelect,
}: ChoiceRadiosProps) {
  const labelId = useId();
  return (
    <div className="grid grid-cols-[8rem_minmax(0,1fr)] items-center gap-4">
      <span id={labelId} className="text-sm text-(--texte)">
        {label}
      </span>
      <RadioGroup.Root
        aria-labelledby={labelId}
        value={selectedId}
        onValueChange={onSelect}
        orientation="horizontal"
        className="flex flex-wrap gap-2"
      >
        {choices.map((choice) => (
          <RadioGroup.Item
            key={choice.id}
            value={choice.id}
            className="h-(--cible) cursor-pointer rounded-(--rayon-controle) border border-(--contour) bg-(--surface-relevee) px-3 text-sm text-(--texte) outline-none focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-(--focus) data-[state=checked]:border-2 data-[state=checked]:border-(--texte) data-[state=checked]:bg-(--accent-doux)"
          >
            {choice.label}
          </RadioGroup.Item>
        ))}
      </RadioGroup.Root>
    </div>
  );
}
