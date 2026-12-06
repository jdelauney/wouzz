interface OnboardingProgressProps {
  /** Étape en cours, à partir de 1. */
  step: number;
  stepCount: number;
  /** Nom court de l'étape en cours (« Le préréglage »). */
  stepName: string;
}

// « 1 / 2 » en chiffres à chasse fixe, le nom de l'étape, et un trait par étape (violet = faite ou en cours).
export function OnboardingProgress({
  step,
  stepCount,
  stepName,
}: OnboardingProgressProps) {
  const dashes = Array.from({ length: stepCount }, (_, index) => index + 1);
  return (
    <div className="flex items-center gap-3 px-6 pt-4">
      <p className="m-0 flex items-baseline gap-2">
        <span className="sr-only">
          Étape {step} sur {stepCount} :
        </span>
        <span
          aria-hidden="true"
          className="font-mono text-sm leading-none font-medium text-(--texte)"
        >
          {step} / {stepCount}
        </span>
        <span className="text-sm text-(--texte-secondaire)">{stepName}</span>
      </p>
      <ol aria-hidden="true" className="m-0 ml-auto flex list-none gap-1 p-0">
        {dashes.map((dash) => (
          <li
            key={dash}
            className={`h-1 w-9 rounded-full ${dash <= step ? "bg-(--accent)" : "bg-(--filet)"}`}
          />
        ))}
      </ol>
    </div>
  );
}
