import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

// Seul point de passage entre la fenêtre « settings » (les Réglages des effets) et le cœur Rust. Le
// cœur vérifie lui-même que chaque appel vient de cette fenêtre.

/** Ce que les Réglages savent de Wouzz : seulement si un enregistrement est en cours. */
export type SettingsState = { isRecording: boolean };

// Nom de l'événement envoyé par le cœur à chaque changement d'état de l'enregistrement.
const SETTINGS_STATE_EVENT = "settings-state";

/** L'état actuel ; `null` si le cœur ne répond pas comme prévu. */
export function fetchSettingsState(): Promise<SettingsState | null> {
  return invoke<SettingsState | null>("settings_state");
}

/** Écoute les changements d'état ; renvoie la fonction qui arrête l'écoute. */
export function listenSettingsState(
  onChange: (state: SettingsState) => void,
): Promise<() => void> {
  return listen<SettingsState>(SETTINGS_STATE_EVENT, (event) =>
    onChange(event.payload),
  );
}

/** La croix et Échap : le cœur ferme la fenêtre ; les valeurs déjà réglées restent. */
export function closeSettings(): Promise<void> {
  return invoke<void>("close_settings");
}

/** Une pastille de la palette fixe, envoyée par le cœur : `id` est le nom écrit dans le fichier. */
export type PaletteEntry = { id: string; label: string; hex: string };

/** Les réglages de la rubrique « Anneau » (mêmes noms que dans `settings.json`). */
export type RingAppearance = {
  color: string;
  size: number;
  thickness: number;
  opacity: number;
};

/** Les réglages de la rubrique « Effets de clic ». */
export type ClicksAppearance = {
  left_color: string;
  right_color: string;
  size: number;
  duration_ms: number;
};

/** Où le bandeau des touches se pose : quatre valeurs, comme `KeysPosition` côté Rust. */
export type KeysPosition =
  | "bottom_center"
  | "bottom_left"
  | "bottom_right"
  | "top_center";

/** Les réglages de la rubrique « Affichage des touches ». */
export type KeysAppearance = {
  position: KeysPosition;
  text_size: number;
  duration_ms: number;
};

/** Les réglages de la rubrique « Projecteur ». */
export type SpotlightAppearance = { radius: number; darkness: number };

/** Les réglages de la rubrique « Zoom » : le grossissement de départ, en dixièmes (25 pour 2,5×). */
export type ZoomAppearance = { start_tenths: number };

/** Les réglages de la rubrique « Annotations ». */
export type AnnotationsAppearance = { color: string; thickness: number };

/** La forme de la bulle caméra : deux valeurs, comme `BubbleShape` côté Rust. */
export type BubbleShape = "round" | "rounded_square";

/** Les réglages de la rubrique « Bulle caméra » (la forme ; la caméra est gardée à part, par son nom). */
export type CameraAppearance = { shape: BubbleShape };

/** Tous les réglages d'apparence ; une rubrique de plus s'ajoute ici avec sa sous-structure. */
export type Appearance = {
  ring: RingAppearance;
  clicks: ClicksAppearance;
  keys: KeysAppearance;
  spotlight: SpotlightAppearance;
  zoom: ZoomAppearance;
  annotations: AnnotationsAppearance;
  camera: CameraAppearance;
};

export type AppearanceView = {
  appearance: Appearance;
  palette: PaletteEntry[];
};

/** Les réglages que le cœur accepte : une liste fermée, comme côté Rust (`Setting`). */
export type SettingId =
  | "ring_color"
  | "ring_size"
  | "ring_thickness"
  | "ring_opacity"
  | "clicks_left_color"
  | "clicks_right_color"
  | "clicks_size"
  | "clicks_duration"
  | "keys_position"
  | "keys_text_size"
  | "keys_duration"
  | "spotlight_radius"
  | "spotlight_darkness"
  | "zoom_start"
  | "annotations_color"
  | "annotations_thickness"
  | "camera_shape";

