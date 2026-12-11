import { describe, expect, it } from "vitest";
import { formatClock } from "@/features/prompter/domain/clock-format";

describe("formatClock", () => {
  it("formate les secondes sous la minute", () => {
    expect(formatClock(5_000)).toBe("0:05");
  });

  it("formate minutes et secondes", () => {
    expect(formatClock(125_000)).toBe("2:05");
  });

  it("passe aux heures au-delà de soixante minutes", () => {
    expect(formatClock(3_725_000)).toBe("1:02:05");
  });

  it("arrondit à la seconde inférieure", () => {
    expect(formatClock(1_999)).toBe("0:01");
  });

  it("affiche zéro pour une durée nulle ou négative", () => {
    expect(formatClock(0)).toBe("0:00");
    expect(formatClock(-500)).toBe("0:00");
  });
});
