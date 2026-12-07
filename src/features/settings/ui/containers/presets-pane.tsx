// La rubrique « Préréglages » avec ses données : la liste lue à l'ouverture, et l'enregistrement des
// réglages du moment sous un nom. Le cœur contrôle le nom et lit lui-même les réglages : la page n'envoie
// que le nom. Un refus arrive en message, la saisie reste dans le champ.

import { useCallback, useEffect, useState } from "react";
import { PresetsSection } from "@/features/settings/ui/sections/presets-section";
import {
  fetchPresets,
  type PresetsView,
  saveCurrentAsPreset,
} from "@/shared/lib/settings-api";

const READ_FAILED = "Les préréglages n'ont pas pu être lus.";
const SAVE_FAILED = "Le préréglage n'a pas pu être enregistré.";

/** Le cœur répond par un message en clair : on le montre tel quel, sinon un texte général. */
function messageOf(error: unknown): string {
  return typeof error === "string" && error.length > 0 ? error : SAVE_FAILED;
}

function usePresets() {
  const [view, setView] = useState<PresetsView | null>(null);
  const [name, setName] = useState("");
  const [isSaving, setIsSaving] = useState(false);
  const [problem, setProblem] = useState<string | null>(null);

  useEffect(() => {
    let isCancelled = false;
    fetchPresets()
      .then((read) => {
        if (!isCancelled) setView(read);
      })
      .catch((error: unknown) => {
        console.error("réglages : préréglages illisibles", error);
        if (!isCancelled) setProblem(READ_FAILED);
      });
    return () => {
      isCancelled = true;
    };
  }, []);

  const save = useCallback(() => {
    setProblem(null);
    setIsSaving(true);
    saveCurrentAsPreset(name)
      .then((saved) => {
        setView(saved);
        setName("");
      })
      .catch((error: unknown) => {
        console.error("réglages : préréglage refusé", error);
        setProblem(messageOf(error));
      })
      .finally(() => setIsSaving(false));
  }, [name]);

  const changeName = useCallback((next: string) => {
    setName(next);
    setProblem(null);
  }, []);

  return { view, name, isSaving, problem, save, changeName };
}

export function PresetsPane() {
  const presets = usePresets();
  if (presets.view === null) {
    return presets.problem ? (
      <p role="alert" className="text-sm text-(--erreur)">
        {presets.problem}
      </p>
    ) : null;
  }
  return (
    <PresetsSection
      names={presets.view.names}
      active={presets.view.active}
      max={presets.view.max}
      name={presets.name}
      problem={presets.problem}
      isSaving={presets.isSaving}
      onNameChange={presets.changeName}
      onSave={presets.save}
    />
  );
}
