import { act, cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import * as api from "./api";
import { App } from "./App";
import type { Route } from "./nav";
import { detail, item, summary } from "./testing";

vi.mock("./api");
let mayClose: () => boolean;
let ask: (route: Route) => void;

beforeEach(() => {
  vi.mocked(api.listWorkspaces).mockResolvedValue([summary("a", "Analisis")]);
  vi.mocked(api.getWorkspace).mockResolvedValue(detail("a", "Analisis", [item("x")]));
  vi.mocked(api.scanOpen).mockResolvedValue({ items: [], incomplete: false, linked: false });
  vi.mocked(api.getChrome).mockResolvedValue({ enabled: true, outdated: false, browsers: ["Helium"], folder: "C:\\x" });
  vi.mocked(api.getAppInfo).mockResolvedValue({ version: "0.1.0-alpha.1", windows: "10.0" });
  vi.mocked(api.setEditing).mockReset().mockResolvedValue();
  vi.mocked(api.getShortcut).mockResolvedValue({ value: null, registered: false });
  vi.mocked(api.getLanguage).mockResolvedValue("en");
  vi.mocked(api.getTheme).mockResolvedValue("system");
  vi.mocked(api.closeWindow).mockReset().mockResolvedValue();
  vi.mocked(api.onNavigate).mockImplementation(async (handle) => {
    ask = handle;
    return () => {};
  });
  vi.mocked(api.onCloseRequest).mockImplementation(async (check) => {
    mayClose = check;
    return () => {};
  });
});
afterEach(cleanup);

const click = (name: string | RegExp) => userEvent.click(screen.getByRole("button", { name }));
const title = (name: string) => screen.findByRole("heading", { level: 1, name });
const name = () => screen.getByLabelText<HTMLInputElement>("Name");
const drafting = async () => {
  render(<App start={{ page: "sessions" }} />);
  await click("Save session");
  await userEvent.type(name(), "Riset");
};

it("berpindah lewat navbar dan menandai halamannya", async () => {
  render(<App start={{ page: "sessions" }} />);
  await title("Sessions");
  await click("Favorites");
  await title("Favorites");
  expect(screen.getByRole("button", { name: "Favorites" }).getAttribute("aria-current")).toBe("page");
  await screen.findByRole("img", { name: "Connected" });
});

it("kembali ke daftar asal dengan tombol atau Alt+panah kiri", async () => {
  render(<App start={{ page: "sessions" }} />);
  await userEvent.click(await screen.findByRole("button", { name: "Analisis" }));
  await title("Analisis");
  expect(screen.getByRole("button", { name: "Sessions" }).getAttribute("aria-current")).toBe("page");
  await click("Back");
  await title("Sessions");
  await click("Analisis");
  await title("Analisis");
  await userEvent.keyboard("{Alt>}{ArrowLeft}{/Alt}");
  await title("Sessions");
});

it("kembali ke daftar sesi bila dibuka langsung dari panel cepat", async () => {
  render(<App start={{ page: "detail", workspace: "a" }} />);
  await title("Analisis");
  await click("Back");
  await title("Sessions");
});

it("bertanya sebelum meninggalkan draf, dan tetap di tempat bila tidak jadi", async () => {
  await drafting();
  expect(vi.mocked(api.setEditing).mock.lastCall).toEqual([true]);
  await click("Settings");
  await click("Keep editing");
  expect(name().value).toBe("Riset");
  await click("Settings");
  await click("Discard draft");
  await title("Settings");
  expect(vi.mocked(api.setEditing).mock.lastCall).toEqual([false]);
});

it("menjaga draf saat panel cepat meminta layar lain atau jendela ditutup", async () => {
  await drafting();
  act(() => ask({ page: "result", workspace: "a", operation: "op" }));
  await screen.findByText("Discard these changes?");
  await click("Keep editing");
  let closes = true;
  act(() => {
    closes = mayClose();
  });
  expect(closes).toBe(false);
  await click("Discard draft");
  expect(api.closeWindow).toHaveBeenCalledOnce();
});

it("menghubungkan browser tanpa membuang draf", async () => {
  await drafting();
  await userEvent.click(await screen.findByRole("button", { name: "Connect browser" }));
  await title("Browser tabs");
  expect(screen.queryByText("Discard these changes?")).toBeNull();
  const scans = vi.mocked(api.scanOpen).mock.calls.length;
  await click("Back");
  expect(name().value).toBe("Riset");
  expect(vi.mocked(api.scanOpen).mock.calls.length).toBe(scans + 1);
  // Meninggalkan layar penutupnya lewat navbar tetap menanyakan drafnya.
  await click("Connect browser");
  await click("Sessions");
  await screen.findByText("Discard these changes?");
});

it("memulai sesi baru setelah yang sebelumnya tersimpan", async () => {
  vi.mocked(api.pickItems).mockResolvedValue({ added: [item("b")], rejected: [] });
  vi.mocked(api.commitWorkspace).mockResolvedValue({ id: "a", revision: 1, itemCount: 1 });
  await drafting();
  await click("Add files");
  await click("Save 1 item");
  await screen.findByText(/1 item saved/);
  await click("Save session");
  expect(name().value).toBe("");
});
