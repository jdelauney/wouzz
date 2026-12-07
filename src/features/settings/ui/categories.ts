// Les huit rubriques de la fenêtre Réglages, dans l'ordre de la barre latérale (spec d'US-016).

export type CategoryId =
  | "ring"
  | "clicks"
  | "keys"
  | "spotlight"
  | "zoom"
  | "annotations"
  | "camera"
  | "recording";

export type Category = { id: CategoryId; title: string };

export const CATEGORIES: readonly Category[] = [
  { id: "ring", title: "Anneau" },
  { id: "clicks", title: "Effets de clic" },
  { id: "keys", title: "Affichage des touches" },
  { id: "spotlight", title: "Projecteur" },
  { id: "zoom", title: "Zoom" },
  { id: "annotations", title: "Annotations" },
  { id: "camera", title: "Bulle caméra" },
  { id: "recording", title: "Enregistrement" },
];
