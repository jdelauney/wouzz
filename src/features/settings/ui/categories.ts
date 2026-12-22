// Les rubriques de la fenêtre Réglages, dans l'ordre de la barre latérale : « Préréglages » en tête (US-017),
// puis une rubrique par effet (spec d'US-016), « À propos » en dernier (US-041).

export type CategoryId =
  | "presets"
  | "ring"
  | "clicks"
  | "keys"
  | "spotlight"
  | "zoom"
  | "annotations"
  | "camera"
  | "captions"
  | "prompter"
  | "recording"
  | "shortcuts"
  | "about";

export type Category = { id: CategoryId; title: string };

export const CATEGORIES: readonly Category[] = [
  { id: "presets", title: "Préréglages" },
  { id: "ring", title: "Anneau" },
  { id: "clicks", title: "Effets de clic" },
  { id: "keys", title: "Affichage des touches" },
  { id: "spotlight", title: "Projecteur" },
  { id: "zoom", title: "Zoom" },
  { id: "annotations", title: "Annotations" },
  { id: "camera", title: "Bulle caméra" },
  { id: "captions", title: "Sous-titres" },
  { id: "prompter", title: "Prompteur" },
  { id: "recording", title: "Enregistrement" },
  { id: "shortcuts", title: "Raccourcis" },
  { id: "about", title: "À propos" },
];
