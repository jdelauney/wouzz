import { getCurrentWindow } from "@tauri-apps/api/window";
import React from "react";
import ReactDOM from "react-dom/client";
import { App } from "@/app/app";
import { CameraBubbleWindow } from "@/app/camera-bubble/camera-bubble";
import { CameraWarningWindow } from "@/app/camera-warning/camera-warning";
import { CaptionModelWindow } from "@/app/caption-model/caption-model";
import { CaptionsEditorWindow } from "@/app/captions-editor/captions-editor";
import { CaptionsPromptWindow } from "@/app/captions-prompt/captions-prompt";
import { ExportChoiceWindow } from "@/app/export-choice/export-choice";
import { FinishWindow } from "@/app/finish/finish";
import { MicWarningWindow } from "@/app/mic-warning/mic-warning";
import { OnboardingWindow } from "@/app/onboarding/onboarding";
import { PanelWindow } from "@/app/panel/panel";
import { PrompterWindow } from "@/app/prompter/prompter";
import { CountdownWindow } from "@/app/recording-bar/countdown-window";
import { RecordingBarWindow } from "@/app/recording-bar/recording-bar-window";
import { SettingsWindow } from "@/app/settings/settings";
import { FINISH_WINDOW_PREFIX } from "@/shared/lib/finish-api";
import "@/styles/theme.css";

// Une même page sert toutes les fenêtres de Wouzz : le cœur nomme chaque fenêtre qu'il crée,
// et ce nom choisit l'écran à afficher.
const CONTROL_SCREENS: Record<string, React.ComponentType> = {
  countdown: CountdownWindow,
  "resume-countdown": CountdownWindow,
  "recording-bar": RecordingBarWindow,
  "mic-warning": MicWarningWindow,
  "camera-bubble": CameraBubbleWindow,
  "camera-warning": CameraWarningWindow,
  "caption-model": CaptionModelWindow,
  "captions-prompt": CaptionsPromptWindow,
  "captions-editor": CaptionsEditorWindow,
  "export-choice": ExportChoiceWindow,
  onboarding: OnboardingWindow,
  panel: PanelWindow,
  prompter: PrompterWindow,
  settings: SettingsWindow,
};

// Hors de Wouzz (page ouverte dans un navigateur), il n'y a pas de fenêtre Tauri : écran par défaut.
const windowLabel =
  "__TAURI_INTERNALS__" in window ? getCurrentWindow().label : "";
// Une fenêtre de fin par vidéo : `finish-1`, `finish-2`…
const Screen = windowLabel.startsWith(FINISH_WINDOW_PREFIX)
  ? FinishWindow
  : (CONTROL_SCREENS[windowLabel] ?? App);

// Les fenêtres de contrôle sont transparentes : leur page ne doit pas avoir de fond.
if (Screen !== App) {
  document.documentElement.dataset.controlWindow = "";
}

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <Screen />
  </React.StrictMode>,
);
