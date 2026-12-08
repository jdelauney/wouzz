import type { ReactNode } from "react";
import { StartReminder } from "../composites/start-reminder";
import { STEP_INTRO_ID, STEP_TITLE_ID } from "../step-ids";

interface MicStepProps {
  /** Le bloc du micro (nom, jauge, états), posé entre le titre et le rappel ; vide tant qu'il n'existe pas. */
  children?: ReactNode;
  /** Le raccourci d'enregistrement en vigueur, pour le rappel. */
  recordShortcut: string;
}

// Étape 2 : le micro, puis le rappel de démarrage sous un filet.
export function MicStep({ children, recordShortcut }: MicStepProps) {
  return (
    <>
      <h1
        id={STEP_TITLE_ID}
        className="text-[2.074rem] leading-[1.15] font-semibold tracking-[-0.02em] text-balance"
      >
        Votre micro
      </h1>
      <p
        id={STEP_INTRO_ID}
        className="-mt-2 max-w-[60ch] text-(--texte-secondaire)"
      >
        Wouzz enregistre votre voix avec le micro par défaut de Windows.
      </p>
      {/* Emplacement du bloc micro : masqué tant qu'il est vide, sans trou dans la page. */}
      <div data-slot="mic-check" className="empty:hidden">
        {children}
      </div>
      <StartReminder recordShortcut={recordShortcut} />
    </>
  );
}
