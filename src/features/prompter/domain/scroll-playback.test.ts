import { describe, expect, it } from "vitest";
import { countWords, ScrollPlayback } from "./scroll-playback";

const FRAME_MS = 100;

/** Fait avancer par images de 100 ms jusqu'à la fin ; rend la durée en secondes. */
function secondsToFinish(playback: ScrollPlayback): number {
  let frames = 0;
  while (!playback.isFinished && frames < 100_000) {
    playback.advance(FRAME_MS);
    frames += 1;
  }
  return (frames * FRAME_MS) / 1000;
}

describe("ScrollPlayback", () => {
  it("380 mots à 140 mots/min atteignent la fin en environ 162,9 s", () => {
    const playback = new ScrollPlayback(380, 140);
    playback.play();
    expect(secondsToFinish(playback)).toBeCloseTo(162.9, 0);
    expect(playback.progress).toBe(1);
  });

  it("la pause garde l'avancée", () => {
    const playback = new ScrollPlayback(100, 100);
    playback.play();
    playback.advance(FRAME_MS);
    const before = playback.progress;
    playback.pause();
    playback.advance(FRAME_MS);
    expect(before).toBeGreaterThan(0);
    expect(playback.progress).toBe(before);
  });

  it("s'arrête à 1 en fin de texte", () => {
    const playback = new ScrollPlayback(1, 300);
    playback.play();
    secondsToFinish(playback);
    expect(playback.progress).toBe(1);
    expect(playback.isPlaying).toBe(false);
    expect(playback.isFinished).toBe(true);
  });

  it("changer la vitesse ne change pas l'avancée courante", () => {
    const playback = new ScrollPlayback(100, 100);
    playback.play();
    playback.advance(FRAME_MS);
    const before = playback.progress;
    playback.setSpeed(300);
    expect(playback.progress).toBe(before);
    playback.advance(FRAME_MS);
    expect(playback.progress).toBeCloseTo(before * 4, 10);
  });

  it("plafonne une image tardive à 100 ms", () => {
    const slow = new ScrollPlayback(100, 100);
    const capped = new ScrollPlayback(100, 100);
    slow.play();
    capped.play();
    slow.advance(5000);
    capped.advance(FRAME_MS);
    expect(slow.progress).toBe(capped.progress);
  });

  it("recommencer revient au début, en pause", () => {
    const playback = new ScrollPlayback(100, 100);
    playback.play();
    playback.advance(FRAME_MS);
    playback.restart();
    expect(playback.progress).toBe(0);
    expect(playback.isPlaying).toBe(false);
  });

  it("à la fin, lecture / pause repart du début", () => {
    const playback = new ScrollPlayback(1, 300);
    playback.play();
    secondsToFinish(playback);
    playback.toggle();
    expect(playback.progress).toBe(0);
    expect(playback.isPlaying).toBe(true);
  });
});

describe("countWords", () => {
  it("compte les suites séparées par espaces et sauts de ligne", () => {
    expect(countWords("  un deux\ntrois  ")).toBe(3);
    expect(countWords("")).toBe(0);
  });
});
