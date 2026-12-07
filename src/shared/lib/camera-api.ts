import { invoke } from "@tauri-apps/api/core";

// Seul point de passage entre la page de la bulle caméra et le cœur Rust. Le cœur vérifie
// lui-même que l'appel vient de la fenêtre « camera-bubble ».

/** Le sens d'un cran de molette : la page n'envoie jamais une taille, le cœur la borne (120 à 400 px). */
export type WheelDirection = "grow" | "shrink";

/** Un cran de molette sur la bulle : le cœur la grandit ou la rétrécit autour de son centre. */
export function resizeCameraBubble(direction: WheelDirection): Promise<void> {
  return invoke<void>("resize_camera_bubble", { direction });
}

/** Molette vers le haut (deltaY négatif) = grandir ; vers le bas = rétrécir ; sans mouvement vertical, rien. */
export function wheelDirection(deltaY: number): WheelDirection | null {
  if (deltaY < 0) return "grow";
  if (deltaY > 0) return "shrink";
  return null;
}

/** Pourquoi la webcam ne s'allume pas : une liste fermée, c'est le seul mot que le cœur reçoit. */
export type CameraProblem =
  | "not-found"
  | "in-use"
  | "access-denied"
  | "unavailable";

/**
 * Le nom d'une erreur de `getUserMedia` donne la raison : aucune webcam, webcam prise, accès
 * refusé par Windows ; tout le reste (nom inconnu, valeur qui n'est pas une erreur) est « indisponible ».
 */
export function cameraProblemFrom(error: unknown): CameraProblem {
  const name = (error as { name?: unknown } | null)?.name;
  if (name === "NotFoundError") return "not-found";
  if (name === "NotReadableError") return "in-use";
  if (name === "NotAllowedError") return "access-denied";
  return "unavailable";
}

/** Le texte du message : jamais de code d'erreur ni de nom de périphérique. */
export const CAMERA_MESSAGES: Record<
  CameraProblem,
  { title: string; text: string }
> = {
  "not-found": {
    title: "Aucune caméra trouvée",
    text: "Branchez une webcam, puis cochez de nouveau « Bulle caméra » dans le menu de l'icône de Wouzz.",
  },
  "in-use": {
    title: "La caméra est utilisée par une autre application",
    text: "Fermez l'application qui s'en sert (réunion, application Caméra…), puis cochez de nouveau « Bulle caméra ».",
  },
  "access-denied": {
    title: "Windows bloque la caméra",
    text: "Pour afficher votre visage, autorisez les applications de bureau à utiliser la caméra dans les paramètres de confidentialité de Windows, puis cochez de nouveau « Bulle caméra ».",
  },
  unavailable: {
    title: "Caméra utilisée ou indisponible",
    text: "La caméra n'a pas pu s'allumer. Vérifiez qu'elle est branchée et qu'aucune autre application ne s'en sert, puis cochez de nouveau « Bulle caméra ».",
  },
};

/** La bulle dit au cœur que la webcam ne marche pas : il la ferme, décoche la case et montre le message. */
export function reportCameraProblem(problem: CameraProblem): Promise<void> {
  return invoke<void>("report_camera_problem", { problem });
}

/** Le message en cours, côté fenêtre « camera-warning » ; `null` sans message. */
export function fetchCameraProblem(): Promise<CameraProblem | null> {
  return invoke<CameraProblem | null>("camera_warning_problem");
}

export function closeCameraWarning(): Promise<void> {
  return invoke<void>("close_camera_warning");
}

/** Ouvre la page « Confidentialité > Caméra » de Windows, puis ferme le message. */
export function openCameraSettings(): Promise<void> {
  return invoke<void>("open_camera_settings");
}
