interface MicGaugeProps {
  /** Niveau de crête de 0 (silence) à 1 (voix très forte) ; `null` pendant la vérification (jauge vide qui pulse). */
  level: number | null;
  /** Le texte visible qui nomme la jauge (« Dites Bonjour… »). */
  labelId?: string;
}

// Un rail de paliers : le trait violet se remplit selon la voix. Les paliers sont les filets de la surface posés par-dessus.
const RAIL =
  "relative h-4 overflow-hidden rounded-(--rayon-controle) bg-(--surface-relevee) after:absolute after:inset-0 after:content-[''] after:[background:repeating-linear-gradient(90deg,transparent_0_0.75rem,var(--surface)_0.75rem_0.875rem)]";

function describe(percent: number): string {
  return percent > 5
    ? "Le micro capte votre voix"
    : "Le micro n'entend rien pour l'instant";
}

// Jauge `meter` : le niveau est une valeur qui change, pas une annonce ; le lecteur d'écran la lit
// seulement si on l'interroge (la jauge n'est pas une zone « live », donc rien 20 fois par seconde).
export function MicGauge({ level, labelId }: MicGaugeProps) {
  if (level === null) {
    return (
      <div
        aria-hidden="true"
        className={`${RAIL} after:hidden [animation:mic-wait_1.2s_linear_infinite_alternate]`}
      />
    );
  }
  const percent = Math.round(level * 100);
  return (
    // biome-ignore lint/a11y/useSemanticElements: la maquette stylise la jauge à paliers, ce que `<meter>` natif ne permet pas
    <div
      role="meter"
      aria-labelledby={labelId}
      aria-valuemin={0}
      aria-valuemax={100}
      aria-valuenow={percent}
      aria-valuetext={describe(percent)}
      className={RAIL}
    >
      <span
        className="absolute inset-0 origin-left bg-(--accent) transition-transform duration-75 ease-linear"
        style={{ transform: `scaleX(${level})` }}
      />
    </div>
  );
}
