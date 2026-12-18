// L'état des réglages d'apparence de la page : lu à l'ouverture, changé à chaque valeur (appliqué par
// le cœur aussitôt), gardé à la fin d'un geste. La page montre tout de suite la valeur choisie ; le
// cœur la borne et reste la seule source : après un refus ou un échec d'écriture, la page relit ses valeurs.

import { useCallback, useEffect, useState } from "react";
import {
  type AnnotationShape,
  type Appearance,
  type AppearanceView,
  applySetting,
  type BubbleShape,
  commitAppearance,
  fetchAppearance,
  type KeysPosition,
  listenPresetsChanged,
  type PortraitRatio,
  resetSection,
  type SectionId,
  type SettingId,
  type SettingValue,
} from "@/shared/lib/settings-api";

const READ_FAILED =
  "Les réglages n'ont pas pu être lus. Fermez et rouvrez les Réglages.";
const SAVE_FAILED =
  "Le réglage est appliqué, mais Wouzz n'a pas pu le garder : il sera perdu à la fermeture.";
const REFUSED = "Ce réglage n'a pas pu être appliqué.";

/** Écrit un réglage dans l'apparence : rend la forme du cœur (`Appearance`) avec ce seul champ changé. */
type SettingWriter = (
  appearance: Appearance,
  value: SettingValue,
) => Appearance;

/**
 * Une écriture par réglage, rangée par rubrique : chaque entrée dit où le réglage va (rubrique et champ)
 * et comment sa valeur est lue. Une table plutôt qu'une suite de conditions sur l'identifiant.
 */
const SETTING_WRITERS: Record<SettingId, SettingWriter> = {
  ring_color: (a, v) => ({ ...a, ring: { ...a.ring, color: String(v) } }),
  ring_size: (a, v) => ({ ...a, ring: { ...a.ring, size: Number(v) } }),
  ring_thickness: (a, v) => ({
    ...a,
    ring: { ...a.ring, thickness: Number(v) },
  }),
  ring_opacity: (a, v) => ({ ...a, ring: { ...a.ring, opacity: Number(v) } }),
  clicks_left_color: (a, v) => ({
    ...a,
    clicks: { ...a.clicks, left_color: String(v) },
  }),
  clicks_right_color: (a, v) => ({
    ...a,
    clicks: { ...a.clicks, right_color: String(v) },
  }),
  clicks_size: (a, v) => ({ ...a, clicks: { ...a.clicks, size: Number(v) } }),
  clicks_duration: (a, v) => ({
    ...a,
    clicks: { ...a.clicks, duration_ms: Number(v) },
  }),
  keys_position: (a, v) => ({
    ...a,
    keys: { ...a.keys, position: String(v) as KeysPosition },
  }),
  keys_text_size: (a, v) => ({
    ...a,
    keys: { ...a.keys, text_size: Number(v) },
  }),
  keys_duration: (a, v) => ({
    ...a,
    keys: { ...a.keys, duration_ms: Number(v) },
  }),
  spotlight_radius: (a, v) => ({
    ...a,
    spotlight: { ...a.spotlight, radius: Number(v) },
  }),
  spotlight_darkness: (a, v) => ({
    ...a,
    spotlight: { ...a.spotlight, darkness: Number(v) },
  }),
  zoom_start: (a, v) => ({
    ...a,
    zoom: { ...a.zoom, start_tenths: Number(v) },
  }),
  annotations_color: (a, v) => ({
    ...a,
    annotations: { ...a.annotations, color: String(v) },
  }),
  annotations_thickness: (a, v) => ({
    ...a,
    annotations: { ...a.annotations, thickness: Number(v) },
  }),
  annotations_shape: (a, v) => ({
    ...a,
    annotations: { ...a.annotations, shape: String(v) as AnnotationShape },
  }),
  annotations_clear_after: (a, v) => ({
    ...a,
    annotations: { ...a.annotations, clear_after_secs: Number(v) },
  }),
  camera_shadow: (a, v) => ({
    ...a,
    camera: { ...a.camera, shadow: Number(v) === 1 },
  }),
  camera_stick_to_edge: (a, v) => ({
    ...a,
    camera: { ...a.camera, stick_to_edge: Number(v) === 1 },
  }),
  camera_border_width: (a, v) => ({
    ...a,
    camera: { ...a.camera, border_width: Number(v) },
  }),
  camera_border_color: (a, v) => ({
    ...a,
    camera: { ...a.camera, border_color: String(v) },
  }),
  camera_corner: (a, v) => ({
    ...a,
    camera: { ...a.camera, corner_percent: Number(v) },
  }),
  camera_portrait_ratio: (a, v) => ({
    ...a,
    camera: { ...a.camera, portrait_ratio: String(v) as PortraitRatio },
  }),
  camera_shape: (a, v) => ({
    ...a,
    camera: { ...a.camera, shape: String(v) as BubbleShape },
  }),
};

/** Le réglage d'une rubrique, dans la forme du cœur (`Appearance`). */
function withSetting(
  appearance: Appearance,
  setting: SettingId,
  value: SettingValue,
): Appearance {
  return SETTING_WRITERS[setting](appearance, value);
}

/** Le cœur refuse parfois avec un message sans chemin technique : on le montre tel quel, sinon le texte général. */
function refusalOf(error: unknown): string {
  return typeof error === "string" && error.length > 0 ? error : REFUSED;
}

export function useAppearance() {
  const [view, setView] = useState<AppearanceView | null>(null);
  const [problem, setProblem] = useState<string | null>(null);

  const read = useCallback(() => {
    return fetchAppearance()
      .then(setView)
      .catch((error: unknown) => {
        console.error("réglages : lecture impossible", error);
        setProblem(READ_FAILED);
      });
  }, []);

  useEffect(() => {
    read();
  }, [read]);

  // Un préréglage choisi (par le panneau ou la liste) a posé d'autres valeurs : les rubriques les relisent.
  useEffect(() => {
    let isCancelled = false;
    let stopListening: (() => void) | undefined;
    listenPresetsChanged(() => {
      read();
    })
      .then((stop) => {
        if (isCancelled) return stop();
        stopListening = stop;
      })
      .catch((error: unknown) =>
        console.error("réglages : écoute des préréglages impossible", error),
      );
    return () => {
      isCancelled = true;
      stopListening?.();
    };
  }, [read]);

  const change = useCallback(
    (setting: SettingId, value: SettingValue) => {
      setProblem(null);
      setView((current) =>
        current
          ? {
              ...current,
              appearance: withSetting(current.appearance, setting, value),
            }
          : current,
      );
      applySetting(setting, value).catch((error: unknown) => {
        console.error("réglages : réglage refusé", error);
        setProblem(refusalOf(error));
        read();
      });
    },
    [read],
  );

  const commit = useCallback(() => {
    commitAppearance().catch((error: unknown) => {
      console.error("réglages : écriture impossible", error);
      setProblem(SAVE_FAILED);
    });
  }, []);

  /** Rend une promesse qui se tient quand le cœur a répondu, pour rafraîchir ce que la rubrique garde à part. */
  const reset = useCallback(
    (section: SectionId): Promise<void> => {
      setProblem(null);
      return resetSection(section)
        .then((appearance) =>
          setView((current) =>
            current ? { ...current, appearance } : current,
          ),
        )
        .catch((error: unknown) => {
          console.error("réglages : rétablissement impossible", error);
          setProblem(SAVE_FAILED);
          read();
        });
    },
    [read],
  );

  return { view, problem, change, commit, reset };
}
