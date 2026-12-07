// La rubrique « Préréglages » avec ses données : la liste lue à l'ouverture (et relue quand un préréglage est
// choisi ailleurs, par le panneau), le choix d'un préréglage, « Mettre à jour », « Renommer », « Supprimer » (confirmé dans la ligne), et l'enregistrement des
// réglages du moment sous un nom. Le cœur contrôle le nom et lit lui-même les réglages : la page n'envoie
// que le nom. Un refus de création reste sous le champ « Nom » ; un refus de « Choisir » ou « Mettre à jour » reste sous la liste.

import { useEffect, useState } from "react";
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

type SetView = (view: PresetsView) => void;
type SetProblem = (message: string | null) => void;
/** Une action du cœur : rend le message de refus, `null` si elle a réussi. */
type Run = (action: () => Promise<PresetsView>) => Promise<string | null>;

/** Le cœur répond par un message en clair : on le montre tel quel, sinon un texte général. */
function messageOf(error: unknown): string {
  return typeof error === "string" && error.length > 0 ? error : SAVE_FAILED;
}

/** Lance une action du cœur : sa liste à jour remplace l'ancienne ; son refus rend le message. */
function settle(
  action: () => Promise<PresetsView>,
  onView: SetView,
): Promise<string | null> {
  return action()
    .then((fresh) => {
      onView(fresh);
      return null;
    })
    .catch((error: unknown) => {
      console.error("réglages : préréglage refusé", error);
      return messageOf(error);
    });
}

/** Lit les préréglages, puis les relit à chaque changement ; rend la fonction qui arrête l'écoute. */
function watchPresets(onView: SetView, onProblem: SetProblem): () => void {
  let isCancelled = false;
  let stopListening: (() => void) | undefined;
  const read = () =>
    fetchPresets()
      .then((fresh) => {
        if (isCancelled) return;
        // Une lecture réussie efface l'échec précédent, même quand la liste était déjà affichée.
        onProblem(null);
        onView(fresh);
      })
      .catch((error: unknown) => {
        console.error("réglages : préréglages illisibles", error);
        if (!isCancelled) onProblem(READ_FAILED);
      });
  // L'écoute d'abord, la lecture ensuite : aucun choix ne passe entre les deux.
  listenPresetsChanged(read)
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
}

/** La liste et sa lecture : la liste lue à l'ouverture, remplacée à chaque réponse du cœur. */
function usePresetsView() {
  const [view, setView] = useState<PresetsView | null>(null);
  const [readProblem, setReadProblem] = useState<string | null>(null);
  useEffect(() => watchPresets(setView, setReadProblem), []);
  return { view, setView, readProblem };
}

/** Les actions de la liste : « Choisir », « Mettre à jour », « Renommer », « Supprimer ». */
function usePresetActions(setView: SetView) {
  const [isSaving, setIsSaving] = useState(false);
  const [listProblem, setListProblem] = useState<string | null>(null);

  /** Une nouvelle action efface le refus précédent de la liste. */
  const run: Run = (action) => {
    setListProblem(null);
    setIsSaving(true);
    return settle(action, setView).finally(() => setIsSaving(false));
  };
  /** Choisir ou mettre à jour : un refus revient sous la liste. */
  const runInList = (action: () => Promise<PresetsView>) => {
    run(action).then(setListProblem);
  };
  const choose = (preset: string) => runInList(() => choosePreset(preset));
  const update = () => runInList(updatePreset);
  const rename = (preset: string, newName: string) =>
    run(() => renamePreset(preset, newName));
  const remove = (preset: string) => run(() => deletePreset(preset));

  return { run, isSaving, listProblem, choose, update, rename, remove };
}

/** Le champ « Nom » : un refus de création reste sous le champ, et la saisie est gardée. */
function usePresetForm(run: Run) {
  const [name, setName] = useState("");
  const [problem, setProblem] = useState<string | null>(null);
  const save = () => {
    setProblem(null);
    run(() => saveCurrentAsPreset(name)).then((refusal) => {
      if (refusal === null) setName("");
      else setProblem(refusal);
    });
  };
  const changeName = (next: string) => {
    setName(next);
    setProblem(null);
  };
  return { name, problem, save, changeName };
}

/** Les préréglages n'ont pas pu être lus : le message prend la place de la rubrique. */
function PresetsReadState({ problem }: { problem: string | null }) {
  if (problem === null) return null;
  return (
    <p role="alert" className="text-sm text-(--erreur)">
      {problem}
    </p>
  );
}

export function PresetsPane() {
  const { view, setView, readProblem } = usePresetsView();
  const actions = usePresetActions(setView);
  const form = usePresetForm(actions.run);
  if (view === null) return <PresetsReadState problem={readProblem} />;
  return (
    <>
      <PresetsReadState problem={readProblem} />
      <PresetsSection
        names={view.names}
        active={view.active}
        isModified={view.modified}
        max={view.max}
        name={form.name}
        problem={form.problem}
        listProblem={actions.listProblem}
        isSaving={actions.isSaving}
        onNameChange={form.changeName}
        onSave={form.save}
        onChoose={actions.choose}
        onUpdate={actions.update}
        onRename={actions.rename}
        onDelete={actions.remove}
      />
    </>
  );
}
