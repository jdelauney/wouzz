import { describe, expect, it } from "vitest";
import {
  type BubbleLook,
  type BubbleShape,
  bubbleFrame,
  bubbleVideoRadius,
  CAMERA_MESSAGES,
  cameraProblemFrom,
  findCameraByName,
  labelMatches,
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

  it("ignore la casse", () => {
    expect(
      findCameraByName([device("CAMÉRA USB LUMO", "a")], "Caméra USB Lumo")
        ?.deviceId,
    ).toBe("a");
  });

  it("accepte un libellé qui contient le nom, ou l'inverse", () => {
    const devices = [device("NVIDIA Broadcast Camera (0955:7210)", "nv")];
    expect(findCameraByName(devices, "NVIDIA Broadcast")?.deviceId).toBe("nv");
    expect(
      findCameraByName(
        [device("NVIDIA Broadcast", "nv")],
        "NVIDIA Broadcast Camera (0955:7210)",
      )?.deviceId,
    ).toBe("nv");
  });

  it("préfère le nom exact à un nom qui le contient", () => {
    const devices = [
      device("Caméra USB Lumo Pro", "pro"),
      device("Caméra USB Lumo", "simple"),
    ];
    expect(findCameraByName(devices, "Caméra USB Lumo")?.deviceId).toBe(
      "simple",
    );
  });

  it("un libellé vide (accès pas encore accordé) ne correspond à rien", () => {
    expect(
      findCameraByName([device("", "a")], "Caméra USB Lumo"),
    ).toBeUndefined();
  });
});

describe("bubbleFrame", () => {
  const look = (shape: BubbleShape, shadowMargin: number): BubbleLook => ({
    shape,
    shadowMargin,
    borderWidth: 3,
    borderColor: "#111114",
    cornerPercent: 44,
    cameraName: null,
    isFullscreen: false,
  });

  it("arrondit en disque ou en carré arrondi", () => {
    expect(bubbleFrame(look("round", 0), 1).borderRadius).toBe("9999px");
    expect(bubbleFrame(look("rectangle", 0), 1).borderRadius).toContain("0.22");
    // Le portrait est plus haut que large : le rayon suit le plus petit côté, comme la découpe du cœur.
    expect(bubbleFrame(look("portrait", 0), 1).borderRadius).toContain(
      "min(100vw, 100vh)",
    );
  });

  it("l'arrondi règle le rayon : plus petit côté × arrondi / 200, comme la découpe du cœur", () => {
    const radiusAt = (cornerPercent: number) =>
      bubbleFrame({ ...look("rectangle", 0), cornerPercent }, 1).borderRadius;
    expect(radiusAt(0)).toContain("* 0)");
    expect(radiusAt(100)).toContain("* 0.5)");
    // Le disque ignore l'arrondi.
    expect(
      bubbleFrame({ ...look("round", 0), cornerPercent: 0 }, 1).borderRadius,
    ).toBe("9999px");
  });

  it("sans ombre : pas de marge et pas d'ombre", () => {
    const frame = bubbleFrame(look("round", 0), 1) as Record<string, string>;
    expect(frame["--marge-ombre"]).toBe("0px");
    expect(frame.boxShadow).toBe("none");
  });

  it("avec l'ombre : la marge physique est convertie à l'échelle de l'écran", () => {
    const frame = bubbleFrame(look("rounded_square", 32), 2) as Record<
      string,
      string
    >;
    expect(frame["--marge-ombre"]).toBe("16px");
    expect(frame.boxShadow).toContain("var(--marge-ombre)");
  });

  it("le contour est une bordure du cadre : épaisseur et couleur des Réglages", () => {
    const frame = bubbleFrame(
      { ...look("portrait", 0), borderWidth: 6, borderColor: "#f5f5f8" },
      1,
    );
    expect(frame.borderWidth).toBe("6px");
    expect(frame.borderColor).toBe("#f5f5f8");
  });

  it("sans contour : bordure de 0 px, l'ombre reste", () => {
    const frame = bubbleFrame({ ...look("round", 32), borderWidth: 0 }, 1);
    expect(frame.borderWidth).toBe("0px");
    expect(frame.boxShadow).toContain("var(--marge-ombre)");
  });

  it("la vidéo prend le rayon du cadre moins le contour, sauf disque ou sans contour", () => {
    const square = look("rounded_square", 0);
    const frame = bubbleFrame({ ...square, borderWidth: 12 }, 1);
    expect(bubbleVideoRadius({ ...square, borderWidth: 12 }, frame)).toBe(
      `max(0px, calc(${frame.borderRadius} - 12px))`,
    );
    expect(bubbleVideoRadius({ ...square, borderWidth: 0 }, frame)).toBe(
      frame.borderRadius,
    );
    const disk = look("round", 0);
    expect(bubbleVideoRadius(disk, bubbleFrame(disk, 1))).toBe("9999px");
  });

  it("plein écran : un rectangle plein, sans coins arrondis ni ombre", () => {
    const frame = bubbleFrame({ ...look("round", 32), isFullscreen: true }, 2);
    expect(frame).toEqual({
      inset: 0,
      borderRadius: 0,
      borderWidth: 0,
      boxShadow: "none",
    });
  });
});
