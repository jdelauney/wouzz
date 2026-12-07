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

/** D'où vient la demande : la case « Sous-titres » du menu, ou « Créer une version sous-titrée ». */
export type CaptionModelOrigin = "checkbox" | "version";

/** Où en est la fenêtre : annonce du téléchargement, téléchargement en cours, ou échec. */
export interface CaptionModelState {
  phase: "ask" | "downloading" | "failed";
  /** Avancement du téléchargement, de 0 à 100. */
  percent: number;
  problem: CaptionModelProblem | null;
  /** Taille annoncée avant le téléchargement, en Mo. */
  sizeMegabytes: number;
  /** D'où vient la demande : la fin du message d'échec n'est pas la même. */
  origin: CaptionModelOrigin;
}

/** Les échecs : ce qui s'est passé, puis la fin du message selon l'origine de la demande. */
const CAPTION_MODEL_FAILURES: Record<
  CaptionModelProblem,
  { title: string; cause: string; checkbox: string; version: string }
> = {
  offline: {
    title: "Pas de connexion Internet",
    cause:
      "Une connexion est nécessaire une seule fois, pour télécharger le modèle des sous-titres.",
    checkbox:
      "Rien n'a été gardé et « Sous-titres » reste décoché : connectez-vous, puis cochez-le de nouveau.",
    version:
      "Rien n'a été créé : connectez-vous, puis réessayez « Créer une version sous-titrée ».",
  },
  interrupted: {
    title: "Téléchargement interrompu",
    cause: "La connexion s'est coupée avant la fin.",
    checkbox:
      "Rien n'a été gardé et « Sous-titres » reste décoché : cochez-le de nouveau pour réessayer.",
    version: "Rien n'a été créé : réessayez « Créer une version sous-titrée ».",
  },
  unavailable: {
    title: "Modèle indisponible",
    cause: "Le serveur n'a pas pu fournir le modèle.",
    checkbox:
      "Rien n'a été gardé et « Sous-titres » reste décoché : réessayez un peu plus tard.",
    version:
      "Rien n'a été créé : réessayez « Créer une version sous-titrée » un peu plus tard.",
  },
  corrupted: {
    title: "Fichier reçu invalide",
    cause: "Le fichier reçu n'est pas celui attendu : il a été effacé.",
    checkbox:
      "« Sous-titres » reste décoché : cochez-le de nouveau pour réessayer.",
    version: "Rien n'a été créé : réessayez « Créer une version sous-titrée ».",
  },
  cancelled: {
    title: "Téléchargement annulé",
    cause: "Le téléchargement a été annulé.",
    checkbox:
      "Rien n'a été gardé sur votre PC et « Sous-titres » reste décoché.",
    version:
      "Rien n'a été créé : réessayez « Créer une version sous-titrée » pour télécharger le modèle.",
  },
  disk: {
    title: "Place insuffisante",
    cause: "Le modèle n'a pas pu être écrit sur le disque.",
    checkbox:
      "Rien n'a été gardé et « Sous-titres » reste décoché : libérez de la place, puis cochez-le de nouveau.",
    version:
      "Rien n'a été créé : libérez de la place, puis réessayez « Créer une version sous-titrée ».",
  },
};

/** Le titre et le texte d'un échec, avec la fin qui convient à l'origine de la demande. */
export function captionModelFailureText(
  problem: CaptionModelProblem,
  origin: CaptionModelOrigin,
): { title: string; text: string } {
  const failure = CAPTION_MODEL_FAILURES[problem];
  const ending = origin === "version" ? failure.version : failure.checkbox;
  return { title: failure.title, text: `${failure.cause} ${ending}` };
}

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
