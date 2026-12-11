import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

// Seul point de passage entre la fenêtre « panel » (le panneau de l'icône) et le cœur Rust. Le cœur
// vérifie lui-même que chaque appel vient de cette fenêtre.

/** Un micro branché : son identifiant Windows (stable d'un lancement à l'autre) et son nom affiché. */
export type MicrophoneEntry = { id: string; name: string };

/** L'état que montre le panneau, construit par le cœur (la page n'a aucun état métier). */
export type PanelSnapshot = {
  effectsActive: boolean;
  /** Interrupteurs par effet : gardés tels quels quand le général est coupé. */
  ringEnabled: boolean;
  clickEffectsEnabled: boolean;
  keyDisplayEnabled: boolean;
  spotlightEnabled: boolean;
  isRecording: boolean;
  isPaused: boolean;
  typingEnabled: boolean;
  systemSoundEnabled: boolean;
  captionsEnabled: boolean;
  /** Interrupteur « Bulle caméra » : la bulle est montrée quand le général est actif aussi. */
  cameraEnabled: boolean;
  /** Vrai pendant l'ouverture ou la fermeture de la bulle : l'interrupteur est alors désactivé. */
  cameraBusy: boolean;
  /** Les micros branchés, relus par le cœur chaque seconde tant que le panneau est ouvert. */
  microphones: MicrophoneEntry[];
  /** La liste a été lue : avant, une liste vide veut dire « pas encore lue », pas « aucun micro ». */
  microphonesLoaded: boolean;
  /** L'identifiant du micro choisi ; `null` : le micro par défaut de Windows. */
  microphoneId: string | null;
  /** Le nom du micro choisi, gardé même s'il est débranché. */
  microphoneName: string | null;
  /** Le micro choisi n'est plus branché : la voix ira au micro par défaut de Windows. */
  microphoneMissing: boolean;
  /** Les préréglages (« Tutoriel » d'abord) et celui qui est actif. */
  presets: string[];
  activePreset: string;
  /** Un réglage a changé depuis le choix du préréglage actif : le panneau ajoute « (modifié) ». */
  presetModified: boolean;
};

/** Les seules actions que le cœur accepte du panneau ; toute autre est refusée. */
export type PanelAction =
  | "toggle_effects"
  | "toggle_ring"
  | "toggle_click_effects"
  | "toggle_key_display"
  | "toggle_spotlight"
  | "toggle_recording"
  | "toggle_pause"
  | "toggle_typing"
  | "toggle_system_sound"
  | "toggle_captions"
  | "toggle_camera_bubble"
  | "open_settings";

// Nom de l'événement envoyé par le cœur à chaque changement d'état (voir `panel_state.rs`).
const PANEL_STATE_EVENT = "panel-state";
// Niveau du micro choisi (un nombre de 0 à 1, 20 fois par seconde, panneau ouvert seulement).
const MIC_LEVEL_EVENT = "panel-mic-level";

/** L'état actuel ; `null` si le cœur ne répond pas comme prévu. */
export function fetchPanelSnapshot(): Promise<PanelSnapshot | null> {
  return invoke<PanelSnapshot | null>("panel_snapshot");
}

/** Écoute les changements d'état ; renvoie la fonction qui arrête l'écoute. */
export function listenPanelState(
  onChange: (snapshot: PanelSnapshot) => void,
): Promise<() => void> {
  return listen<PanelSnapshot>(PANEL_STATE_EVENT, (event) =>
    onChange(event.payload),
  );
}

/** Écoute le niveau du micro choisi ; renvoie la fonction qui arrête l'écoute. */
export function listenMicLevel(
  onLevel: (level: number) => void,
): Promise<() => void> {
  return listen<number>(MIC_LEVEL_EVENT, (event) => onLevel(event.payload));
}

/** Demande une action au cœur ; l'état qui en résulte revient par `listenPanelState`. */
export function sendPanelAction(action: PanelAction): Promise<void> {
  return invoke<void>("panel_action", { action });
}

/** Le micro choisi (`null` : le défaut de Windows). Le cœur refuse un identifiant hors de sa liste. */
export function chooseMicrophone(microphoneId: string | null): Promise<void> {
  return invoke<void>("panel_choose_microphone", { microphoneId });
}

/** Le préréglage choisi dans la liste : le cœur pose ses réglages aussitôt. Il refuse un nom qui n'existe plus. */
export function choosePreset(name: string): Promise<void> {
  return invoke<void>("panel_choose_preset", { name });
}

/** La hauteur du contenu, en points : le cœur replace le panneau au-dessus de l'icône, bas collé. */
export function resizePanel(height: number): Promise<void> {
  return invoke<void>("panel_resize", { height });
}

/** « Prompteur » : le cœur ouvre la fenêtre du prompteur, ou ramène devant celle qui est ouverte. */
export function openPrompter(): Promise<void> {
  return invoke<void>("open_prompter");
}

/** Échap : ferme le panneau. */
export function closePanel(): Promise<void> {
  return invoke<void>("close_panel");
}

/** « Quitter Wouzz » : la vidéo en cours est finalisée avant de quitter. */
export function quitFromPanel(): Promise<void> {
  return invoke<void>("quit_from_panel");
}
