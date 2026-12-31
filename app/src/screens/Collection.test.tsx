import { act, cleanup, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import * as api from "../api";
import { detail, item, summary } from "../testing";
import { Collection } from "./Collection";

vi.mock("../api");
const all = [
  summary("a", "Analisis", { favorite: true }),
  summary("l", "Laporan"),
  summary("t", "Lama", { archived: true }),
];

beforeEach(() => {
  vi.mocked(api.listWorkspaces).mockResolvedValue(all);
  vi.mocked(api.getWorkspace).mockImplementation(async (id) => ({
    ...detail(id, "", [item("x")]),
    ...all.find((w) => w.id === id)!,
  }));
  for (const f of [api.openWindow, api.setArchived, api.setFavorite, api.deleteWorkspace] as const)
    vi.mocked(f as () => Promise<void>).mockResolvedValue();
});
afterEach(cleanup);

const click = (name: string | RegExp) => userEvent.click(screen.getByRole("button", { name }));
const names = () =>
  within(screen.getByRole("list", { name: "Workspace list" }))
    .getAllByRole("button")
    .map((row) => row.querySelector(".name")?.textContent);
const opened = async () => {
  render(<Collection />);
  await screen.findByRole("heading", { level: 1, name: "Analisis" });
};

it("memisahkan Semua, Favorit, dan Arsip", async () => {
  await opened();
  expect(names()).toEqual(["Analisis", "Laporan"]);
  await click("Favorites");
  expect(names()).toEqual(["Analisis"]);
  await click("Archive");
  expect(names()).toEqual(["Lama"]);
});

it("mewajibkan Pulihkan sebelum Lanjutkan pada arsip", async () => {
  await opened();
  await click("Archive");
  await screen.findByRole("heading", { level: 1, name: "Lama" });
  expect(screen.queryByRole("button", { name: "Resume" })).toBeNull();
  expect(screen.queryByRole("button", { name: "Update" })).toBeNull();
  await click("Restore");
  expect(api.setArchived).toHaveBeenCalledWith("t", false);
});

it("melanjutkan di jendela hasil", async () => {
  await opened();
  await click("Resume");
  expect(api.openWindow).toHaveBeenCalledWith("result", "a", expect.any(String));
});

it("menyebut nama ruang kerja dan nasib file asli sebelum menghapus", async () => {
  await opened();
  await click("Delete from Stowy");
  expect(api.deleteWorkspace).not.toHaveBeenCalled();
  expect(screen.getByText("Delete Analisis from Stowy?")).toBeTruthy();
  expect(screen.getByText(/Your original files aren't deleted\./)).toBeTruthy();
  await click("Delete");
  expect(api.deleteWorkspace).toHaveBeenCalledWith("a");
});

it("menampilkan rubah tidur saat daftar kosong", async () => {
  vi.mocked(api.listWorkspaces).mockResolvedValue([]);
  render(<Collection />);
  await screen.findByText(/No workspaces yet/);
  expect(document.querySelector("img")?.src).toContain("tidur");
});

it("menjelaskan data yang tidak terbaca", async () => {
  vi.mocked(api.listWorkspaces).mockRejectedValue({ code: "E15" });
  render(<Collection />);
  await screen.findByText(/Your local data can't be read/);
  expect(screen.queryByText(/No workspaces yet/)).toBeNull();
});

it("mencari di dalam filter yang aktif", async () => {
  await opened();
  await userEvent.type(screen.getByLabelText("Search your collection"), "LAP");
  expect(names()).toEqual(["Laporan"]);
});

it("tetap menghapus ruang kerja yang ditanyakan walau daftar berubah", async () => {
  await opened();
  await click("Delete from Stowy");
  vi.mocked(api.listWorkspaces).mockResolvedValue([summary("baru", "Baru", { favorite: true, updatedAt: 9e15 }), ...all]);
  await act(async () => void dispatchEvent(new Event("focus")));
  expect(screen.getByText("Delete Analisis from Stowy?")).toBeTruthy();
  await click("Delete");
  expect(api.deleteWorkspace).toHaveBeenCalledWith("a");
});

it("tidak berpindah ke ruang kerja lain setelah mengarsipkan", async () => {
  await opened();
  vi.mocked(api.listWorkspaces).mockResolvedValue([{ ...all[0], archived: true }, all[1], all[2]]);
  await click("Move to archive");
  await screen.findByText("Choose a workspace from the list.");
  expect(screen.queryByRole("button", { name: "Move to archive" })).toBeNull();
  await click("Archive");
  await screen.findByRole("heading", { level: 1, name: "Analisis" });
});

it("mengembalikan fokus setelah dialog ditutup", async () => {
  await opened();
  await click("Delete from Stowy");
  await click("Cancel");
  expect(document.activeElement).toBe(screen.getByRole("button", { name: "Delete from Stowy" }));
});

const withItems = (...items: api.Item[]) =>
  vi.mocked(api.getWorkspace).mockImplementation(async (id) => ({ ...detail(id, "", items), ...all.find((w) => w.id === id)! }));

it("membuka satu item saja tanpa jendela hasil", async () => {
  withItems(item("x"), item("y"));
  vi.mocked(api.resume).mockResolvedValue([{ itemId: "y", outcome: "requestSent", reason: null }]);
  await opened();
  await click("Open y.docx");
  expect(vi.mocked(api.resume).mock.lastCall?.[0]).toMatchObject({ workspaceId: "a", revision: 1, itemIds: ["y"] });
  await screen.findByText("Asked Windows to open y.docx.");
  expect(api.openWindow).not.toHaveBeenCalled();
});

it("menyebut kegagalan sementara aplikasi dengan benar", async () => {
  withItems({ id: "n", kind: "app", label: "Notepad", folder: "" }, item("x"));
  vi.mocked(api.resume).mockResolvedValue([{ itemId: "n", outcome: "failed", reason: "E08" }]);
  await opened();
  await click("Open Notepad");
  await screen.findByText(/Windows couldn't open this app yet/);
  expect(screen.queryByText(/uninstalled/)).toBeNull();
});

it("menghapus satu item setelah konfirmasi dan mempertahankan yang lain", async () => {
  withItems(item("x"), item("y"), item("z"));
  vi.mocked(api.commitWorkspace).mockResolvedValue({ id: "a", revision: 2, itemCount: 2 });
  await opened();
  await click("Remove y.docx from session");
  expect(api.commitWorkspace).not.toHaveBeenCalled();
  await click("Remove");
  expect(vi.mocked(api.commitWorkspace).mock.lastCall?.[0]).toMatchObject({
    workspaceId: "a",
    baseRevision: 1,
    name: "Analisis",
    note: "Lanjutkan diagram",
    keepItemIds: ["x", "z"],
    candidateIds: [],
  });
});

it("tidak mengosongkan sesi, dan arsip tidak bisa dibuka per item", async () => {
  await opened();
  expect(screen.getByRole<HTMLButtonElement>("button", { name: "Remove x.docx from session" }).disabled).toBe(true);
  await click("Archive");
  await screen.findByRole("heading", { level: 1, name: "Lama" });
  expect(screen.queryByRole("button", { name: "Open x.docx" })).toBeNull();
});
