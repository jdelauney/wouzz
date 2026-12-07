import { describe, expect, it } from "vitest";
import { wheelDirection } from "./camera-api";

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
