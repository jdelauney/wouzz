import { invoke } from "@tauri-apps/api/core";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";

// Les préférences du prompteur, partagées par deux fenêtres : les Réglages (rubrique « Prompteur ») et le
// prompteur lui-même. Mêmes champs, bornes et valeurs d'origine que le projet « prompter ». Le cœur
// revérifie tout et prévient les deux fenêtres à chaque changement.

export type BlendMode =
  | "normal"
  | "multiply"
  | "screen"
  | "overlay"
  | "difference"
  | "luminosity";

export type LayerStyle = {
  color: string;
  /** Entre 0 et 1. */
  opacity: number;
  blendMode: BlendMode;
};

export type PrompterAppearance = {
  background: string;
  fontFamily: string;
  fontSize: number;
  lineHeight: number;
  textColor: string;
  /** Lignes de chaque côté de la ligne de repère. */
  maxLines: number;
  align: "left" | "center";
  paddingX: number;
  /** Estompage, en % de la hauteur. */
  mask: { top: number; bottom: number };
  cueLine: { visible: boolean; position: number };
  mirror: boolean;
  /** Opacité de toute la fenêtre (texte compris), de 0,2 à 1 : jamais invisible. Propre à Wouzz. */
  windowOpacity: number;
  /** Opacité du fond seul, de 0 (on voit l'écran derrière) à 1. Propre à Wouzz. */
  backgroundOpacity: number;
  /** Opacité du texte seul, de 0,2 à 1. Propre à Wouzz. */
  textOpacity: number;
};

export type PrompterPlayback = {
  wpm: number;
  granularity: "word" | "line" | "karaoke";
  motion: "scroll" | "fade";
  countdownSec: number;
  verticalLayers: {
    read: LayerStyle;
    band: LayerStyle & { height: number };
    ahead: LayerStyle;
  };
  tokenColors: { spoken: string; current: string; ahead: string };
  highlight: {
    enabled: boolean;
    scope: "word" | "line";
    fill: string;
    /** « auto » ou une couleur. */
    textOnFill: string;
  };
};

export type PrompterPreferences = {
  appearance: PrompterAppearance;
  playback: PrompterPlayback;
};

/** Bornes répétées par l'interface ; le cœur les revérifie. */
export const PROMPTER_RANGES = {
  fontSize: { min: 8, max: 400, step: 1 },
  lineHeight: { min: 0.8, max: 4, step: 0.1 },
  maxLines: { min: 1, max: 30, step: 1 },
  paddingX: { min: 0, max: 600, step: 1 },
  percent: { min: 0, max: 100, step: 1 },
  wpm: { min: 20, max: 600, step: 5 },
  countdownSec: { min: 0, max: 10, step: 1 },
  opacity: { min: 0, max: 1, step: 0.05 },
  windowOpacity: { min: 0.2, max: 1, step: 0.05 },
  backgroundOpacity: { min: 0, max: 1, step: 0.05 },
  textOpacity: { min: 0.2, max: 1, step: 0.05 },
  bandHeight: { min: 1, max: 100, step: 1 },
} as const;

/** Valeurs d'origine, en attendant la réponse du cœur (qui porte les mêmes). */
export const DEFAULT_PROMPTER_PREFERENCES: PrompterPreferences = {
  appearance: {
    background: "#0a0a0a",
    fontFamily: "Inter",
    fontSize: 48,
    lineHeight: 1.5,
    textColor: "#f5f5f5",
    maxLines: 5,
    align: "center",
    paddingX: 64,
    mask: { top: 25, bottom: 25 },
    cueLine: { visible: true, position: 50 },
    mirror: false,
    windowOpacity: 1,
    backgroundOpacity: 1,
    textOpacity: 1,
  },
  playback: {
    wpm: 140,
    granularity: "line",
    motion: "scroll",
    countdownSec: 3,
    verticalLayers: {
      read: { color: "#000000", opacity: 0.6, blendMode: "normal" },
      band: {
        color: "#ffffff",
        opacity: 0.06,
        blendMode: "overlay",
        height: 10,
      },
      ahead: { color: "#000000", opacity: 0.35, blendMode: "normal" },
    },
    tokenColors: { spoken: "#6b7280", current: "#ffffff", ahead: "#d4d4d8" },
    highlight: {
      enabled: false,
      scope: "word",
      fill: "#2563eb",
      textOnFill: "auto",
    },
  },
};

// Envoyé par le cœur aux deux fenêtres après chaque enregistrement accepté.
const PREFERENCES_CHANGED_EVENT = "prompter-preferences-changed";

export function fetchPrompterPreferences(): Promise<PrompterPreferences> {
  return invoke<PrompterPreferences>("prompter_preferences");
}

/** Garde les préférences ; échoue avec un message lisible si le cœur les refuse (les anciennes restent). */
export function savePrompterPreferences(
  preferences: PrompterPreferences,
): Promise<void> {
  return invoke<void>("save_prompter_preferences", { preferences });
}

/** Écoute les changements faits dans l'autre fenêtre. Renvoie la fonction qui arrête l'écoute. */
export function listenPrompterPreferences(
  onChanged: (preferences: PrompterPreferences) => void,
): Promise<() => void> {
  return getCurrentWebviewWindow().listen<PrompterPreferences>(
    PREFERENCES_CHANGED_EVENT,
    (event) => onChanged(event.payload),
  );
}
