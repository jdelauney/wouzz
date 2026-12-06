import "../recording.css";

const DIGITS = [
  { value: 3, delaySeconds: 0 },
  { value: 2, delaySeconds: 1 },
  { value: 1, delaySeconds: 2 },
] as const;

const DIGIT_CLASSES =
  "col-start-1 row-start-1 font-mono text-7xl leading-none font-medium text-(--texte)";

interface CountdownDigitsProps {
  /** Chiffre à montrer fixe, sans transition (« réduire les animations ») ; `null` : les trois chiffres s'animent. */
  fixedDigit: number | null;
}

// Présentation seule : le disque et ses chiffres « 3, 2, 1 ». Le libellé lu par les lecteurs d'écran
// est porté par le disque ; les chiffres sont décoratifs.
export function CountdownDigits({ fixedDigit }: CountdownDigitsProps) {
  return (
    <div
      role="status"
      aria-label="L'enregistrement commence dans 3 secondes"
      className="grid size-32 place-items-center rounded-full bg-(--surface) [box-shadow:var(--ombre-flottante)]"
    >
      {fixedDigit === null ? (
        DIGITS.map(({ value, delaySeconds }) => (
          <span
            key={value}
            aria-hidden="true"
            className={`${DIGIT_CLASSES} opacity-0`}
            style={{
              animation: `countdown-digit 3s var(--courbe-entree) ${delaySeconds}s 1`,
            }}
          >
            {value}
          </span>
        ))
      ) : (
        <span aria-hidden="true" className={DIGIT_CLASSES}>
          {fixedDigit}
        </span>
      )}
    </div>
  );
}