/** Les rubriques que « Rétablir » sait ramener (`Section` côté Rust). */
export type SectionId =
  | "ring"
  | "clicks"
  | "keys"
  | "spotlight"
  | "zoom"
  | "annotations"
  | "camera"
  | "recording";

export type SettingValue = number | string;

// Les commandes partent l'une après l'autre : sans cela, « garder » pourrait être traité avant la
// dernière valeur du curseur et écrire une valeur en retard.
let queue: Promise<unknown> = Promise.resolve();

function inOrder<T>(command: () => Promise<T>): Promise<T> {
  const result = queue.then(command, command);
  queue = result.catch(() => undefined);
  return result;
}

/** Les valeurs en cours et la palette, à l'ouverture. */
export function fetchAppearance(): Promise<AppearanceView> {
  return invoke<AppearanceView>("appearance_view");
}

/** Applique un réglage aussitôt, sans l'écrire ; le cœur borne la valeur et rend le résultat. */
export function applySetting(
  setting: SettingId,
  value: SettingValue,
): Promise<Appearance> {
  return inOrder(() => invoke<Appearance>("apply_setting", { setting, value }));
}

/** Garde les valeurs en cours dans le fichier : à la fin d'un geste, jamais à chaque valeur. */
export function commitAppearance(): Promise<void> {
  return inOrder(() => invoke<void>("commit_appearance"));
}

/** « Rétablir » : la rubrique reprend les valeurs du préréglage ; le cœur écrit le fichier. */
export function resetSection(section: SectionId): Promise<Appearance> {
  return inOrder(() => invoke<Appearance>("reset_section", { section }));
}

/** Les caméras branchées et celle qui est choisie (`null` : la caméra par défaut de Windows). */
export type CameraChoices = { cameras: string[]; chosen: string | null };

/** Les caméras branchées, lues par le cœur sur un fil à part, et le choix en cours. */
export function fetchCameraChoices(): Promise<CameraChoices> {
  return invoke<CameraChoices>("camera_choices");
}

/** Choisit la caméra de la bulle par son nom (`null` : la caméra par défaut) ; le cœur la garde aussitôt. */
export function chooseCamera(name: string | null): Promise<string | null> {
  return inOrder(() => invoke<string | null>("choose_camera", { name }));
}

/** Le dossier des vidéos choisi, ou `null` pour `Vidéos\Wouzz`. */
export function fetchVideoFolder(): Promise<string | null> {
  return invoke<string | null>("video_folder_view");
}

/**
 * Le cœur ouvre la boîte « Choisir un dossier » de Windows : la page n'envoie aucun chemin. Rend le
 * dossier gardé, ou `null` si la personne a annulé ; refuse avec un message sans chemin technique.
 */
export function pickVideoFolder(): Promise<string | null> {
  return invoke<string | null>("pick_video_folder");
}

/** La liste des préréglages (« Tutoriel » d'abord), celui qui est actif et le nombre maximal, lus par le cœur. */
export type PresetsView = {
  names: string[];
  active: string;
  /** Un réglage a changé depuis le choix du préréglage actif : « (modifié) ». */
  modified: boolean;
  max: number;
};

// Nom de l'événement envoyé par le cœur quand un préréglage est choisi (d'où que ce soit) ou mis à jour.
const PRESETS_CHANGED_EVENT = "settings-presets-changed";

/** Écoute les choix et mises à jour de préréglage ; renvoie la fonction qui arrête l'écoute. */
export function listenPresetsChanged(
  onChange: () => void,
): Promise<() => void> {
  return listen<null>(PRESETS_CHANGED_EVENT, () => onChange());
}

/** Les préréglages, à l'ouverture de la rubrique. */
export function fetchPresets(): Promise<PresetsView> {
  return invoke<PresetsView>("presets_view");
}

