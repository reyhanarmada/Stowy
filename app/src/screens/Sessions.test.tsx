import { cleanup, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import * as api from "../api";
import { setHandlers } from "../nav";
import { summary } from "../testing";
import { Sessions } from "./Sessions";

vi.mock("../api");
const go = vi.fn();
const all = [
  summary("a", "Analisis", { favorite: true, updatedAt: 3 }),
  summary("l", "Laporan", { updatedAt: 2, icons: ["data:image/png;base64,AAAA", "data:image/png;base64,BBBB"] }),
  summary("t", "Lama", { archived: true }),
];

beforeEach(() => {
  go.mockReset();
  setHandlers({ go, back: () => {} });
  vi.mocked(api.listWorkspaces).mockResolvedValue(all);
  vi.mocked(api.setArchived).mockResolvedValue();
});
afterEach(cleanup);

const click = (name: string | RegExp) => userEvent.click(screen.getByRole("button", { name }));
const cards = async () =>
  within(await screen.findByRole("list", { name: "Session list" }))
    .getAllByRole("heading")
    .map((h) => h.textContent);

it("menonjolkan sesi terakhir dan menampilkan sisanya sebagai kartu", async () => {
  render(<Sessions filter="sessions" />);
  await screen.findByRole("heading", { level: 2, name: "Analisis" });
  expect(await cards()).toEqual(["Laporan"]);
  await click("Resume");
  expect(go.mock.lastCall?.[0]).toMatchObject({ page: "result", workspace: "a" });
  await click("Laporan");
  expect(go.mock.lastCall?.[0]).toEqual({ page: "detail", workspace: "l" });
});

it("menghitung item yang ikonnya tidak ditampilkan", async () => {
  render(<Sessions filter="sessions" />);
  await cards();
  expect(screen.getByRole("img", { name: "2 files, 1 folder" }).textContent).toBe("+1");
});

it("memisahkan favorit dan arsip", async () => {
  const { rerender } = render(<Sessions filter="favorites" />);
  expect(await cards()).toEqual(["Analisis"]);
  rerender(<Sessions filter="archive" />);
  expect(await cards()).toEqual(["Lama"]);
  expect(screen.queryByRole("button", { name: /Resume/ })).toBeNull();
  await click("Restore Lama");
  expect(api.setArchived).toHaveBeenCalledWith("t", false);
});

it("mencari di dalam halaman yang aktif", async () => {
  render(<Sessions filter="sessions" />);
  await cards();
  await userEvent.type(screen.getByLabelText("Search sessions"), "LAP");
  expect(await cards()).toEqual(["Laporan"]);
  await userEvent.type(screen.getByLabelText("Search sessions"), "zzz");
  await screen.findByText("No sessions match your search.");
});

it("menampilkan rubah tidur saat masih kosong", async () => {
  vi.mocked(api.listWorkspaces).mockResolvedValue([]);
  render(<Sessions filter="sessions" />);
  await screen.findByText(/No sessions yet/);
  expect(document.querySelector("img")?.src).toContain("tidur");
  await click("Save session");
  expect(go.mock.lastCall?.[0]).toEqual({ page: "editor" });
});

it("menjelaskan data yang tidak terbaca", async () => {
  vi.mocked(api.listWorkspaces).mockRejectedValue({ code: "E15" });
  render(<Sessions filter="sessions" />);
  await screen.findByText(/Your local data can't be read/);
  expect(screen.queryByText(/No sessions yet/)).toBeNull();
});
