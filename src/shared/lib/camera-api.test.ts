import { describe, expect, it } from "vitest";
import {
  CAMERA_MESSAGES,
  cameraProblemFrom,
  findCameraByName,
  labelMatches,
  shapeClasses,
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

describe("labelMatches", () => {
  it("reconnaît le nom tel quel", () => {
    expect(labelMatches("Caméra USB Lumo", "Caméra USB Lumo")).toBe(true);
  });

  it("reconnaît le nom malgré l'identifiant matériel que WebView2 ajoute", () => {
    expect(labelMatches("Caméra USB Lumo (046d:0825)", "Caméra USB Lumo")).toBe(
      true,
    );
  });

  it("ne confond pas deux caméras de noms différents", () => {
    expect(labelMatches("Caméra intégrée", "Caméra USB Lumo")).toBe(false);
  });
});

describe("findCameraByName", () => {
  const device = (label: string, deviceId: string, kind = "videoinput") =>
    ({ label, deviceId, kind }) as MediaDeviceInfo;

  it("prend la première caméra de ce nom, et ignore micros et haut-parleurs", () => {
    const devices = [
      device("Caméra USB Lumo", "micro", "audioinput"),
      device("Caméra USB Lumo (046d:0825)", "premiere"),
      device("Caméra USB Lumo", "seconde"),
    ];
    expect(findCameraByName(devices, "Caméra USB Lumo")?.deviceId).toBe(
      "premiere",
    );
  });

  it("ne rend rien quand la caméra n'est plus branchée", () => {
    expect(
      findCameraByName([device("Caméra intégrée", "a")], "Caméra USB Lumo"),
    ).toBeUndefined();
  });
});

describe("shapeClasses", () => {
  it("arrondit en disque ou en carré arrondi", () => {
    expect(shapeClasses("round")).toBe("rounded-full");
    expect(shapeClasses("rounded_square")).toBe("rounded-[22vh]");
    expect(shapeClasses("rectangle")).toBe("rounded-[22vh]");
  });
});
