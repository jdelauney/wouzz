// La rubrique « Préréglages » avec ses données : la liste lue à l'ouverture (et relue quand un préréglage est
// choisi ailleurs, par le panneau), le choix d'un préréglage, « Mettre à jour », « Renommer », « Supprimer » (confirmé dans la ligne), et l'enregistrement des
// réglages du moment sous un nom. Le cœur contrôle le nom et lit lui-même les réglages : la page n'envoie
// que le nom. Un refus arrive en message, la saisie reste dans le champ.

import { useCallback, useEffect, useState } from "react";
import { PresetsSection } from "@/features/settings/ui/sections/presets-section";
import {
  choosePreset,
  deletePreset,
  fetchPresets,
  listenPresetsChanged,
  type PresetsView,
  renamePreset,
  saveCurrentAsPreset,
  updatePreset,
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
    let stopListening: (() => void) | undefined;
    const read = () =>
      fetchPresets()
        .then((fresh) => {
          if (!isCancelled) setView(fresh);
        })
        .catch((error: unknown) => {
          console.error("réglages : préréglages illisibles", error);
          if (!isCancelled) setProblem(READ_FAILED);
        });
    // L'écoute d'abord, la lecture ensuite : aucun choix ne passe entre les deux.
    listenPresetsChanged(() => {
      read();
    })
      .then((stop) => {
        if (isCancelled) return stop();
        stopListening = stop;
        return read();
      })
      .catch((error: unknown) => {
        console.error("réglages : écoute impossible", error);
        read();
      });
    return () => {
      isCancelled = true;
      stopListening?.();
    };
  }, []);

  /** Choisir ou mettre à jour : le cœur répond par la liste à jour, ou par un message de refus. */
  const run = useCallback((action: () => Promise<PresetsView>) => {
    setProblem(null);
    setIsSaving(true);
    action()
      .then(setView)
      .catch((error: unknown) => {
        console.error("réglages : préréglage refusé", error);
        setProblem(messageOf(error));
      })
      .finally(() => setIsSaving(false));
  }, []);

  const choose = useCallback(
    (preset: string) => run(() => choosePreset(preset)),
    [run],
  );
  const update = useCallback(() => run(updatePreset), [run]);

  /** Renommer ou supprimer : la liste à jour remplace l'ancienne ; un refus revient en message pour la ligne. */
  const runRow = useCallback(
    (action: () => Promise<PresetsView>): Promise<string | null> => {
      setProblem(null);
      setIsSaving(true);
      return action()
        .then((fresh) => {
          setView(fresh);
          return null;
        })
        .catch((error: unknown) => {
          console.error("réglages : préréglage refusé", error);
          return messageOf(error);
        })
        .finally(() => setIsSaving(false));
    },
    [],
  );
  const rename = useCallback(
    (preset: string, newName: string) =>
      runRow(() => renamePreset(preset, newName)),
    [runRow],
  );
  const remove = useCallback(
    (preset: string) => runRow(() => deletePreset(preset)),
    [runRow],
  );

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

  return {
    view,
    name,
    isSaving,
    problem,
    save,
    changeName,
    choose,
    update,
    rename,
    remove,
  };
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
      isModified={presets.view.modified}
      max={presets.view.max}
      name={presets.name}
      problem={presets.problem}
      isSaving={presets.isSaving}
      onNameChange={presets.changeName}
      onSave={presets.save}
      onChoose={presets.choose}
      onUpdate={presets.update}
      onRename={presets.rename}
      onDelete={presets.remove}
    />
  );
}
