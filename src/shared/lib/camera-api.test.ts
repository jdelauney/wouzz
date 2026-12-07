import { describe, expect, it } from "vitest";
import {
  CAMERA_MESSAGES,
  cameraProblemFrom,
  wheelDirection,
} from "./camera-api";

describe("wheelDirection", () => {
  it("grandit la bulle quand la molette monte", () => {
    expect(wheelDirection(-100)).toBe("grow");
  });

  it("rétrécit la bulle quand la molette descend", () => {
    expect(wheelDirection(100)).toBe("shrink");
  });

  it("ne fait rien sans mouvement vertical", () => {
    expect(wheelDirection(0)).toBeNull();
  });
});

describe("cameraProblemFrom", () => {
  const errorNamed = (name: string) => Object.assign(new Error("x"), { name });

  it("NotFoundError : aucune caméra trouvée", () => {
    const problem = cameraProblemFrom(errorNamed("NotFoundError"));
    expect(problem).toBe("not-found");
    expect(CAMERA_MESSAGES[problem].title).toBe("Aucune caméra trouvée");
  });

  it("NotReadableError : utilisée par une autre application", () => {
    const problem = cameraProblemFrom(errorNamed("NotReadableError"));
    expect(problem).toBe("in-use");
    expect(CAMERA_MESSAGES[problem].title).toContain(
      "utilisée par une autre application",
    );
  });

  it("NotAllowedError : accès refusé, avec comment l'autoriser", () => {
    const problem = cameraProblemFrom(errorNamed("NotAllowedError"));
    expect(problem).toBe("access-denied");
    expect(CAMERA_MESSAGES[problem].text).toContain("autorisez");
  });

  it("toute autre erreur : caméra utilisée ou indisponible, sans code brut", () => {
    for (const error of [errorNamed("OverconstrainedError"), "boom", null]) {
      const problem = cameraProblemFrom(error);
      expect(problem).toBe("unavailable");
      expect(CAMERA_MESSAGES[problem].title).toBe(
        "Caméra utilisée ou indisponible",
      );
    }
  });
});
