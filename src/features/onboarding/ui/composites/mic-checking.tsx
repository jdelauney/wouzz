import { MicGauge } from "@/shared/ui/mic-gauge";

// Vérification en cours : une roue à vitesse constante, la jauge vide qui pulse doucement ;
// « Terminer » est inactif quelques instants (le texte dit pourquoi).
export function MicChecking() {
  return (
    <div
      aria-busy="true"
      className="grid gap-3 rounded-(--rayon-carte) border border-(--filet) bg-(--surface) px-5 pt-4 pb-5"
    >
      <div className="flex items-center gap-3">
        <span
          aria-hidden="true"
          className="size-5 shrink-0 rounded-full border-2 border-(--filet) border-t-(--accent) [animation:mic-spin_0.9s_linear_infinite]"
        />
        <span role="status" className="grid min-w-0 flex-1">
          <strong className="font-semibold">Vérification du micro…</strong>
          <span className="text-sm text-(--texte-secondaire)">
            Wouzz cherche le micro par défaut de Windows. Quelques instants.
          </span>
        </span>
      </div>
      <MicGauge level={null} />
    </div>
  );
}
