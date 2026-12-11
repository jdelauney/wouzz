import { describe, expect, it } from "vitest";
import { commandForKey } from "@/features/prompter/domain/keymap";

const CTX = { wpm: 140 };

describe("commandForKey", () => {
  it("bascule lecture et pause avec la barre d'espace", () => {
    expect(commandForKey({ key: " " }, CTX)).toEqual({ kind: "toggle" });
  });

  it("augmente la vitesse de 5 avec la flèche haut", () => {
    expect(commandForKey({ key: "ArrowUp" }, CTX)).toEqual({
      kind: "setSpeed",
      wpm: 145,
    });
  });

  it("diminue la vitesse de 5 avec la flèche bas", () => {
    expect(commandForKey({ key: "ArrowDown" }, CTX)).toEqual({
      kind: "setSpeed",
      wpm: 135,
    });
  });

  it("ne descend pas sous la vitesse minimale", () => {
    expect(commandForKey({ key: "ArrowDown" }, { wpm: 20 })).toEqual({
      kind: "setSpeed",
      wpm: 20,
    });
  });

  it("ne dépasse pas la vitesse maximale", () => {
    // Le pendant haut du test précédent. Sans lui, retirer le bornage de la
    // seule branche `ArrowUp` passerait toute la suite : au wpm de référence,
    // borné ou non, 140 + 5 donne la même chose.
    expect(commandForKey({ key: "ArrowUp" }, { wpm: 598 })).toEqual({
      kind: "setSpeed",
      wpm: 600,
    });
  });

  it("navigue ligne par ligne avec les flèches horizontales", () => {
    expect(commandForKey({ key: "ArrowRight" }, CTX)).toEqual({
      kind: "seekLine",
      delta: 1,
    });
    expect(commandForKey({ key: "ArrowLeft" }, CTX)).toEqual({
      kind: "seekLine",
      delta: -1,
    });
  });

  it("navigue de section en section avec les touches page", () => {
    expect(commandForKey({ key: "PageDown" }, CTX)).toEqual({
      kind: "seekSection",
      sectionId: "+1",
    });
    expect(commandForKey({ key: "PageUp" }, CTX)).toEqual({
      kind: "seekSection",
      sectionId: "-1",
    });
  });

  it("revient au début avec la touche Origine", () => {
    expect(commandForKey({ key: "Home" }, CTX)).toEqual({ kind: "reset" });
  });

  it("bascule le plein écran avec F11", () => {
    expect(commandForKey({ key: "F11" }, CTX)).toEqual({
      kind: "toggleFullscreen",
    });
  });

  it("bascule le miroir avec M", () => {
    expect(commandForKey({ key: "m" }, CTX)).toEqual({ kind: "toggleMirror" });
    expect(commandForKey({ key: "M" }, CTX)).toEqual({ kind: "toggleMirror" });
  });

  it("ignore les combinaisons avec un modificateur", () => {
    expect(commandForKey({ key: " ", ctrlKey: true }, CTX)).toBeNull();
    expect(commandForKey({ key: "m", metaKey: true }, CTX)).toBeNull();
    expect(commandForKey({ key: "ArrowUp", altKey: true }, CTX)).toBeNull();
  });

  it("ignore une touche non affectée", () => {
    expect(commandForKey({ key: "x" }, CTX)).toBeNull();
  });
});