/**
 * Enregistre les réglages du moment sous ce nom. Le cœur lit lui-même les réglages et contrôle le nom :
 * il refuse (message en clair, sans détail technique) un nom vide, déjà pris, trop long, ou une 21e entrée.
 */
export function saveCurrentAsPreset(name: string): Promise<PresetsView> {
  return invoke<PresetsView>("save_preset", { name });
}

/** Choisit ce préréglage : le cœur pose aussitôt ses réglages (comme la liste du panneau). */
export function choosePreset(name: string): Promise<PresetsView> {
  return invoke<PresetsView>("choose_preset", { name });
}

/** « Mettre à jour » : les réglages du moment remplacent ceux du préréglage actif (refusé pour « Tutoriel »). */
export function updatePreset(): Promise<PresetsView> {
  return invoke<PresetsView>("update_preset");
}

/** Renomme un préréglage du créateur (mêmes règles de nom que l'enregistrement) ; refusé pour « Tutoriel ». */
export function renamePreset(
  name: string,
  newName: string,
): Promise<PresetsView> {
  return invoke<PresetsView>("rename_preset", { name, newName });
}

/** Supprime un préréglage du créateur, après la confirmation de la page ; supprimer l'actif rend « Tutoriel » actif. */
export function deletePreset(name: string): Promise<PresetsView> {
  return invoke<PresetsView>("delete_preset", { name });
}

/** Les actions de Wouzz qui ont un raccourci (`ShortcutAction` côté Rust). */
export type ShortcutActionId = "record" | "spotlight" | "zoom" | "annotate";

/** Une ligne de la rubrique « Raccourcis » : l'action, son nom, son raccourci écrit en clair (« Ctrl + Maj + G »). */
export type ShortcutRow = {
  action: ShortcutActionId;
  title: string;
  label: string;
  isDefault: boolean;
};

/** Ce que la page envoie : les modificateurs pressés et le code de touche virtuel. Le cœur contrôle tout. */
export type ShortcutKeys = {
  ctrl: boolean;
  alt: boolean;
  shift: boolean;
  win: boolean;
  key: number;
};

/** Les actions et leur raccourci, à l'ouverture de la rubrique. */
export function fetchShortcuts(): Promise<ShortcutRow[]> {
  return invoke<ShortcutRow[]>("shortcuts_view");
}

/** Début d'une capture : le cœur retire les raccourcis de Wouzz, pour qu'aucun ne se déclenche. */
export function beginShortcutCapture(): Promise<void> {
  return invoke<void>("begin_shortcut_capture");
}

/** Fin d'une capture sans attribution (Échap, perte du focus) : le cœur repose les raccourcis. */
export function endShortcutCapture(): Promise<void> {
  return invoke<void>("end_shortcut_capture");
}

/**
 * Attribue le raccourci pressé à l'action. Rend la liste à jour, ou refuse avec un message en clair (touche non
 * permise, déjà pris par Wouzz ou par une autre application) : l'ancien raccourci est alors gardé.
 */
export function assignShortcut(
  action: ShortcutActionId,
  shortcut: ShortcutKeys,
): Promise<ShortcutRow[]> {
  return invoke<ShortcutRow[]>("assign_shortcut", { action, shortcut });
}

/**
 * « Rétablir » : ramène le raccourci d'origine de l'action. Rend la liste à jour, ou refuse avec un message en
 * clair (l'origine est prise par une autre action ou une autre application) : le raccourci actuel est gardé.
 */
export function restoreShortcut(
  action: ShortcutActionId,
): Promise<ShortcutRow[]> {
  return invoke<ShortcutRow[]>("restore_shortcut", { action });
}

/** Le raccourci en vigueur d'une action, écrit en clair : lu par toute fenêtre de Wouzz (barre, accueil). */
export function fetchShortcutLabel(action: ShortcutActionId): Promise<string> {
  return invoke<string>("shortcut_label", { action });
}
