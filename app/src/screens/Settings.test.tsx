import { cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import * as api from "../api";
import { applyLanguage } from "../i18n";
import { Settings } from "./Settings";

vi.mock("../api");

const chrome = (more: Partial<api.Chrome> = {}): api.Chrome => ({
  enabled: false,
  outdated: false,
  browsers: [],
  folder: "C:\\Stowy\\extension",
  ...more,
});

beforeEach(() => {
  vi.mocked(api.getShortcut).mockResolvedValue({ value: "ctrl+alt+space", registered: true });
  vi.mocked(api.setShortcut).mockResolvedValue();
  vi.mocked(api.getLanguage).mockResolvedValue("en");
  vi.mocked(api.setLanguage).mockResolvedValue();
  vi.mocked(api.getTheme).mockResolvedValue("system");
  vi.mocked(api.setTheme).mockResolvedValue();
  vi.mocked(api.getChrome).mockResolvedValue(chrome());
  vi.mocked(api.setChrome).mockResolvedValue();
  vi.mocked(api.openFeedback).mockResolvedValue();
  vi.mocked(api.getAppInfo).mockResolvedValue({ version: "0.1.0-alpha.1", windows: "10.0.26300" });
});
afterEach(() => {
  cleanup();
  applyLanguage("en");
});

const click = (name: string | RegExp) => userEvent.click(screen.getByRole("button", { name }));
const opened = async () => {
  render(<Settings />);
  await screen.findByText("Ctrl + Alt + Space");
};

it("merekam shortcut baru", async () => {
  await opened();
  await click("Change shortcut");
  await userEvent.keyboard("{Control>}{Alt>}s{/Alt}{/Control}");
  expect(vi.mocked(api.setShortcut).mock.calls).toEqual([["ctrl+alt+s"]]);
  await screen.findByText("Ctrl + Alt + S");
});

it("menolak shortcut tanpa Ctrl, Alt, atau Win", async () => {
  await opened();
  await click("Change shortcut");
  await userEvent.keyboard("{Shift>}s{/Shift}");
  await screen.findByText("Include Ctrl, Alt, or Win.");
  expect(api.setShortcut).not.toHaveBeenCalled();
});

it("mempertahankan shortcut lama saat yang baru sudah dipakai", async () => {
  await opened();
  vi.mocked(api.setShortcut).mockRejectedValue({ code: "E01" });
  await click("Change shortcut");
  await userEvent.keyboard("{Control>}{Alt>}s{/Alt}{/Control}");
  await screen.findByText(/That shortcut is already in use\./);
  expect(screen.getByText("Ctrl + Alt + Space")).toBeTruthy();
});

it("membatalkan perekaman dengan Escape", async () => {
  await opened();
  await click("Change shortcut");
  await userEvent.keyboard("{Escape}");
  expect(api.setShortcut).not.toHaveBeenCalled();
  expect(screen.getByRole("button", { name: "Change shortcut" })).toBeTruthy();
});

it("dapat mengosongkan dan mengembalikan ke awal", async () => {
  await opened();
  await click("Remove shortcut");
  expect(api.setShortcut).toHaveBeenLastCalledWith(null);
  await screen.findByText("No shortcut");
  await click("Reset to default");
  expect(api.setShortcut).toHaveBeenLastCalledWith("ctrl+alt+space");
});

it("menjelaskan bahwa perintah aplikasi lain bisa terambil alih", async () => {
  await opened();
  expect(screen.getByText(/The same command won't work in other apps\./)).toBeTruthy();
});

it("menampilkan versi dan membuka formulir bug atau saran", async () => {
  await opened();
  await screen.findByText(/0\.1\.0-alpha\.1/);
  await click("Report a bug");
  await click("Suggest an idea");
  expect(vi.mocked(api.openFeedback).mock.calls).toEqual([["bug"], ["idea"]]);
});

it("mengganti tema, dan pilihannya tidak berubah bila gagal disimpan", async () => {
  await opened();
  const pressed = () => screen.getByRole("group", { name: "Theme" }).querySelector("[aria-pressed=true]")?.textContent;
  expect(pressed()).toBe("Match Windows");
  await click("Light");
  expect(api.setTheme).toHaveBeenLastCalledWith("light");
  expect(pressed()).toBe("Light");
  vi.mocked(api.setTheme).mockRejectedValue({ code: "E15" });
  await click("Dark");
  expect(pressed()).toBe("Light");
  await screen.findByText(/Your local data can't be read/);
});

it("menghubungkan browser dan menunjukkan folder ekstensinya", async () => {
  await opened();
  expect(screen.queryByText("C:\\Stowy\\extension")).toBeNull();
  vi.mocked(api.getChrome).mockResolvedValue(chrome({ enabled: true }));
  await click("Connect browser");
  expect(api.setChrome).toHaveBeenLastCalledWith(true);
  await screen.findByText("C:\\Stowy\\extension");
  expect(screen.getByText(/Waiting for the Stowy extension/)).toBeTruthy();
});

it("menampilkan browser yang tersambung dan bisa memutuskannya", async () => {
  vi.mocked(api.getChrome).mockResolvedValue(chrome({ enabled: true, browsers: ["Helium"] }));
  await opened();
  await screen.findByText("Connected: Helium");
  await click("Disconnect");
  expect(api.setChrome).toHaveBeenLastCalledWith(false);
});

it("menjelaskan versi ekstensi yang tidak cocok dan sambungan yang gagal", async () => {
  vi.mocked(api.getChrome).mockResolvedValue(chrome({ enabled: true, outdated: true }));
  vi.mocked(api.setChrome).mockRejectedValue({ code: "CHROME_FAILED" });
  await opened();
  await screen.findByText(/are on different versions/);
  await click("Disconnect");
  await screen.findByText(/The browser connection couldn't be set up/);
});

it.each(["{Control>}c{/Control}", "{Control>}v{/Control}", "{Alt>}[F4]{/Alt}"])("menolak kombinasi umum %s", async (keys) => {
  await opened();
  await click("Change shortcut");
  await userEvent.keyboard(keys);
  await screen.findByText(/usually use this combination/);
  expect(api.setShortcut).not.toHaveBeenCalled();
});

it("tetap menerima satu tombol pengubah dengan tombol fungsi", async () => {
  await opened();
  await click("Change shortcut");
  await userEvent.keyboard("{Control>}[F9]{/Control}");
  expect(api.setShortcut).toHaveBeenLastCalledWith("ctrl+f9");
});

it("mengganti bahasa, dan pilihannya tidak berubah bila gagal disimpan", async () => {
  await opened();
  const pressed = () => screen.getByRole("group", { name: "Language" }).querySelector("[aria-pressed=true]")?.textContent;
  expect(pressed()).toBe("English");
  await click("Bahasa Indonesia");
  expect(api.setLanguage).toHaveBeenLastCalledWith("id");
  expect(pressed()).toBe("Bahasa Indonesia");
  vi.mocked(api.setLanguage).mockRejectedValue({ code: "E15" });
  await click("English");
  expect(pressed()).toBe("Bahasa Indonesia");
  await screen.findByText(/Your local data can't be read/);
});

it("menampilkan Pengaturan dalam bahasa Indonesia", async () => {
  applyLanguage("id");
  await opened();
  expect(screen.getByRole("heading", { level: 1 }).textContent).toBe("Pengaturan");
  await click("Ganti shortcut");
  await screen.findByText("Tekan kombinasi baru, atau Esc untuk batal");
});
