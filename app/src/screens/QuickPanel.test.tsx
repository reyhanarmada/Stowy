import { cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import * as api from "../api";
import { summary } from "../testing";
import { QuickPanel } from "./QuickPanel";

vi.mock("../api");
const two = [summary("satu", "Analisis Sistem"), summary("dua", "Laporan magang")];

beforeEach(() => {
  vi.mocked(api.search).mockResolvedValue(two);
  vi.mocked(api.getInterrupted).mockResolvedValue([]);
  vi.mocked(api.getShortcut).mockResolvedValue({ value: "ctrl+alt+space", registered: true });
  vi.mocked(api.openWindow).mockResolvedValue();
  vi.mocked(api.hidePanel).mockResolvedValue();
});
afterEach(cleanup);

const opened = async () => {
  render(<QuickPanel />);
  await screen.findByRole("option", { name: /Analisis Sistem/ });
};

it("memfokuskan pencarian saat dibuka", async () => {
  await opened();
  expect(document.activeElement).toBe(screen.getByRole("combobox"));
});

it("memindahkan pilihan dengan panah dan melanjutkan dengan Enter", async () => {
  await opened();
  await userEvent.keyboard("{ArrowDown}{Enter}{Enter}");
  expect(vi.mocked(api.openWindow).mock.calls).toEqual([["result", "dua", expect.any(String)]]);
});

it("tidak melakukan apa pun pada Enter tanpa hasil", async () => {
  await opened();
  vi.mocked(api.search).mockResolvedValue([]);
  await userEvent.type(screen.getByRole("combobox"), "zzz");
  await screen.findByText("No workspaces match your search.");
  await userEvent.keyboard("{Enter}");
  expect(api.openWindow).not.toHaveBeenCalled();
});

it("mengosongkan pencarian pada Escape pertama dan menutup pada Escape kedua", async () => {
  await opened();
  const input = screen.getByRole<HTMLInputElement>("combobox");
  await userEvent.type(input, "lap{Escape}");
  expect(input.value).toBe("");
  expect(api.hidePanel).not.toHaveBeenCalled();
  await userEvent.keyboard("{Escape}");
  expect(api.hidePanel).toHaveBeenCalledOnce();
});

it("menampilkan sambutan S01 saat belum ada ruang kerja", async () => {
  vi.mocked(api.search).mockResolvedValue([]);
  render(<QuickPanel />);
  await screen.findByText("Save the work you want to come back to");
  await userEvent.click(screen.getByRole("button", { name: "Save session" }));
  expect(api.openWindow).toHaveBeenCalledWith("editor");
});

it("meminta shortcut lain bila shortcut awal sudah dipakai", async () => {
  vi.mocked(api.getShortcut).mockResolvedValue({ value: "ctrl+alt+space", registered: false });
  render(<QuickPanel />);
  await screen.findByText("That shortcut is already in use.");
  await userEvent.click(screen.getByRole("button", { name: "Change shortcut" }));
  expect(api.openWindow).toHaveBeenCalledWith("settings");
});

it("menawarkan tinjauan untuk sesi yang terputus", async () => {
  vi.mocked(api.getInterrupted).mockResolvedValue([{ operationId: "op", workspaceId: "satu", results: [] }]);
  render(<QuickPanel />);
  await screen.findByText("Your last session was interrupted");
  expect(api.openWindow).not.toHaveBeenCalled();
  await userEvent.click(screen.getByRole("button", { name: "Review results" }));
  expect(api.openWindow).toHaveBeenCalledWith("result", "satu", "op");
});

it("menjelaskan data yang tidak terbaca", async () => {
  vi.mocked(api.search).mockRejectedValue({ code: "E15" });
  render(<QuickPanel />);
  await screen.findByText(/Your local data can't be read/);
  expect(screen.queryByText("Save the work you want to come back to")).toBeNull();
});
