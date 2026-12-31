import { act, cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import * as api from "../api";
import { detail, item } from "../testing";
import { ResumeResult } from "./ResumeResult";

vi.mock("../api");
const items = Array.from({ length: 8 }, (_, i) => item(`i${i}`));
const sent = (id: string): api.ItemResult => ({ itemId: id, outcome: "requestSent", reason: null });
const allSent = items.map((i) => sent(i.id));
const withFirst = (outcome: api.Outcome, reason: string | null) => [{ itemId: "i0", outcome, reason }, ...allSent.slice(1)];
let progress: Parameters<typeof api.onResumeProgress>[0];

beforeEach(() => {
  vi.mocked(api.getWorkspace).mockResolvedValue(detail("ws", "Analisis Sistem", items));
  vi.mocked(api.resume).mockResolvedValue(allSent);
  vi.mocked(api.cancelResume).mockResolvedValue();
  vi.mocked(api.closeWindow).mockResolvedValue();
  vi.mocked(api.relink).mockResolvedValue({ id: "ws", revision: 2, itemCount: 8 });
  vi.mocked(api.onResumeProgress).mockImplementation(async (handle) => {
    progress = handle;
    return () => {};
  });
});
afterEach(cleanup);

const show = () => render(<ResumeResult workspaceId="ws" operationId="op" />);
const click = (name: string | RegExp) => userEvent.click(screen.getByRole("button", { name }));
const poses = () => [...document.querySelectorAll("img")].map((img) => img.src);

it("menampilkan catatan sebelum hasil pertama tiba", async () => {
  vi.mocked(api.resume).mockReturnValue(new Promise(() => {}));
  show();
  await screen.findByText("Lanjutkan diagram");
  expect(screen.getByRole("heading", { level: 1 }).textContent).toBe("0 of 8 items checked");
  act(() => progress({ operationId: "lain", result: sent("i1") }));
  act(() => progress({ operationId: "op", result: sent("i0") }));
  expect(screen.getByRole("heading", { level: 1 }).textContent).toBe("1 of 8 items checked");
});

it("memulai operasi yang diminta satu kali", async () => {
  show();
  await screen.findByText("8 requests sent");
  expect(vi.mocked(api.resume).mock.calls).toEqual([[{ operationId: "op", workspaceId: "ws", revision: 1 }]]);
});

it("tidak menyebut permintaan terkirim sebagai terbuka", async () => {
  vi.mocked(api.resume).mockResolvedValue(withFirst("needsAction", "E07"));
  show();
  await screen.findByText("7 of 8 requests sent");
  expect(document.body.textContent).not.toMatch(/\bTerbuka\b/);
  expect(screen.getAllByText("Request sent")).toHaveLength(7);
  expect(poses().some((src) => src.includes("mencari"))).toBe(true);
});

it("menawarkan cari file atau lewati untuk E07", async () => {
  vi.mocked(api.resume).mockResolvedValue(withFirst("needsAction", "E07"));
  show();
  await screen.findByText("The file isn't at its last location.");
  expect(screen.getByRole("button", { name: "Find i0.docx" })).toBeTruthy();
  await click("Skip i0.docx");
  expect(screen.queryByText("The file isn't at its last location.")).toBeNull();
  expect(api.relink).not.toHaveBeenCalled();
});

it("menyimpan lokasi baru hanya setelah Ganti lokasi, lalu mencoba item itu saja", async () => {
  vi.mocked(api.resume).mockResolvedValueOnce(withFirst("needsAction", "E07")).mockResolvedValue([sent("i0")]);
  vi.mocked(api.pickItems).mockResolvedValue({ added: [{ ...item("baru", "pindah.docx"), folder: "E:\\Baru" }], rejected: [] });
  show();
  await screen.findByText("7 of 8 requests sent");
  await click("Find i0.docx");
  await screen.findByText("This workspace will use the new location.");
  expect(api.pickItems).toHaveBeenCalledWith("file");
  expect(screen.getByText("E:\\Baru")).toBeTruthy();
  expect(api.relink).not.toHaveBeenCalled();
  vi.mocked(api.getWorkspace).mockResolvedValue({ ...detail("ws", "Analisis Sistem", items), revision: 2 });
  await click("Change location");
  expect(vi.mocked(api.relink).mock.calls[0][0]).toMatchObject({ workspaceId: "ws", revision: 1, itemId: "i0", candidateId: "baru" });
  await screen.findByText("8 requests sent");
  expect(vi.mocked(api.resume).mock.calls[1][0]).toMatchObject({ revision: 2, itemIds: ["i0"] });
});

it("mencoba ulang hanya item yang belum selesai", async () => {
  vi.mocked(api.resume).mockResolvedValueOnce(withFirst("needsAction", "E08")).mockResolvedValue([sent("i0")]);
  show();
  await screen.findByText("No app is available to open this, or access was denied.");
  await click("Try 1 item again");
  await screen.findByText("8 requests sent");
  const retry = vi.mocked(api.resume).mock.calls[1][0];
  expect(retry.itemIds).toEqual(["i0"]);
  expect(retry.operationId).not.toBe("op");
});

it("meminta konfirmasi sebelum mengulang hasil yang belum pasti", async () => {
  vi.mocked(api.resume).mockResolvedValue(withFirst("requestSent", "E09"));
  show();
  await screen.findByText("The app hasn't responded yet.");
  expect(screen.queryByRole("button", { name: /Try \d+ items? again/ })).toBeNull();
  await click("Try i0.docx again");
  await screen.findByText(/Check your windows before trying again/);
  expect(api.resume).toHaveBeenCalledOnce();
  await click("Try anyway");
  expect(vi.mocked(api.resume).mock.calls[1][0].itemIds).toEqual(["i0"]);
});

it("menghentikan antrean saat dibatalkan", async () => {
  let finish: (r: api.ItemResult[]) => void = () => {};
  vi.mocked(api.resume).mockReturnValue(new Promise((resolve) => (finish = resolve)));
  show();
  await screen.findByText("Lanjutkan diagram");
  await click("Stop");
  expect(api.cancelResume).toHaveBeenCalledWith("op");
  await act(async () => finish(items.map((i, n) => (n < 2 ? sent(i.id) : { itemId: i.id, outcome: "skipped", reason: null }))));
  await screen.findByText("Stopped. Items that were already opened stay open.");
  expect(screen.getByRole("button", { name: "Try 6 items again" })).toBeTruthy();
});

it("menandai item yang belum tercatat pada proses yang terputus", async () => {
  vi.mocked(api.resume).mockResolvedValue([sent("i0")]);
  show();
  await screen.findByText("The last run was interrupted. Stowy hasn't reopened anything.");
  expect(screen.getByRole("heading", { level: 1 }).textContent).toBe("1 of 8 requests sent");
  expect(screen.getByRole("button", { name: "Try 7 items again" })).toBeTruthy();
});

it("menjelaskan bila proses tidak bisa dimulai", async () => {
  vi.mocked(api.resume).mockRejectedValue({ code: "BUSY" });
  show();
  await screen.findByText(/is being opened/);
});

it("memakai revisi terbaru setelah ruang kerja diubah di jendela lain", async () => {
  vi.mocked(api.resume).mockResolvedValueOnce(withFirst("needsAction", "E07")).mockRejectedValueOnce({ code: "E10" });
  show();
  await screen.findByText("7 of 8 requests sent");
  vi.mocked(api.getWorkspace).mockResolvedValue({ ...detail("ws", "Analisis Sistem", items), revision: 5 });
  await click("Try 1 item again");
  await screen.findByText(/This workspace has changed/);
  vi.mocked(api.resume).mockResolvedValue([sent("i0")]);
  await click("Try 1 item again");
  await screen.findByText("8 requests sent");
  expect(vi.mocked(api.resume).mock.calls[2][0]).toMatchObject({ revision: 5, itemIds: ["i0"] });
});

it("tidak menyuruh mencari file untuk aplikasi yang sudah dicopot", async () => {
  const app: api.Item = { id: "i0", kind: "app", label: "Discord", folder: "" };
  vi.mocked(api.getWorkspace).mockResolvedValue(detail("ws", "Analisis Sistem", [app, ...items.slice(1)]));
  vi.mocked(api.resume).mockResolvedValue(withFirst("needsAction", "E08"));
  show();
  await screen.findByText("This app can't be opened. It may have been uninstalled or moved.");
  expect(screen.queryByRole("button", { name: "Find Discord" })).toBeNull();
  await click("Try Discord again");
  expect(vi.mocked(api.resume).mock.lastCall?.[0].itemIds).toEqual(["i0"]);
});

const tabs = items.map((i): api.Item => ({ ...i, kind: "tab", label: `Halaman ${i.id}`, folder: "a.id" }));

it("menyebut tab terbuka hanya bila browser memastikannya", async () => {
  vi.mocked(api.getWorkspace).mockResolvedValue(detail("ws", "Analisis Sistem", tabs));
  vi.mocked(api.resume).mockResolvedValue(
    tabs.map((t, i) => ({ itemId: t.id, outcome: i ? "opened" : "alreadyOpen", reason: null })),
  );
  show();
  await screen.findByText("8 items opened");
  expect(screen.getAllByText("Opened")).toHaveLength(7);
  expect(screen.getByText("Already open")).toBeTruthy();
});

it("meminta membuka browser bila tabnya belum bisa dikirim", async () => {
  vi.mocked(api.getWorkspace).mockResolvedValue(detail("ws", "Analisis Sistem", tabs));
  vi.mocked(api.resume).mockResolvedValue(withFirst("needsAction", "E02"));
  show();
  await screen.findByText(/Your browser isn't connected yet/);
  expect(screen.queryByRole("button", { name: "Find Halaman i0" })).toBeNull();
  await click("Try Halaman i0 again");
  expect(vi.mocked(api.resume).mock.lastCall?.[0].itemIds).toEqual(["i0"]);
});
