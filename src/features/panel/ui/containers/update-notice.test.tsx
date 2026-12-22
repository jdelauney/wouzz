// US-041 – La ligne du panneau : rien tant qu'aucune version n'est annoncée, puis un lien.

import {
  act,
  cleanup,
  fireEvent,
  render,
  screen,
} from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import * as updates from "@/shared/lib/updates-api";
import { UpdateNotice } from "./update-notice";

vi.mock("@/shared/lib/updates-api", () => ({
  fetchAvailableUpdate: vi.fn(() => Promise.resolve(null)),
  listenAvailableUpdate: vi.fn(),
  openUpdatePage: vi.fn(() => Promise.resolve()),
}));

afterEach(cleanup);

it("suit la vérification du lancement, et son lien ouvre la page de téléchargement", async () => {
  let announce: (version: string | null) => void = () => {};
  vi.mocked(updates.listenAvailableUpdate).mockImplementation((onChange) => {
    announce = onChange;
    return Promise.resolve(() => {});
  });
  render(<UpdateNotice />);
  await act(async () => {});
  expect(screen.queryByRole("button")).toBeNull();

  act(() => announce("0.3.0"));
  fireEvent.click(
    screen.getByRole("button", { name: "Version 0.3.0 disponible" }),
  );

  expect(updates.openUpdatePage).toHaveBeenCalledOnce();
});
