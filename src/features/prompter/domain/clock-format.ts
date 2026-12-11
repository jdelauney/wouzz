export function formatClock(ms: number): string {
  const total = Math.max(0, Math.floor(ms / 1000));
  const heures = Math.floor(total / 3600);
  const minutes = Math.floor((total % 3600) / 60);
  const secondes = total % 60;

  const mm = heures > 0 ? String(minutes).padStart(2, "0") : String(minutes);
  const ss = String(secondes).padStart(2, "0");

  return heures > 0 ? `${heures}:${mm}:${ss}` : `${mm}:${ss}`;
}
