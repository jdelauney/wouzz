import { PresetCard } from "../composites/preset-card";
import { STEP_INTRO_ID, STEP_TITLE_ID } from "../step-ids";

// Étape 1 : le préréglage « Tutoriel », déjà choisi, et ce qu'il active.
export function PresetStep() {
  return (
    <>
      <h1
        id={STEP_TITLE_ID}
        className="text-[2.074rem] leading-[1.15] font-semibold tracking-[-0.02em] text-balance"
      >
        Bienvenue dans Wouzz
      </h1>
      <p
        id={STEP_INTRO_ID}
        className="-mt-2 max-w-[60ch] text-(--texte-secondaire)"
      >
        Un préréglage règle les effets et la vidéo d'un seul coup.
      </p>
      <PresetCard />
      <p className="m-0 text-sm text-(--texte-secondaire)">
        Wouzz garde ce choix pour les lancements suivants.
      </p>
    </>
  );
}
