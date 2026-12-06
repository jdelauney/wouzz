import { describe, expect, it } from "vitest";
import { type MicCheckState, micCheckReducer } from "./mic-check-state";

const CHECKING: MicCheckState = { status: "checking" };

describe("micCheckReducer", () => {
  it("le micro trouvé donne son nom, puis la jauge suit les niveaux", () => {
    const ready = micCheckReducer(CHECKING, { kind: "ready", name: "Micro" });
    expect(ready).toEqual({ status: "ready", name: "Micro", level: 0 });

    expect(micCheckReducer(ready, { kind: "level", level: 0.4 })).toEqual({
      status: "ready",
      name: "Micro",
      level: 0.4,
    });
  });

  it("un niveau en retard n'ouvre pas la jauge hors d'un micro trouvé", () => {
    expect(micCheckReducer(CHECKING, { kind: "level", level: 0.9 })).toBe(
      CHECKING,
    );
  });

  it("aucun micro et accès refusé sont deux états à part", () => {
    expect(micCheckReducer(CHECKING, { kind: "no-microphone" })).toEqual({
      status: "no-microphone",
    });
    expect(micCheckReducer(CHECKING, { kind: "access-denied" })).toEqual({
      status: "access-denied",
    });
  });

  it("un échec technique n'est pas « aucun micro »", () => {
    expect(micCheckReducer(CHECKING, { kind: "check-failed" })).toEqual({
      status: "check-failed",
    });
  });

  it("« Vérifier de nouveau » repart de la vérification", () => {
    expect(
      micCheckReducer({ status: "access-denied" }, { kind: "restart" }),
    ).toEqual(CHECKING);
  });
});
