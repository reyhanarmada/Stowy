import { act, cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import * as api from "../api";
import { shrink } from "../image";
import { setHandlers } from "../nav";
import { detail, item } from "../testing";
import { SessionDetail } from "./SessionDetail";

vi.mock("../api");
vi.mock("../image");
const go = vi.fn();
const back = vi.fn();

beforeEach(() => {
  go.mockReset();
  back.mockReset();
  setHandlers({ go, back });
  vi.mocked(api.onImageDropped).mockResolvedValue(() => {});
  vi.mocked(api.getWorkspace).mockResolvedValue(detail("a", "Analisis", [item("x")]));
  for (const f of [api.setArchived, api.setFavorite, api.deleteWorkspace, api.customizeWorkspace] as const)
    vi.mocked(f as () => Promise<void>).mockReset().mockResolvedValue();
});
afterEach(cleanup);

const click = (name: string | RegExp) => userEvent.click(screen.getByRole("button", { name }));
const opened = async () => {
  render(<SessionDetail id="a" />);
  await screen.findByRole("heading", { level: 1, name: "Analisis" });
};

it("mewajibkan Pulihkan sebelum Lanjutkan pada arsip", async () => {
  vi.mocked(api.getWorkspace).mockResolvedValue({ ...detail("a", "Analisis", [item("x")]), archived: true });
  await opened();
  for (const name of [/Resume/, "Edit", "Open x.docx"]) expect(screen.queryByRole("button", { name })).toBeNull();
  await click("Restore");
  expect(api.setArchived).toHaveBeenCalledWith("a", false);
});

it("melanjutkan dan mengubah lewat layarnya sendiri", async () => {
  await opened();
  await click("Resume all");
  expect(go.mock.lastCall?.[0]).toMatchObject({ page: "result", workspace: "a", operation: expect.any(String) });
  await click("Edit");
  expect(go.mock.lastCall?.[0]).toEqual({ page: "editor", workspace: "a" });
});

it("menyebut nama sesi dan nasib file asli sebelum menghapus, lalu kembali", async () => {
  await opened();
  await click("Delete from Stowy");
  expect(api.deleteWorkspace).not.toHaveBeenCalled();
  expect(screen.getByText("Delete Analisis from Stowy?")).toBeTruthy();
  expect(screen.getByText(/Your original files aren't deleted\./)).toBeTruthy();
  await click("Delete");
  expect(api.deleteWorkspace).toHaveBeenCalledWith("a");
  expect(back).toHaveBeenCalledOnce();
});

it("tetap di tempat dan menjelaskan bila gagal menghapus", async () => {
  vi.mocked(api.deleteWorkspace).mockRejectedValue({ code: "BUSY" });
  await opened();
  await click("Delete from Stowy");
  await click("Delete");
  await screen.findByText(/This session is being opened/);
  expect(back).not.toHaveBeenCalled();
});

it("mengembalikan fokus setelah dialog ditutup", async () => {
  await opened();
  await click("Delete from Stowy");
  await click("Cancel");
  expect(document.activeElement).toBe(screen.getByRole("button", { name: "Delete from Stowy" }));
});

it("mengganti banner dan gambar sesi", async () => {
  vi.mocked(shrink).mockResolvedValue("data:image/webp;base64,AAAA");
  await opened();
  await click("Change icon and banner");
  await click("Rainy day");
  await userEvent.upload(screen.getByLabelText("Upload image"), new File(["x"], "foto.png", { type: "image/png" }));
  await click("Save");
  expect(api.customizeWorkspace).toHaveBeenCalledWith("a", "briefcase", { image: "data:image/webp;base64,AAAA", banner: 9 });
});

it("mempertahankan ikon lama bila gambarnya tidak terbaca", async () => {
  vi.mocked(shrink).mockRejectedValue(new Error());
  await opened();
  await click("Change icon and banner");
  await userEvent.upload(screen.getByLabelText("Upload image"), new File(["x"], "rusak.png", { type: "image/png" }));
  await screen.findByText(/This image couldn't be read/);
  await click("Backpack");
  await click("Save");
  expect(api.customizeWorkspace).toHaveBeenCalledWith("a", "backpack", { image: null, banner: 0 });
});

it("menerima gambar yang diseret dan menolak berkas lain", async () => {
  let drop: (url: string | null) => void = () => {};
  vi.mocked(api.onImageDropped).mockImplementation(async (handle) => {
    drop = handle;
    return () => {};
  });
  vi.mocked(shrink).mockResolvedValue("data:image/webp;base64,BBBB");
  await opened();
  await click("Change icon and banner");
  act(() => drop(null));
  await screen.findByText(/This image couldn't be read/);
  await act(async () => drop("data:image/png;base64,AAAA"));
  expect(screen.queryByText(/This image couldn't be read/)).toBeNull();
  await click("Save");
  expect(vi.mocked(api.customizeWorkspace).mock.lastCall?.[2]).toEqual({ image: "data:image/webp;base64,BBBB", banner: 0 });
});

it("menampilkan ikon asli item bila ada", async () => {
  withItems({ ...item("x"), icon: "data:image/png;base64,AAAA" }, item("y"));
  await opened();
  expect(document.querySelectorAll("img.item-icon")).toHaveLength(1);
});

const withItems = (...items: api.Item[]) => vi.mocked(api.getWorkspace).mockResolvedValue(detail("a", "Analisis", items));

it("membuka satu item saja tanpa jendela hasil", async () => {
  withItems(item("x"), item("y"));
  vi.mocked(api.resume).mockResolvedValue([{ itemId: "y", outcome: "requestSent", reason: null }]);
  await opened();
  await click("Open y.docx");
  expect(vi.mocked(api.resume).mock.lastCall?.[0]).toMatchObject({ workspaceId: "a", revision: 1, itemIds: ["y"] });
  await screen.findByText("Asked Windows to open y.docx.");
  expect(go).not.toHaveBeenCalled();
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

it("tidak mengosongkan sesi", async () => {
  await opened();
  expect(screen.getByRole<HTMLButtonElement>("button", { name: "Remove x.docx from session" }).disabled).toBe(true);
});
