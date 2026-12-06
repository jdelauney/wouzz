// L'état de la vérification du micro à l'étape 2 et la façon dont il change (fonction pure, sans
// interface ni cœur : elle se teste seule).

import type { MicCheckEvent } from "@/shared/lib/onboarding-api";

/** L'état de la vérification du micro, en variantes explicites. */
export type MicCheckState =
  | { status: "checking" }
  | { status: "ready"; name: string; level: number }
  | { status: "no-microphone" }
  | { status: "access-denied" }
  // L'écoute ou l'ouverture a échoué techniquement : on ne sait pas s'il y a un micro.
  | { status: "check-failed" };

export type MicCheckAction =
  | MicCheckEvent
  | { kind: "restart" }
  | { kind: "check-failed" };

// Un niveau n'a de sens que pour un micro trouvé ; hors de ce cas, il est ignoré (événement en retard).
export function micCheckReducer(
  state: MicCheckState,
  action: MicCheckAction,
): MicCheckState {
  switch (action.kind) {
    case "restart":
      return { status: "checking" };
    case "ready":
      return { status: "ready", name: action.name, level: 0 };
    case "level":
      return state.status === "ready"
        ? { ...state, level: action.level }
        : state;
    default:
      return { status: action.kind };
  }
}
