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
