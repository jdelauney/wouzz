// La barre latérale des Réglages : une rubrique par effet. Tab parcourt les rubriques, Entrée ou Espace
// ouvre celle qui a le focus ; les flèches haut et bas (et Début, Fin) changent de rubrique en
// déplaçant le focus avec elle. Présentation seule : la rubrique ouverte et son changement viennent du container.

import { type KeyboardEvent, useRef } from "react";
import type { Category, CategoryId } from "@/features/settings/ui/categories";

type SettingsSidebarProps = {
  categories: readonly Category[];
  selectedId: CategoryId;
  onSelect: (id: CategoryId) => void;
};

/** L'indice de la rubrique visée par une touche de navigation ; `null` pour toute autre touche. */
function targetIndex(key: string, current: number, count: number) {
  switch (key) {
    case "ArrowDown":
      return (current + 1) % count;
    case "ArrowUp":
      return (current - 1 + count) % count;
    case "Home":
      return 0;
    case "End":
      return count - 1;
    default:
      return null;
  }
}

export function SettingsSidebar({
  categories,
  selectedId,
  onSelect,
}: SettingsSidebarProps) {
  const buttons = useRef<(HTMLButtonElement | null)[]>([]);

  const onKeyDown = (event: KeyboardEvent<HTMLElement>, index: number) => {
    const target = targetIndex(event.key, index, categories.length);
    if (target === null) return;
    event.preventDefault();
    onSelect(categories[target].id);
    buttons.current[target]?.focus();
  };

  return (
    <nav
      aria-label="Rubriques des Réglages"
      className="flex min-h-0 flex-col gap-1 overflow-y-auto border-r border-(--filet) bg-(--surface) p-2"
    >
      {categories.map((category, index) => {
        const isSelected = category.id === selectedId;
        return (
          <button
            key={category.id}
            ref={(element) => {
              buttons.current[index] = element;
            }}
            type="button"
            aria-current={isSelected ? "true" : undefined}
            onClick={() => onSelect(category.id)}
            onKeyDown={(event) => onKeyDown(event, index)}
            className={`flex min-h-(--cible) cursor-pointer items-center rounded-(--rayon-controle) border-l-2 px-3 text-left text-sm transition-[background-color,color] duration-(--duree-rapide) ease-(--courbe-entree) hover:bg-(--surface-relevee) focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-(--focus) ${isSelected ? "border-(--accent) bg-(--surface-relevee) text-(--texte)" : "border-transparent text-(--texte-secondaire)"}`}
          >
            {category.title}
          </button>
        );
      })}
    </nav>
  );
}
