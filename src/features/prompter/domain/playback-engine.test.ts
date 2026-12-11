import { describe, expect, it } from "vitest";
import { createEngine } from "@/features/prompter/domain/playback-engine";

/** Horloge manuelle : les tests avancent le temps eux-mêmes. */
function fakeClock(start = 0) {
  let t = start;
  return {
    now: () => t,
    advance: (ms: number) => {
      t += ms;
    },
  };
}

describe("createEngine", () => {
  it("démarre à l'arrêt, sans progression", () => {
    const clock = fakeClock();
    const engine = createEngine({ totalWeight: 300, wpm: 150, now: clock.now });

    expect(engine.snapshot()).toEqual({
      wordProgress: 0,
      elapsedMs: 0,
      remainingMsAtCurrentSpeed: 120_000,
      state: "idle",
    });
  });

  it("n'avance pas tant qu'on n'a pas lancé la lecture", () => {
    const clock = fakeClock();
    const engine = createEngine({ totalWeight: 300, wpm: 150, now: clock.now });

    clock.advance(10_000);
    expect(engine.snapshot().wordProgress).toBe(0);
  });

  it("consomme wpm poids par minute en lecture", () => {
    const clock = fakeClock();
    const engine = createEngine({ totalWeight: 300, wpm: 150, now: clock.now });

    engine.play();
    clock.advance(60_000);

    expect(engine.snapshot().wordProgress).toBeCloseTo(150, 5);
    expect(engine.snapshot().state).toBe("playing");
  });

  it("gèle la progression en pause", () => {
    const clock = fakeClock();
    const engine = createEngine({ totalWeight: 300, wpm: 150, now: clock.now });

    engine.play();
    clock.advance(60_000);
    engine.pause();
    clock.advance(60_000);

    expect(engine.snapshot().wordProgress).toBeCloseTo(150, 5);
    expect(engine.snapshot().state).toBe("paused");
  });

  it("reprend là où elle s'était arrêtée", () => {
    const clock = fakeClock();
    const engine = createEngine({ totalWeight: 300, wpm: 150, now: clock.now });

    engine.play();
    clock.advance(60_000);
    engine.pause();
    clock.advance(999_000);
    engine.play();
    clock.advance(60_000);

    expect(engine.snapshot().wordProgress).toBeCloseTo(300, 5);
  });

  it("compte le temps écoulé réel, pause exclue", () => {
    const clock = fakeClock();
    const engine = createEngine({ totalWeight: 600, wpm: 150, now: clock.now });

    engine.play();
    clock.advance(30_000);
    engine.pause();
    clock.advance(120_000);
    engine.play();
    clock.advance(30_000);

    expect(engine.snapshot().elapsedMs).toBeCloseTo(60_000, 5);
  });

  it("change de vitesse sans perdre la progression acquise", () => {
    const clock = fakeClock();
    const engine = createEngine({ totalWeight: 600, wpm: 150, now: clock.now });

    engine.play();
    clock.advance(60_000);
    engine.setSpeed(300);
    clock.advance(60_000);

    expect(engine.snapshot().wordProgress).toBeCloseTo(450, 5);
    expect(engine.getWpm()).toBe(300);
  });

  it("recalcule le temps restant à la nouvelle vitesse", () => {
    const clock = fakeClock();
    const engine = createEngine({ totalWeight: 300, wpm: 150, now: clock.now });

    expect(engine.snapshot().remainingMsAtCurrentSpeed).toBeCloseTo(120_000, 5);
    engine.setSpeed(300);
    expect(engine.snapshot().remainingMsAtCurrentSpeed).toBeCloseTo(60_000, 5);
  });

  it("saute à une position arbitraire", () => {
    const clock = fakeClock();
    const engine = createEngine({ totalWeight: 300, wpm: 150, now: clock.now });

    engine.seek(200);
    expect(engine.snapshot().wordProgress).toBe(200);

    engine.play();
    clock.advance(20_000);
    expect(engine.snapshot().wordProgress).toBeCloseTo(250, 5);
  });

  it("borne un saut aux limites du document", () => {
    const clock = fakeClock();
    const engine = createEngine({ totalWeight: 300, wpm: 150, now: clock.now });

    engine.seek(-100);
    expect(engine.snapshot().wordProgress).toBe(0);

    engine.seek(9999);
    expect(engine.snapshot().wordProgress).toBe(300);
  });

  it("passe à l'état terminé en arrivant au bout et n'avance plus", () => {
    const clock = fakeClock();
    const engine = createEngine({ totalWeight: 150, wpm: 150, now: clock.now });

    engine.play();
    clock.advance(120_000);

    const snap = engine.snapshot();
    expect(snap.wordProgress).toBe(150);
    expect(snap.state).toBe("finished");
    expect(snap.remainingMsAtCurrentSpeed).toBe(0);
  });

  it("repart en lecture après un saut arrière depuis l'état terminé", () => {
    const clock = fakeClock();
    const engine = createEngine({ totalWeight: 150, wpm: 150, now: clock.now });

    engine.play();
    clock.advance(120_000);
    expect(engine.snapshot().state).toBe("finished");

    engine.seek(0);
    expect(engine.snapshot().state).toBe("paused");

    engine.play();
    clock.advance(30_000);
    expect(engine.snapshot().wordProgress).toBeCloseTo(75, 5);
  });

  it("bascule entre lecture et pause avec toggle", () => {
    const clock = fakeClock();
    const engine = createEngine({ totalWeight: 300, wpm: 150, now: clock.now });

    engine.toggle();
    expect(engine.snapshot().state).toBe("playing");
    engine.toggle();
    expect(engine.snapshot().state).toBe("paused");
  });

  it("est idempotent sur des appels play répétés", () => {
    const clock = fakeClock();
    const engine = createEngine({ totalWeight: 300, wpm: 150, now: clock.now });

    engine.play();
    clock.advance(30_000);
    engine.play();
    clock.advance(30_000);

    expect(engine.snapshot().wordProgress).toBeCloseTo(150, 5);
  });

  it("ne s'arrête pas quand on saute en cours de lecture", () => {
    const clock = fakeClock();
    const engine = createEngine({ totalWeight: 600, wpm: 150, now: clock.now });

    engine.play();
    clock.advance(60_000);
    engine.seek(300);

    expect(engine.snapshot().state).toBe("playing");

    clock.advance(60_000);
    expect(engine.snapshot().wordProgress).toBeCloseTo(450, 5);
  });

  it("naît à la position initiale demandée, sans passer pour démarré", () => {
    const clock = fakeClock();
    const engine = createEngine({
      totalWeight: 300,
      wpm: 150,
      now: clock.now,
      initialProgress: 120,
    });

    // Reprendre une lecture, c'est fabriquer le moteur déjà placé : le document
    // qui portait l'ancienne position n'existe plus au moment où on le crée.
    expect(engine.snapshot().wordProgress).toBeCloseTo(120, 5);
    // Placé n'est pas démarré : rien n'a encore été lu, l'état reste « idle ».
    expect(engine.snapshot().state).toBe("idle");
  });

  it("borne la position initiale au document", () => {
    const clock = fakeClock();

    expect(
      createEngine({
        totalWeight: 300,
        wpm: 150,
        now: clock.now,
        initialProgress: 900,
      }).snapshot().wordProgress,
    ).toBeCloseTo(300, 5);

    expect(
      createEngine({
        totalWeight: 300,
        wpm: 150,
        now: clock.now,
        initialProgress: -40,
      }).snapshot().wordProgress,
    ).toBeCloseTo(0, 5);
  });

  it("observer ne fige pas la lecture", () => {
    const clock = fakeClock();
    const engine = createEngine({ totalWeight: 300, wpm: 150, now: clock.now });

    engine.play();
    clock.advance(30_000);

    // Deux lectures au même instant donnent la même valeur.
    expect(engine.snapshot()).toEqual(engine.snapshot());

    // Et observer plusieurs fois ne doit pas arrêter l'horloge. Un snapshot qui
    // appellerait `freeze()` en douce passerait l'assertion précédente sans
    // broncher, mais échouerait ici : la progression resterait bloquée à 75.
    engine.snapshot();
    engine.snapshot();
    clock.advance(30_000);

    expect(engine.snapshot().wordProgress).toBeCloseTo(150, 5);
    expect(engine.snapshot().state).toBe("playing");
  });
});
