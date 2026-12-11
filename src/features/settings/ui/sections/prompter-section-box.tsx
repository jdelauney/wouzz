// Le cadre commun des sections de la rubrique « Prompteur » : un titre de niveau 2 et ses champs.
// Présentation seule.

import { useId } from "react";

type PrompterSectionBoxProps = {
  title: string;
  children: React.ReactNode;
};

export function PrompterSectionBox({
  title,
  children,
}: PrompterSectionBoxProps) {
  const titleId = useId();
  return (
    <section aria-labelledby={titleId} className="flex flex-col gap-2">
      <h2 id={titleId} className="mb-1 text-sm font-semibold text-(--texte)">
        {title}
      </h2>
      {children}
    </section>
  );
}
