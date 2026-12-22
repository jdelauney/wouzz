// Barre d'avancement avec son pourcentage, pour les téléchargements annoncés.

interface ProgressBarProps {
  /** Ce qui avance, pour les lecteurs d'écran. */
  label: string;
  /** De 0 à 100. */
  percent: number;
}

export function ProgressBar({ label, percent }: ProgressBarProps) {
  return (
    <div className="flex items-center gap-3">
      <div
        role="progressbar"
        aria-label={label}
        aria-valuemin={0}
        aria-valuemax={100}
        aria-valuenow={percent}
        className="h-2 flex-1 overflow-hidden rounded-full bg-(--filet)"
      >
        <div
          className="h-full rounded-full bg-(--accent)"
          style={{ width: `${percent}%` }}
        />
      </div>
      <span className="w-10 text-right text-sm tabular-nums">{percent} %</span>
    </div>
  );
}
