import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

// Seul point de passage entre la fenêtre « caption-model » et le cœur Rust. Le cœur vérifie lui-même
// que l'appel vient de cette fenêtre ; la page n'envoie jamais d'adresse ni de nom de fichier.

// Nom de l'événement envoyé par le cœur à chaque changement d'état (voir `model_window.rs`).
const CAPTION_MODEL_STATE_EVENT = "caption-model-state";

/** Pourquoi le téléchargement a raté : une liste fermée, c'est le seul mot que le cœur envoie. */
export type CaptionModelProblem =
  | "offline"
  | "interrupted"
  | "unavailable"
  | "corrupted"
  | "cancelled"
  | "disk";

/** Où en est la fenêtre : annonce du téléchargement, téléchargement en cours, ou échec. */
export interface CaptionModelState {
  phase: "ask" | "downloading" | "failed";
  /** Avancement du téléchargement, de 0 à 100. */
  percent: number;
  problem: CaptionModelProblem | null;
  /** Taille annoncée avant le téléchargement, en Mo. */
  sizeMegabytes: number;
}

/** Les messages d'échec : jamais de code d'erreur, toujours une piste. */
export const CAPTION_MODEL_MESSAGES: Record<
  CaptionModelProblem,
  { title: string; text: string }
> = {
  offline: {
    title: "Pas de connexion Internet",
    text: "Une connexion est nécessaire une seule fois, pour télécharger le modèle des sous-titres. Rien n'a été gardé et « Sous-titres » reste décoché : connectez-vous, puis cochez-le de nouveau.",
  },
  interrupted: {
    title: "Téléchargement interrompu",
    text: "La connexion s'est coupée avant la fin. Rien n'a été gardé et « Sous-titres » reste décoché : cochez-le de nouveau pour réessayer.",
  },
  unavailable: {
    title: "Modèle indisponible",
    text: "Le serveur n'a pas pu fournir le modèle. Rien n'a été gardé et « Sous-titres » reste décoché : réessayez un peu plus tard.",
  },
  corrupted: {
    title: "Fichier reçu invalide",
    text: "Le fichier reçu n'est pas celui attendu : il a été effacé. « Sous-titres » reste décoché : cochez-le de nouveau pour réessayer.",
  },
  cancelled: {
    title: "Téléchargement annulé",
    text: "Rien n'a été gardé sur votre PC et « Sous-titres » reste décoché.",
  },
  disk: {
    title: "Place insuffisante",
    text: "Le modèle n'a pas pu être écrit sur le disque. Rien n'a été gardé et « Sous-titres » reste décoché : libérez de la place, puis cochez-le de nouveau.",
  },
};

/** L'état en cours, côté fenêtre « caption-model » ; `null` sans fenêtre en cours. */
export function fetchCaptionModelState(): Promise<CaptionModelState | null> {
  return invoke<CaptionModelState | null>("caption_model_state");
}

/** « Télécharger » : le seul geste qui ouvre le réseau. */
export function startCaptionModelDownload(): Promise<void> {
  return invoke<void>("start_caption_model_download");
}

/** « Annuler » (annonce ou téléchargement), « Fermer » (message) ou Échap. */
export function cancelCaptionModel(): Promise<void> {
  return invoke<void>("cancel_caption_model");
}

/** Écoute les changements d'état. Renvoie la fonction qui arrête l'écoute. */
export function listenCaptionModelState(
  onChange: (state: CaptionModelState) => void,
): Promise<() => void> {
  return listen<CaptionModelState>(CAPTION_MODEL_STATE_EVENT, (event) =>
    onChange(event.payload),
  );
}
