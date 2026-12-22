// La rubrique « À propos » : la version installée, « Vérifier les mises à jour » et sa réponse, puis
// l'interrupteur de la vérification au lancement.
// Présentation seule : les valeurs et les callbacks viennent du container.

import { SwitchField } from "@/features/settings/ui/composites/switch-field";
import type { UpdateState } from "@/shared/lib/updates-api";
import { Button } from "@/shared/ui/button";

const FAILURE_MESSAGE =
  "Impossible de vérifier les mises à jour. Vérifiez votre connexion, puis réessayez.";
const STARTUP_CHECK_LABEL = "Vérifier les mises à jour au lancement";
const PRIVACY_NOTE =
  "Wouzz demande à GitHub le numéro de la dernière version ; aucune de vos données n'est envoyée.";

type AboutSectionProps = {
  update: UpdateState;
  /** `null` tant que le choix n'est pas lu. */
  isStartupCheckEnabled: boolean | null;
  onToggleStartupCheck: (isEnabled: boolean) => void;
  onCheck: () => void;
  onOpenPage: () => void;
};

export function AboutSection({
  update,
  isStartupCheckEnabled,
  onToggleStartupCheck,
  onCheck,
  onOpenPage,
}: AboutSectionProps) {
  const isChecking = update.status === "checking";
  return (
    <div className="flex flex-col items-start gap-3">
      <div className="grid grid-cols-[8rem_minmax(0,1fr)] items-center gap-4">
        <span className="text-sm text-(--texte)">Version installée</span>
        <span className="font-mono text-sm text-(--texte-secondaire)">
          {update.installed}
        </span>
      </div>
      <Button
        type="button"
        variant="outline"
        disabled={isChecking}
        onClick={onCheck}
        className="h-(--cible) cursor-pointer px-4 text-sm"
      >
        {isChecking ? "Vérification…" : "Vérifier les mises à jour"}
      </Button>
      {/* Toujours là : un lecteur d'écran n'annonce que ce qui change dans une zone déjà présente. */}
      <div role="status" className="text-sm">
        {update.status === "upToDate" && "Wouzz est à jour"}
        {update.status === "available" && (
          <Button
            type="button"
            variant="link"
            className="h-(--cible) cursor-pointer px-0 text-sm underline"
            onClick={onOpenPage}
          >
            Version {update.version} disponible
          </Button>
        )}
      </div>
      {update.status === "failed" && (
        <p role="alert" className="text-sm text-(--erreur)">
          {FAILURE_MESSAGE}
        </p>
      )}
      {isStartupCheckEnabled !== null && (
        <SwitchField
          label={STARTUP_CHECK_LABEL}
          description={PRIVACY_NOTE}
          checked={isStartupCheckEnabled}
          onChange={onToggleStartupCheck}
        />
      )}
    </div>
  );
}
