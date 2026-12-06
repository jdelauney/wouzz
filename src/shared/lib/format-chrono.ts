const SECONDS_PER_MINUTE = 60;

/** Chrono « 04:12 » : minutes et secondes écoulées, en chasse fixe. */
export function formatChrono(totalSeconds: number): string {
  const seconds = Math.max(0, Math.floor(totalSeconds));
  const minutes = Math.floor(seconds / SECONDS_PER_MINUTE);
  const rest = seconds % SECONDS_PER_MINUTE;
  return `${String(minutes).padStart(2, "0")}:${String(rest).padStart(2, "0")}`;
}
