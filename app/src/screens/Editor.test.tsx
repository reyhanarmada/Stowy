import { act, cleanup, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import * as api from "../api";
import { detail, item } from "../testing";
import { mayLeave, setHandlers } from "../nav";
import { Editor } from "./Editor";

vi.mock("../api");
const go = vi.fn();
const back = vi.fn();
const proceed = vi.fn();

beforeEach(() => {
  vi.mocked(api.pickItems).mockResolvedValue({ added: [item("a"), item("b"), item("c")], rejected: [] });
  vi.mocked(api.scanOpen).mockResolvedValue({ items: [], incomplete: false, linked: true });
  vi.mocked(api.commitWorkspace).mockImplementation(async (input) => ({
    id: "ws",
    revision: 1,
    itemCount: input.keepItemIds.length + input.candidateIds.length,
  }));
  vi.mocked(api.setEditing).mockResolvedValue();
  for (const f of [go, back, proceed]) f.mockReset();
  setHandlers({ go, back });
  vi.mocked(api.onImageDropped).mockResolvedValue(() => {});
});
afterEach(cleanup);

const click = (name: string | RegExp) => userEvent.click(screen.getByRole("button", { name }));
const commits = () => vi.mocked(api.commitWorkspace).mock.calls.map(([input]) => input);

async function filled() {
  render(<Editor />);
  await userEvent.type(screen.getByLabelText("Name"), "Riset");
  await click("Add files");
  await screen.findByText("3 selected");
}

async function updating(count = 8) {
  const items = Array.from({ length: count }, (_, i) => item(`lama${i}`));
  vi.mocked(api.getWorkspace).mockResolvedValue(detail("ws", "Analisis", items));
  render(<Editor workspaceId="ws" />);
  await screen.findByRole("group", { name: "Saved" });
}

it("mencentang item yang baru ditambahkan dan menghitungnya", async () => {
  await filled();
  expect(screen.getAllByRole<HTMLInputElement>("checkbox").every((box) => box.checked)).toBe(true);
});

it("menyimpan hanya item yang dicentang", async () => {
  await filled();
  await userEvent.click(screen.getByRole("checkbox", { name: /b\.docx/ }));
  await click(/^Save/);
  expect(commits()[0]).toMatchObject({ name: "Riset", keepItemIds: [], candidateIds: ["a", "c"] });
});

it("menampilkan hasil setelah tersimpan", async () => {
  await filled();
  await click(/^Save/);
  await screen.findByText("3 items saved. All your windows are still open.");
});

it("mengirim satu operationId walau tombol diklik dua kali", async () => {
  await filled();
  await userEvent.dblClick(screen.getByRole("button", { name: /^Save/ }));
  expect(new Set(commits().map((c) => c.operationId)).size).toBe(1);
  expect(commits()).toHaveLength(1);
});

it("memakai operationId yang sama saat mengulang, dan yang baru setelah draf berubah", async () => {
  await filled();
  vi.mocked(api.commitWorkspace).mockRejectedValue({ code: "E06" });
  await click(/^Save/);
  await click(/^Save/);
  await userEvent.type(screen.getByLabelText("Name"), " 2");
  await click(/^Save/);
  const ids = commits().map((c) => c.operationId);
  expect(ids[0]).toBe(ids[1]);
  expect(ids[2]).not.toBe(ids[0]);
});

it("menjelaskan item yang ditolak", async () => {
  vi.mocked(api.pickItems).mockResolvedValue({ added: [], rejected: [{ label: "alat.exe", code: "BLOCKED" }] });
  render(<Editor />);
  await click("Add files");
  const alert = await screen.findByRole("alert");
  expect(alert.textContent).toContain("alat.exe");
  expect(alert.textContent).toContain("This type of file can't be saved.");
});

it("mempertahankan draf saat nama sudah dipakai", async () => {
  await filled();
  vi.mocked(api.commitWorkspace).mockRejectedValue({ code: "NAME_TAKEN", detail: "lain" });
  await click(/^Save/);
  await screen.findByText("Another session already has this name.");
  await click("Rename");
  expect(document.activeElement).toBe(screen.getByLabelText("Name"));
  expect(screen.getByText("3 selected")).toBeTruthy();
  await click("Open");
  expect(go).toHaveBeenCalledWith({ page: "editor", workspace: "lain" });
});

it("mengelompokkan Tersimpan dan Baru saat memperbarui", async () => {
  await updating();
  vi.mocked(api.pickItems).mockResolvedValue({ added: [item("a"), item("b")], rejected: [] });
  await click("Add files");
  const fresh = await screen.findByRole("group", { name: "New" });
  expect(within(fresh).getAllByRole("checkbox")).toHaveLength(2);
  await click("Update 10 items");
  expect(commits()[0]).toMatchObject({ workspaceId: "ws", baseRevision: 1, candidateIds: ["a", "b"] });
  expect(commits()[0].keepItemIds).toHaveLength(8);
});

it("mengeluarkan item tersimpan hanya atas perintah dan dapat dibatalkan", async () => {
  await updating(3);
  await click("Remove lama1.docx from list");
  expect(screen.getByRole("button", { name: "Update 2 items" })).toBeTruthy();
  await click("Undo removal of lama1.docx");
  await click("Remove lama0.docx from list");
  await click("Update 2 items");
  expect(commits()[0].keepItemIds).toEqual(["lama1", "lama2"]);
});

it("tidak menghitung file yang sudah tersimpan sebagai item baru", async () => {
  await updating(2);
  vi.mocked(api.pickItems).mockResolvedValue({ added: [{ ...item("x"), label: "LAMA0.docx" }], rejected: [] });
  await click("Add files");
  expect(screen.queryByRole("group", { name: "New" })).toBeNull();
  expect(screen.getByRole("button", { name: "Update 2 items" })).toBeTruthy();
});

it("mempertahankan draf saat revisi berubah", async () => {
  await updating(2);
  await userEvent.clear(screen.getByLabelText("Note"));
  await userEvent.type(screen.getByLabelText("Note"), "Catatan saya");
  vi.mocked(api.commitWorkspace).mockRejectedValueOnce({ code: "E10" });
  await click("Update 2 items");
  await screen.findByText("This session has changed.");
  const latest = detail("ws", "Analisis", [item("lama0"), item("lama1"), item("lama2")]);
  vi.mocked(api.getWorkspace).mockResolvedValue({ ...latest, revision: 5, note: "Catatan orang lain" });
  await click("Review changes");
  await screen.findByRole("button", { name: "Update 3 items" });
  expect(screen.getByLabelText<HTMLTextAreaElement>("Note").value).toBe("Catatan saya");
  expect(screen.getByText(/Catatan orang lain/)).toBeTruthy();
  await click("Update 3 items");
  expect(commits()[1]).toMatchObject({ baseRevision: 5, note: "Catatan saya" });
});

it("bertanya sebelum membuang draf yang berubah", async () => {
  await filled();
  let leaves = true;
  act(() => {
    leaves = mayLeave(proceed);
  });
  expect(leaves).toBe(false);
  await click("Keep editing");
  expect(proceed).not.toHaveBeenCalled();
  act(() => void mayLeave(proceed));
  await click("Discard draft");
  expect(proceed).toHaveBeenCalledOnce();
});

it("menyimpan gambar kepala dan ikon hanya bila diubah", async () => {
  await filled();
  await click(/^Save/);
  expect(commits()[0].look).toBeUndefined();
  cleanup();
  await filled();
  await click("Change icon and banner");
  await click("Coffee break");
  await userEvent.click(within(screen.getByRole("dialog")).getByRole("button", { name: "Save" }));
  await click(/^Save 3/);
  expect(commits()[1].look).toEqual({ image: undefined, banner: 5 });
});

it("menutup langsung bila draf tidak berubah", async () => {
  await updating();
  expect(mayLeave(proceed)).toBe(true);
});

const running = (id: string, more: Partial<api.OpenItem> = {}): api.OpenItem => ({
  id,
  kind: "app",
  label: id,
  folder: "",
  app: id,
  guess: false,
  ...more,
});
const word = running("w", { kind: "file", label: "Laporan.docx", folder: "D:\\Kuliah", app: "Word" });
const opened = () => screen.getByRole("group", { name: "Open now" });
const box = (name: RegExp) => within(opened()).findByRole<HTMLInputElement>("checkbox", { name });

it("menawarkan yang sedang terbuka tanpa mencentangnya", async () => {
  vi.mocked(api.scanOpen).mockResolvedValue({ items: [word, running("Discord")], incomplete: false, linked: true });
  render(<Editor />);
  expect((await box(/Laporan\.docx Word · D:\\Kuliah/)).checked).toBe(false);
  expect((await box(/Discord App only/)).checked).toBe(false);
  await userEvent.click(await box(/Discord/));
  await userEvent.type(screen.getByLabelText("Name"), "Riset");
  await click("Save 1 item");
  expect(commits()[0]).toMatchObject({ candidateIds: ["Discord"] });
});

it("mempertahankan pilihan saat memindai ulang, walau aplikasinya sudah ditutup", async () => {
  vi.mocked(api.scanOpen).mockResolvedValueOnce({ items: [word, running("Discord")], incomplete: false, linked: true });
  render(<Editor />);
  await userEvent.click(await box(/Laporan/));
  await userEvent.click(await box(/Discord/));
  vi.mocked(api.scanOpen).mockResolvedValueOnce({ items: [word], incomplete: false, linked: true });
  await click("Scan again");
  const kept = await screen.findByRole("group", { name: "Selection" });
  expect(within(kept).getByRole<HTMLInputElement>("checkbox", { name: /Discord/ }).checked).toBe(true);
  expect((await box(/Laporan/)).checked).toBe(true);
  expect(screen.getByRole("button", { name: "Save 2 items" })).toBeTruthy();
});

it("menganggap draf bersih setelah centang dibatalkan", async () => {
  vi.mocked(api.scanOpen).mockResolvedValue({ items: [word], incomplete: false, linked: true });
  render(<Editor />);
  await userEvent.click(await box(/Laporan/));
  await userEvent.click(await box(/Laporan/));
  expect(mayLeave(proceed)).toBe(true);
});

it("menandai lokasi dugaan dan hasil yang belum lengkap", async () => {
  vi.mocked(api.scanOpen).mockResolvedValue({ items: [{ ...word, guess: true }], incomplete: true, linked: true });
  render(<Editor />);
  await box(/Laporan.*Check the location before saving/);
  expect(screen.getByText(/Some apps haven't responded/)).toBeTruthy();
});

it("tetap bisa menambah file bila pemindaian gagal", async () => {
  vi.mocked(api.scanOpen).mockRejectedValue({ code: "SCAN_FAILED" });
  await filled();
  expect(screen.getByText(/The list of apps couldn't be read/)).toBeTruthy();
});

it("tidak menawarkan yang sudah tersimpan saat memperbarui", async () => {
  vi.mocked(api.scanOpen).mockResolvedValue({
    items: [{ ...word, label: "lama0.docx" }, running("Discord")],
    incomplete: false, linked: true,
  });
  await updating(1);
  await box(/Discord/);
  expect(within(opened()).getAllByRole("checkbox")).toHaveLength(1);
});

const tab = (id: string, more: Partial<api.OpenItem> = {}) =>
  running(id, { kind: "tab", folder: "a.id/x", app: "Chrome", window: 1, address: id, ...more });
const tabsOf = (window: number) => screen.findByRole("group", { name: `Chrome tabs, window ${window}` });
const ticked = async (window: number) =>
  within(await tabsOf(window)).getAllByRole<HTMLInputElement>("checkbox").map((box) => box.checked);

it("mengelompokkan tab per jendela dan menyimpan yang dicentang saja", async () => {
  vi.mocked(api.scanOpen).mockResolvedValue({
    items: [word, tab("t1"), tab("t2"), tab("t3", { window: 2 })],
    incomplete: false,
    linked: true,
  });
  render(<Editor />);
  await tabsOf(2);
  expect(within(opened()).getAllByRole("checkbox")).toHaveLength(1);
  await userEvent.click(within(await tabsOf(1)).getByRole("checkbox", { name: /t2/ }));
  await userEvent.type(screen.getByLabelText("Name"), "Riset");
  await click("Save 1 item");
  expect(commits()[0]).toMatchObject({ candidateIds: ["t2"] });
});

it("memilih semua tab satu jendela, kecuali yang alamatnya dibersihkan", async () => {
  vi.mocked(api.scanOpen).mockResolvedValue({
    items: [tab("t1"), tab("t2", { cleaned: true }), tab("t3", { window: 2 })],
    incomplete: false,
    linked: true,
  });
  render(<Editor />);
  await tabsOf(1);
  await click("Select all: Chrome tabs, window 1");
  expect([await ticked(1), await ticked(2)]).toEqual([[true, false], [false]]);
  await click("Clear selection: Chrome tabs, window 1");
  expect(await ticked(1)).toEqual([false, false]);
});

it("membedakan tab yang judul dan halamannya sama tetapi alamatnya berbeda", async () => {
  vi.mocked(api.getWorkspace).mockResolvedValue(detail("ws", "Analisis", [tab("lama", { label: "Hasil", address: "1" })]));
  vi.mocked(api.scanOpen).mockResolvedValue({
    items: [tab("a", { label: "Hasil", address: "1" }), tab("b", { label: "Hasil", address: "2" })],
    incomplete: false,
    linked: true,
  });
  render(<Editor workspaceId="ws" />);
  await screen.findByRole("group", { name: "Saved" });
  expect(await ticked(1)).toHaveLength(1);
});

it("menawarkan menghubungkan browser bila belum tersambung", async () => {
  vi.mocked(api.scanOpen).mockResolvedValue({ items: [word], incomplete: false, linked: false });
  render(<Editor />);
  await userEvent.click(await screen.findByRole("button", { name: "Connect browser" }));
  expect(go).toHaveBeenCalledWith({ page: "browser" }, true);
});

it("tidak bisa menyimpan sebelum ruang kerja yang diperbarui termuat", async () => {
  vi.mocked(api.getWorkspace).mockRejectedValue({ code: "E15" });
  render(<Editor workspaceId="ws" />);
  await screen.findByText(/Your local data can't be read/);
  expect(screen.queryByRole("button", { name: /^(Save|Update)/ })).toBeNull();
  vi.mocked(api.getWorkspace).mockResolvedValue(detail("ws", "Analisis", [item("a")]));
  await click("Try again");
  await screen.findByRole("button", { name: "Update 1 item" });
  expect(screen.getByLabelText<HTMLInputElement>("Name").value).toBe("Analisis");
  expect(screen.queryByText(/Your local data can't be read/)).toBeNull();
});
