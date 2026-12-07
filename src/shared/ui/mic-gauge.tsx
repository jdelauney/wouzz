// La jauge du niveau du micro, partagée par l'accueil (rail à paliers) et le panneau (barre fine).
// Présentation seule : elle reçoit le niveau et ne l'écoute pas elle-même.

type MicGaugeVariant = "default" | "compact";

interface MicGaugeProps {
  /** Niveau de crête de 0 (silence) à 1 (voix très forte) ; `null` pendant la vérification (jauge vide qui pulse). */
  level: number | null;
  /** Le texte visible qui nomme la jauge (« Dites Bonjour… »). */
  labelId?: string;
  /** `default` : le rail à paliers de l'accueil ; `compact` : la barre fine de 6 px du panneau. */
  variant?: MicGaugeVariant;
}

// Un rail de paliers : le trait violet se remplit selon la voix. Les paliers sont les filets de la surface posés par-dessus.
const RAIL =
  "relative h-4 overflow-hidden rounded-(--rayon-controle) bg-(--surface-relevee) after:absolute after:inset-0 after:content-[''] after:[background:repeating-linear-gradient(90deg,transparent_0_0.75rem,var(--surface)_0.75rem_0.875rem)]";

// La barre fine du panneau : sans paliers, 6 px de haut.
const COMPACT_RAIL =
  "relative h-1.5 overflow-hidden rounded-full bg-(--surface-relevee)";

const RAILS: Record<MicGaugeVariant, string> = {
  default: RAIL,
  compact: COMPACT_RAIL,
};

function describe(percent: number): string {
  return percent > 5
    ? "Le micro capte votre voix"
    : "Le micro n'entend rien pour l'instant";
}

// Jauge `meter` : le niveau est une valeur qui change, pas une annonce ; le lecteur d'écran la lit
// seulement si on l'interroge (la jauge n'est pas une zone « live », donc rien 20 fois par seconde).
export function MicGauge({
  level,
  labelId,
  variant = "default",
}: MicGaugeProps) {
  const rail = RAILS[variant];
  if (level === null) {
    return (
      <div
        aria-hidden="true"
        className={`${rail} after:hidden [animation:mic-wait_1.2s_linear_infinite_alternate]`}
      />
    );
  }
  const percent = Math.round(level * 100);
  return (
    // biome-ignore lint/a11y/useSemanticElements: la maquette stylise la jauge, ce que `<meter>` natif ne permet pas
    <div
      role="meter"
      aria-labelledby={labelId}
      aria-valuemin={0}
      aria-valuemax={100}
      aria-valuenow={percent}
      aria-valuetext={describe(percent)}
      className={rail}
    >
      <span
        className="absolute inset-0 origin-left bg-(--accent) transition-transform duration-75 ease-linear"
        style={{ transform: `scaleX(${level})` }}
      />
    </div>
  );
}
