import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { App } from "./app";

describe("App", () => {
  it("affiche le nom de l'outil", () => {
    render(<App />);
    expect(screen.getByRole("heading", { name: "Wouzz" })).toBeDefined();
  });
});
