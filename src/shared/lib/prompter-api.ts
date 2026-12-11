import { invoke } from "@tauri-apps/api/core";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";

// Seul point de passage entre la fenêtre « prompter » et le cœur Rust. Le cœur reconnaît la fenêtre à
// son nom, revérifie chaque borne et garde le texte dans `prompter.json`, sur ce PC seulement.

/** Le nombre de caractères du texte au plus : le cœur refuse au-delà (voir `MAX_TEXT_CHARS`). */
export const MAX_TEXT_CHARS = 20_000;

/** Où la lecture s'est arrêtée : quelques mots autour, pour la retrouver après une retouche du texte. */
export type PrompterProgress = {
  wordIndex: number;
  contextSnippet: string[];
  contextOffset: number;
  sectionTitle: string;
};

/** Ce que garde le prompteur : le texte et la position de lecture (les préférences sont à part). */
export type PrompterDocument = {
  text: string;
  progress: PrompterProgress;
};

// Nom de l'événement envoyé par le cœur (voir `prompter_window.rs`) : Alt + F4 sur la fenêtre.
const CLOSE_REQUESTED_EVENT = "prompter-close-requested";
// Envoyé par le raccourci global « lire ou mettre en pause » (voir `toggle_prompter_playback`).
const TOGGLE_EVENT = "prompter-toggle";
// Envoyé par le raccourci global « revenir au début » (voir `restart_prompter_playback`).
const RESTART_EVENT = "prompter-restart";

/** Le document gardé, ou celui d'origine si rien n'est gardé. */
export function fetchPrompterDocument(): Promise<PrompterDocument> {
  return invoke<PrompterDocument>("prompter_document");
}

/** Garde le document ; échoue avec un message lisible si le cœur le refuse (l'ancien est gardé). */
export function savePrompterDocument(
  document: PrompterDocument,
): Promise<void> {
  return invoke<void>("save_prompter_document", { document });
}

/** Ferme le prompteur ; le texte doit déjà être gardé. */
export function closePrompter(): Promise<void> {
  return invoke<void>("close_prompter");
}

/**
 * Écoute la demande de fermeture venue d'ailleurs que de la croix (Alt + F4) : la fenêtre ne se ferme
 * pas seule, la page garde d'abord le texte. Renvoie la fonction qui arrête l'écoute.
 */
export function listenCloseRequested(
  onRequested: () => void,
): Promise<() => void> {
  return getCurrentWebviewWindow().listen(CLOSE_REQUESTED_EVENT, () =>
    onRequested(),
  );
}

/** Écoute le raccourci global « lire ou mettre en pause ». Renvoie la fonction qui arrête l'écoute. */
export function listenToggleRequested(
  onRequested: () => void,
): Promise<() => void> {
  return getCurrentWebviewWindow().listen(TOGGLE_EVENT, () => onRequested());
}

/** Écoute le raccourci global « revenir au début ». Renvoie la fonction qui arrête l'écoute. */
export function listenRestartRequested(
  onRequested: () => void,
): Promise<() => void> {
  return getCurrentWebviewWindow().listen(RESTART_EVENT, () => onRequested());
}

/** Met le prompteur en plein écran, ou le rend à sa taille ; renvoie le nouvel état. */
export function togglePrompterFullscreen(): Promise<boolean> {
  return invoke<boolean>("toggle_prompter_fullscreen");
}
