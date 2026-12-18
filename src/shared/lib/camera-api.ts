import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { CSSProperties } from "react";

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

/** La forme de la bulle : quatre valeurs, comme `BubbleShape` côté Rust (le portrait est déjà proportionné par le cœur). */
export type BubbleShape = "round" | "rounded_square" | "rectangle" | "portrait";

/** Ce que la bulle doit montrer, décidé par les Réglages : sa forme, son ombre, son contour et le nom de la caméra voulue (`null` : la caméra par défaut). */
export type BubbleLook = {
  shape: BubbleShape;
  /** Marge d'ombre autour de la bulle, en pixels physiques (0 : sans ombre). */
  shadowMargin: number;
  /** Épaisseur du contour en pixels CSS, pris à l'intérieur de la bulle (0 : aucun contour). */
  borderWidth: number;
  /** Couleur du contour, `#rrggbb`, choisie par le cœur. */
  borderColor: string;
  /** Arrondi des coins du carré, du rectangle et du portrait, de 0 à 100 % (le rond l'ignore). */
  cornerPercent: number;
  cameraName: string | null;
  /** La webcam couvre tout l'écran (US-032) : un rectangle plein, sans bordure ni ombre, qu'on ne glisse pas. */
  isFullscreen: boolean;
};

// Nom de l'événement envoyé par le cœur quand la forme ou la caméra change dans les Réglages.
const BUBBLE_LOOK_EVENT = "bubble-look";

/** La forme et la caméra voulues, lues à l'ouverture de la bulle. */
export function fetchBubbleLook(): Promise<BubbleLook> {
  return invoke<BubbleLook>("bubble_look");
}

/** Écoute les changements de forme ou de caméra ; renvoie la fonction qui arrête l'écoute. */
export function listenBubbleLook(
  onChange: (look: BubbleLook) => void,
): Promise<() => void> {
  return listen<BubbleLook>(BUBBLE_LOOK_EVENT, (event) =>
    onChange(event.payload),
  );
}

/** La caméra choisie n'est pas branchée : le cœur prévient le créateur (il connaît le nom, la page n'envoie rien). */
export function reportCameraChoiceMissing(): Promise<void> {
  return invoke<void>("report_camera_choice_missing");
}

// WebView2 ajoute parfois l'identifiant matériel au nom : « Caméra USB Lumo (046d:0825) ».
const HARDWARE_SUFFIX = /\s*\([0-9a-f]{4}:[0-9a-f]{4}\)$/i;

/** Un nom comparable : sans suffixe matériel, sans casse, sans espaces en trop. */
function normalizeCameraName(text: string): string {
  return text.replace(HARDWARE_SUFFIX, "").trim().toLowerCase();
}

/** Le nom vu par la WebView est-il celui que Media Foundation a donné (au suffixe matériel et à la casse près) ? */
export function labelMatches(label: string, name: string): boolean {
  const wanted = normalizeCameraName(name);
  return wanted !== "" && normalizeCameraName(label) === wanted;
}

/**
 * Correspondance souple : l'un des deux noms contient l'autre (« NVIDIA Broadcast » et
 * « NVIDIA Broadcast Camera »). Un nom vide (WebView sans accès, libellés cachés) ne correspond à rien.
 */
function labelMatchesLoosely(label: string, name: string): boolean {
  const have = normalizeCameraName(label);
  const wanted = normalizeCameraName(name);
  if (have === "" || wanted === "") return false;
  return have.includes(wanted) || wanted.includes(have);
}

/**
 * La caméra de ce nom parmi celles de la WebView : le nom exact d'abord (au suffixe et à la casse près),
 * sinon un nom qui contient l'autre ; `undefined` si elle n'est pas branchée.
 */
export function findCameraByName(
  devices: readonly MediaDeviceInfo[],
  name: string,
): MediaDeviceInfo | undefined {
  const cameras = devices.filter((device) => device.kind === "videoinput");
  return (
    cameras.find((device) => labelMatches(device.label, name)) ??
    cameras.find((device) => labelMatchesLoosely(device.label, name))
  );
}

/**
 * Le cadre de la bulle dans la page. La fenêtre déborde de la bulle de la marge d'ombre (`shadowMargin`,
 * en pixels physiques, donc divisée par l'échelle de l'écran) ; la bulle est le cadre intérieur. Ses
 * coins sont ronds pour un disque ; pour les autres formes, un rayon de plus petit côté × arrondi / 200
 * (comme la découpe du cœur, dont le diamètre d'angle est plus petit côté × arrondi / 100 : 0 % donne des
 * coins droits, 100 % des côtés courts en demi-cercle), le même sur les quatre coins. L'ombre est proportionnelle à la marge :
 * elle y tient toujours, à toute échelle. Le contour est une bordure du cadre : prise à l'intérieur,
 * elle ne change ni la taille ni la place de la bulle (l'image rétrécit dedans).
 */
export function bubbleFrame(
  look: BubbleLook,
  pixelRatio: number,
): CSSProperties {
  // Plein écran : la fenêtre est tout l'écran, l'image la remplit (recadrée par `object-cover`).
  if (look.isFullscreen) {
    return { inset: 0, borderRadius: 0, borderWidth: 0, boxShadow: "none" };
  }
  const margin = look.shadowMargin / pixelRatio;
  return {
    "--marge-ombre": `${margin}px`,
    borderWidth: `${look.borderWidth}px`,
    borderColor: look.borderColor,
    inset: "var(--marge-ombre)",
    borderRadius:
      look.shape === "round"
        ? "9999px"
        : `calc((min(100vw, 100vh) - 2 * var(--marge-ombre)) * ${look.cornerPercent / 200})`,
    boxShadow:
      look.shadowMargin > 0
        ? "0 calc(var(--marge-ombre) * 0.15) calc(var(--marge-ombre) * 0.5) rgb(0 0 0 / 0.5)"
        : "none",
  } as CSSProperties;
}

/**
 * Le rayon de la vidéo : celui du cadre moins l'épaisseur du contour (le rayon du bord intérieur). Sans
 * lui, l'image dépasserait dans les coins : WebView2 ne découpe pas la vidéo par le `overflow-hidden`
 * du cadre. Le rayon ne descend jamais sous 0 (un contour épais sur des coins peu arrondis). Le disque,
 * le plein écran et l'absence de contour gardent le rayon du cadre.
 */
export function bubbleVideoRadius(
  look: BubbleLook,
  frame: CSSProperties,
): CSSProperties["borderRadius"] {
  if (look.isFullscreen || look.shape === "round" || look.borderWidth === 0) {
    return frame.borderRadius;
  }
  return `max(0px, calc(${frame.borderRadius} - ${look.borderWidth}px))`;
}
