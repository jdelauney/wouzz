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

/** Les six formes d'une annotation, dans l'ordre de la molette (`AnnotationShape` côté Rust). */
export type AnnotationShape =
  | "free"
  | "line"
  | "arrow"
  | "rectangle"
  | "rounded_rectangle"
  | "ellipse";

/** Les réglages de la rubrique « Annotations ». */
export type AnnotationsAppearance = {
  color: string;
  thickness: number;
  shape: AnnotationShape;
  /** Secondes avant l'effacement d'un trait terminé : 0 = « Jamais », sinon 2 à 10. */
  clear_after_secs: number;
};

/** La forme de la bulle caméra : quatre valeurs, comme `BubbleShape` côté Rust. */
export type BubbleShape = "round" | "rounded_square" | "rectangle" | "portrait";

/** La proportion (largeur : hauteur) du portrait, comme `PortraitRatio` côté Rust. */
export type PortraitRatio = "4_5" | "3_4" | "9_16";

/** Les réglages de la rubrique « Bulle caméra » (la forme, la proportion du portrait, l'ombre et le contour ; la caméra est gardée à part, par son nom). */
export type CameraAppearance = {
  shape: BubbleShape;
  portrait_ratio: PortraitRatio;
  shadow: boolean;
  /** Épaisseur du contour en px, de 0 (« Aucun ») à 12. */
  border_width: number;
  /** `graphite` ou l'`id` d'une pastille de la palette. */
  border_color: string;
  /** Arrondi des coins du carré, du rectangle et du portrait, de 0 à 100 %. */
  corner_percent: number;
  /** « Coller au bord » : un raccourci de coin pose la bulle contre les bords, sans marge. */
  stick_to_edge: boolean;
};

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
  /** Les pastilles du contour de la bulle : Graphite, puis la palette, choisies par le cœur. */
  border_palette: PaletteEntry[];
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
  | "annotations_shape"
  | "annotations_clear_after"
  | "camera_shape"
  | "camera_portrait_ratio"
  | "camera_shadow"
  | "camera_border_width"
  | "camera_border_color"
  | "camera_corner"
  | "camera_stick_to_edge";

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

/** Les six polices des sous-titres (`CaptionFont` côté Rust) : le nom est aussi celui de la police Windows. */
export type CaptionFont =
  | "Segoe UI"
  | "Arial"
  | "Calibri"
  | "Verdana"
  | "Georgia"
  | "Consolas";

/** Bornes de la taille des sous-titres, en pixels pour une vidéo de 1080 px de haut (`MIN_SIZE_PX`, `MAX_SIZE_PX`). */
export const CAPTION_SIZE_RANGE = { min: 24, max: 120 } as const;

/** Le style des sous-titres (mêmes noms que dans `settings.json`) ; le fond est « noir » ou l'`id` d'une pastille. */
export type CaptionStyle = {
  font: CaptionFont;
  /** Hauteur du texte en px (entier, 24 à 120), pour une vidéo de 1080 px de haut. */
  size: number;
  text_color: string;
  background: string;
  /** Opacité du fond en %, de 0 à 100 par pas de 5. */
  background_opacity: number;
};

/** Le style des sous-titres en cours, à l'ouverture de la rubrique « Sous-titres ». */
export function fetchCaptionStyle(): Promise<CaptionStyle> {
  return invoke<CaptionStyle>("caption_style_view");
}

/** Garde le style choisi : le cœur le borne, l'écrit et rend ce qu'il a gardé. */
export function saveCaptionStyle(style: CaptionStyle): Promise<CaptionStyle> {
  return inOrder(() => invoke<CaptionStyle>("save_caption_style", { style }));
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

// Nom de l'événement envoyé par le cœur après chaque changement de taille de la bulle (molette ou jauge).
const BUBBLE_SIZE_EVENT = "bubble-size";

/** La taille de la bulle en px : celle de la bulle ouverte, sinon la taille gardée. */
export function fetchBubbleSize(): Promise<number> {
  return invoke<number>("camera_bubble_size");
}

/** Règle la taille de la bulle ; le cœur la borne (120 à 800 px) et rend la taille réelle. */
export function setBubbleSize(diameter: number): Promise<number> {
  return inOrder(() => invoke<number>("set_camera_bubble_size", { diameter }));
}

/** Écoute les changements de taille de la bulle (molette comprise) ; renvoie la fonction qui arrête l'écoute. */
export function listenBubbleSize(
  onChange: (diameter: number) => void,
): Promise<() => void> {
  return listen<number>(BUBBLE_SIZE_EVENT, (event) => onChange(event.payload));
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
