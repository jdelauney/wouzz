import { describe, expect, it } from "vitest";
import { clipInsertion, countCharacters } from "./text-limit";

const MAX = 10;

describe("clipInsertion", () => {
  it("laisse intact un texte sous la limite", () => {
    expect(clipInsertion("abc", "abXc", 3, MAX)).toEqual({
      text: "abXc",
      caret: 3,
    });
  });

  it("insertion au milieu à la limite : la fin du texte reste intacte", () => {
    const previous = "AAAAABBBBB";
    const result = clipInsertion(previous, "AAAAAXBBBBB", 6, MAX);
    expect(result.text).toBe(previous);
    expect(result.text.endsWith("BBBBB")).toBe(true);
    expect(result.caret).toBe(5);
  });

  it("collage au milieu : n'insère que ce qui tient, la fin reste", () => {
    const result = clipInsertion("AAAABBBBBB", "AAAA12345BBBBBB", 9, MAX);
    expect(result.text).toBe("AAAABBBBBB");
    const room = clipInsertion("AAAABBBB", "AAAA12345BBBB", 9, MAX);
    expect(room.text).toBe("AAAA12BBBB");
    expect(room.caret).toBe(6);
  });

  it("collage en fin : coupé à la limite", () => {
    const result = clipInsertion("ABCDEF", "ABCDEF123456789", 15, MAX);
    expect(result.text).toBe("ABCDEF1234");
    expect(result.caret).toBe(10);
  });

  it("compte un emoji pour un caractère", () => {
    expect(countCharacters("a😀b")).toBe(3);
    const result = clipInsertion("ABCDEFGH", "ABCDEFGH😀😀😀", 14, MAX);
    expect(Array.from(result.text)).toHaveLength(MAX);
    expect(result.text).toBe("ABCDEFGH😀😀");
    expect(result.caret).toBe(result.text.length);
  });

  it("remplacer une sélection par un texte plus long garde la fin", () => {
    const result = clipInsertion("AAXXBBBBBB", "AA123456BBBBBB", 8, MAX);
    expect(result.text).toBe("AA12BBBBBB");
    expect(result.caret).toBe(4);
  });
});
