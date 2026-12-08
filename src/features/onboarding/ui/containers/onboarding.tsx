import { useEffect, useState } from "react";
import { notifyOnboardingReady } from "@/shared/lib/onboarding-api";
import { useShortcutLabel } from "@/shared/lib/use-shortcut-label";
import { OnboardingFooter } from "../composites/onboarding-footer";
import { OnboardingProgress } from "../composites/onboarding-progress";
import { OnboardingTitleBar } from "../composites/onboarding-title-bar";
import { MicCheck } from "../sections/mic-check";
import { MicStep } from "../sections/mic-step";
import { PresetStep } from "../sections/preset-step";
import { STEP_INTRO_ID, STEP_TITLE_ID } from "../step-ids";
import { useMicCheck } from "./use-mic-check";
import { useOnboardingCommands } from "./use-onboarding-commands";
import "../../../recording/ui/recording.css";
import "../onboarding.css";

const STEP_NAMES = ["Le préréglage", "Le micro"];
const STEP_COUNT = STEP_NAMES.length;
/** Avant la réponse du cœur : le raccourci d'origine de « Enregistrer ou arrêter ». */
const RECORD_SHORTCUT_ORIGIN = "Ctrl + Maj + R";

// Orchestration de l'accueil du premier lancement : l'étape en cours, « Suivant » et « Précédent »,
// puis « Terminer » (le cœur mémorise l'accueil, montre l'icône et ferme la fenêtre) ou la croix
// (le cœur ferme Wouzz). Pas d'Échap : fermer l'accueil ferme Wouzz, ce n'est pas un geste anodin.
// Fenêtre de contrôle : le cœur la protège de la capture avant de la montrer.
export function Onboarding() {
  const [step, setStep] = useState(1);
  const [isShown, setIsShown] = useState(false);
  const { isBusy, finish, quit, openSettings } = useOnboardingCommands();
  // Le raccourci réglé dans « Raccourcis », pas celui d'origine.
  const recordShortcut = useShortcutLabel("record", RECORD_SHORTCUT_ORIGIN);

  // Le cœur montre la fenêtre une fois le contenu affiché : jamais de fenêtre vide ; l'animation
  // d'ouverture démarre à ce moment, pas pendant que la fenêtre est encore cachée.
  useEffect(() => {
    notifyOnboardingReady()
      .then(() => setIsShown(true))
      .catch((error) => {
        console.error("accueil : le cœur n'a pas été prévenu", error);
      });
  }, []);

  const isLast = step === STEP_COUNT;
  const { state: mic, recheck } = useMicCheck(isLast);
  return (
    <div
      role="dialog"
      aria-modal="true"
      aria-labelledby={STEP_TITLE_ID}
      aria-describedby={STEP_INTRO_ID}
      className={`grid h-screen w-screen grid-rows-[auto_auto_minmax(0,1fr)_auto] overflow-hidden rounded-(--rayon-carte) border border-(--filet) bg-(--fond) text-(--texte) ${isShown ? "[animation:onboarding-enter_var(--duree-lente)_var(--courbe-entree)_both]" : "opacity-0"}`}
    >
      <OnboardingTitleBar isBusy={isBusy} onClose={quit} />
      <OnboardingProgress
        step={step}
        stepCount={STEP_COUNT}
        stepName={STEP_NAMES[step - 1]}
      />
      <main className="grid content-start gap-4 overflow-y-auto px-6 pt-5 pb-6">
        {isLast ? (
          <MicStep recordShortcut={recordShortcut}>
            <MicCheck
              state={mic}
              onRecheck={recheck}
              onOpenSettings={openSettings}
            />
          </MicStep>
        ) : (
          <PresetStep />
        )}
      </main>
      <OnboardingFooter
        isFirst={step === 1}
        isLast={isLast}
        isFinishDisabled={mic.status === "checking"}
        isBusy={isBusy}
        onPrevious={() => setStep(step - 1)}
        onNext={() => setStep(step + 1)}
        onFinish={finish}
      />
    </div>
  );
}
